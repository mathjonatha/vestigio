//! Decide se um caminho pedido pela IA pode ser lido. O pedido é texto hostil.

use std::fs;
use std::path::{Component, Path, PathBuf, Prefix};

/// Por que um pedido foi recusado. A mensagem vai para a IA.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Recusa {
    #[error("o caminho precisa ser completo e de um disco local, como C:\\pasta\\arquivo.pdf")]
    Formato,
    /// Também quando o arquivo de fora não existe: a resposta não revela o que há lá.
    #[error("o caminho não está em uma pasta permitida; o usuário escolhe as pastas na tela \"Conectar IA\" do app")]
    ForaDasPastas,
    #[error("o arquivo não foi encontrado")]
    NaoEncontrado,
    #[error("o caminho é de uma pasta; peça um arquivo")]
    EhPasta,
}

/// O caminho real de `pedido`, se for um arquivo dentro de uma das `pastas`.
///
/// Fora das pastas nada é consultado no disco: a primeira comparação é só do texto.
pub fn permitido(pedido: &str, pastas: &[PathBuf]) -> Result<PathBuf, Recusa> {
    let (letra, partes) = partes(pedido)?;
    let (pasta, fundo) = pastas
        .iter()
        .filter_map(|p| {
            let (l, raiz) = self::partes(&p.to_string_lossy()).ok()?;
            let dentro = l == letra && partes.len() >= raiz.len() && raiz.iter().zip(&partes).all(|(a, b)| igual(a, b));
            dentro.then_some((p, raiz.len()))
        })
        .max_by_key(|(_, fundo)| *fundo)
        .ok_or(Recusa::ForaDasPastas)?;

    // Atalhos e junções no meio do caminho são conferidos um a um: o que leva para fora é
    // recusado antes de se saber se o alvo existe.
    // O trecho digitado precisa ser a própria pasta permitida no disco. Sem isto, um nome
    // que a comparação de texto julga igual e o NTFS não (`kpasta` e `\u{212a}pasta`) diria se
    // um arquivo de fora existe.
    let mut digitada = PathBuf::from(format!("{letra}:\\"));
    digitada.extend(&partes[..fundo]);
    if !fs::canonicalize(&digitada).is_ok_and(|real| simples(&real) == *pasta) {
        return Err(Recusa::ForaDasPastas);
    }

    let mut ate_aqui = PathBuf::from(format!("{letra}:\\"));
    for (i, parte) in partes.iter().enumerate() {
        ate_aqui.push(parte);
        if i < fundo {
            continue;
        }
        let Ok(dados) = fs::symlink_metadata(&ate_aqui) else { break };
        if dados.file_type().is_symlink() {
            if !cadeia_local(&ate_aqui, &|p| fs::read_link(p).ok(), &mut SALTOS.clone()) {
                return Err(Recusa::ForaDasPastas);
            }
            match fs::canonicalize(&ate_aqui) {
                Ok(alvo) if contem(pasta, &alvo) => {}
                _ => return Err(Recusa::ForaDasPastas),
            }
        }
    }

    let mut completo = PathBuf::from(format!("{letra}:\\"));
    completo.extend(&partes);
    let real = fs::canonicalize(&completo).map_err(|_| Recusa::NaoEncontrado)?;
    if !contem(pasta, &real) {
        return Err(Recusa::ForaDasPastas);
    }
    let dados = fs::metadata(&real).map_err(|_| Recusa::NaoEncontrado)?;
    if dados.is_dir() {
        Err(Recusa::EhPasta)
    } else if dados.is_file() {
        // Um caminho comprido só abre com o `\\?\`, que então fica.
        let curto = simples(&real);
        Ok(if curto.as_os_str().len() < 248 { curto } else { real })
    } else {
        Err(Recusa::NaoEncontrado)
    }
}

/// O caminho real de uma pasta que o usuário escolheu, se for de um disco local.
pub(crate) fn pasta_real(pasta: &Path) -> Option<PathBuf> {
    let real = fs::canonicalize(pasta).ok()?;
    let local = matches!(real.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::VerbatimDisk(_)));
    (local && real.is_dir()).then(|| simples(&real))
}

/// Separa a letra do disco e os nomes, resolvendo `.` e `..` como o Windows faz, no texto.
/// Recusa o que o Windows leria de outro jeito: rede, `\\?\`, dispositivo e stream alternativo.
fn partes(pedido: &str) -> Result<(char, Vec<String>), Recusa> {
    let texto = pedido.replace('/', "\\");
    let mut letras = texto.chars();
    let (Some(letra), Some(':'), Some('\\')) = (letras.next(), letras.next(), letras.next()) else { return Err(Recusa::Formato) };
    if !letra.is_ascii_alphabetic() {
        return Err(Recusa::Formato);
    }
    let mut partes = Vec::new();
    for parte in letras.as_str().split('\\') {
        match parte {
            "" | "." => {}
            ".." => {
                partes.pop();
            }
            nome if nome_aceito(nome) => partes.push(nome.to_owned()),
            _ => return Err(Recusa::Formato),
        }
    }
    Ok((letra.to_ascii_uppercase(), partes))
}

fn nome_aceito(nome: &str) -> bool {
    // Ponto ou espaço no fim somem na abertura, e o nome comparado seria outro.
    !nome.ends_with(['.', ' '])
        && !nome.chars().any(|c| c.is_control() || matches!(c, ':' | '<' | '>' | '"' | '|' | '?' | '*'))
        && !de_dispositivo(nome)
}

/// `CON`, `NUL.txt`, `COM1 .log`: o Windows abre o dispositivo, não um arquivo.
fn de_dispositivo(nome: &str) -> bool {
    let base = nome.split('.').next().unwrap_or_default().trim_end_matches(' ').to_ascii_uppercase();
    if matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$") {
        return true;
    }
    let Some(numero) = base.strip_prefix("COM").or_else(|| base.strip_prefix("LPT")) else { return false };
    let mut digitos = numero.chars();
    matches!((digitos.next(), digitos.next()), (Some('0'..='9' | '¹' | '²' | '³'), None))
}

/// Sem diferença entre maiúsculas, como o NTFS: letra por letra, pela maiúscula, e só
/// quando a ida e a volta chegam à mesma letra (`ſ` não é `s`, o sinal de Kelvin não é `k`).
fn igual(a: &str, b: &str) -> bool {
    fn maiuscula(c: char) -> char {
        let mut todas = c.to_uppercase();
        match (todas.next(), todas.next()) {
            (Some(m), None) if m.to_lowercase().eq(c.to_lowercase()) => m,
            _ => c,
        }
    }
    a.chars().map(maiuscula).eq(b.chars().map(maiuscula))
}

/// `real` (saído de `canonicalize`) está dentro de `pasta`? Compara nome por nome.
fn contem(pasta: &Path, real: &Path) -> bool {
    simples(real).starts_with(pasta)
}

/// Tira o `\\?\` que `canonicalize` põe num disco local, para comparar e mostrar.
fn simples(real: &Path) -> PathBuf {
    match real.to_str().and_then(|t| t.strip_prefix(r"\\?\")) {
        Some(resto) if resto.as_bytes().get(1) == Some(&b':') => PathBuf::from(resto),
        _ => real.to_owned(),
    }
}

/// Quantos atalhos seguir antes de desistir.
const SALTOS: u8 = 32;

/// Segue o atalho `caminho` e os que houver no caminho até o alvo, sem abrir nenhum: só lê
/// o texto de cada um. Um atalho para a rede não é seguido, pois segui-lo já seria usar a rede.
fn cadeia_local(caminho: &Path, ler_atalho: &impl Fn(&Path) -> Option<PathBuf>, saltos: &mut u8) -> bool {
    let Some(alvo) = ler_atalho(caminho) else { return false };
    let Some(restantes) = saltos.checked_sub(1) else { return false };
    *saltos = restantes;
    let texto = alvo.to_string_lossy().replace('/', "\\");
    let texto = texto.strip_prefix(r"\\?\").unwrap_or(&texto);
    if texto.starts_with(r"\\") || texto.to_ascii_uppercase().starts_with("UNC\\") {
        return false;
    }
    let alvo = PathBuf::from(texto);
    let completo = if alvo.is_absolute() { alvo } else { caminho.parent().unwrap_or(caminho).join(alvo) };
    // Cada pasta do alvo pode ser outro atalho.
    let mut ate_aqui = PathBuf::new();
    for parte in completo.components() {
        ate_aqui.push(parte);
        if matches!(parte, Component::Normal(_)) && ler_atalho(&ate_aqui).is_some() && !cadeia_local(&ate_aqui, ler_atalho, saltos) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Atalhos de mentira: criar os de verdade para a rede exige privilégio.
    fn segue(atalhos: &[(&str, &str)]) -> bool {
        let ler = |p: &Path| atalhos.iter().find(|(de, _)| Path::new(de) == p).map(|(_, para)| PathBuf::from(para));
        cadeia_local(Path::new(atalhos[0].0), &ler, &mut SALTOS.clone())
    }

    #[test]
    fn nenhum_elo_da_cadeia_vai_para_a_rede() {
        assert!(segue(&[(r"C:\p\a", r"C:\p\b"), (r"C:\p\b", r"C:\p\c.txt")]));
        assert!(segue(&[(r"C:\p\a", "vizinho.txt")]));
        assert!(!segue(&[(r"C:\p\a", r"\\servidor\x")]));
        assert!(!segue(&[(r"C:\p\a", r"C:\p\b"), (r"C:\p\b", r"\\?\UNC\servidor\x")]));
        // O atalho para a rede no meio das pastas do alvo.
        assert!(!segue(&[(r"C:\p\a", r"C:\q\r\arquivo"), (r"C:\q", r"//servidor/x")]));
        assert!(!segue(&[(r"C:\p\a", r"C:\p\b"), (r"C:\p\b", r"C:\p\a")]), "ciclo");
    }

    #[test]
    fn compara_maiusculas_sem_juntar_o_que_o_ntfs_separa() {
        assert!(igual("Provas", "PROVAS") && igual("ação", "AÇÃO"));
        for (a, b) in [("kpasta", "\u{212a}pasta"), ("s", "\u{17f}"), ("i", "\u{131}"), ("a", "b"), ("a", "aa")] {
            assert!(!igual(a, b), "{a} {b}");
        }
    }
}
