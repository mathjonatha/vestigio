//! Registro local das chamadas, uma por linha em JSON, em arquivos numerados. Vários
//! servidores gravam no mesmo, um de cada vez. Nada é renomeado: um arquivo aberto por
//! outro programa, no máximo, deixa de ser apagado.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Passando disto, a linha seguinte vai para um arquivo novo.
const TETO: u64 = 1024 * 1024;
/// Acima desta quantidade, o mais antigo é apagado.
const ARQUIVOS: usize = 10;
/// Os textos vêm de fora e são cortados.
const CURTO: usize = 160;
const CAMINHO: usize = 400;
/// Cabe a última linha, a mais comprida que seja.
const CAUDA: u64 = 8 * 1024;
const ESPERA_DA_TRAVA: Duration = Duration::from_secs(5);

fn um() -> u64 {
    1
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Entrada {
    /// Data e hora locais, `2026-12-28 14:03:05`; na linha com contagem, a da última.
    pub hora: String,
    pub cliente: String,
    pub ferramenta: String,
    /// O caminho; se comprido, só o fim, que tem o nome do arquivo.
    pub arquivo: String,
    /// "permitido", o motivo da recusa ou do bloqueio.
    pub resultado: String,
    /// SHA-256 do caminho inteiro, quando ele foi cortado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caminho_sha256: Option<String>,
    /// Quantas chamadas idênticas seguidas esta linha conta.
    #[serde(default = "um")]
    pub vezes: u64,
}

impl Entrada {
    pub(crate) fn agora(cliente: &str, ferramenta: &str, arquivo: &str, resultado: &str) -> Self {
        let letras = arquivo.chars().count();
        let cortado = letras > CAMINHO;
        let fim: String = arquivo.chars().skip(letras.saturating_sub(CAMINHO)).collect();
        Self {
            hora: jiff::Zoned::now().strftime("%Y-%m-%d %H:%M:%S").to_string(),
            cliente: visivel(cliente, CURTO),
            ferramenta: visivel(ferramenta, CURTO),
            arquivo: if cortado { format!("…{}", visivel(&fim, CAMINHO)) } else { visivel(arquivo, CAMINHO) },
            resultado: visivel(resultado, CURTO),
            caminho_sha256: cortado.then(|| Sha256::digest(arquivo).iter().map(|b| format!("{b:02x}")).collect()),
            vezes: 1,
        }
    }

    fn identica(&self, outra: &Self) -> bool {
        (&self.cliente, &self.ferramenta, &self.arquivo, &self.caminho_sha256, &self.resultado)
            == (&outra.cliente, &outra.ferramenta, &outra.arquivo, &outra.caminho_sha256, &outra.resultado)
    }
}

/// Controles e invisíveis aparecem pelo código: nada no registro muda a ordem da leitura.
/// O resultado tem no máximo `maximo` caracteres.
fn visivel(texto: &str, maximo: usize) -> String {
    let mut saida = String::new();
    let mut letras = 0;
    for c in texto.chars() {
        let codigo = nucleo::invisivel(c).then(|| format!("[U+{:04X}]", u32::from(c)));
        letras += codigo.as_ref().map_or(1, String::len);
        if letras > maximo {
            break;
        }
        match codigo {
            Some(codigo) => saida.push_str(&codigo),
            None => saida.push(c),
        }
    }
    saida
}

/// Uma trava entre processos, solta ao sair do escopo. Não espera para sempre.
pub(crate) fn travar(pasta: &Path) -> io::Result<File> {
    fs::create_dir_all(pasta)?;
    let trava = OpenOptions::new().write(true).create(true).truncate(false).open(pasta.join("registro.trava"))?;
    let inicio = Instant::now();
    loop {
        match trava.try_lock() {
            Ok(()) => return Ok(trava),
            Err(fs::TryLockError::WouldBlock) if inicio.elapsed() < ESPERA_DA_TRAVA => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(fs::TryLockError::WouldBlock) => return Err(io::Error::other("o registro está travado por outro processo")),
            Err(fs::TryLockError::Error(erro)) => return Err(erro),
        }
    }
}

/// Os arquivos do registro, do mais antigo ao mais novo, e o número do mais novo.
fn arquivos(pasta: &Path) -> (Vec<PathBuf>, u64) {
    // Os nomes antigos (`registro.jsonl` e `.1` a `.9`) continuam sendo lidos.
    let mut lista: Vec<PathBuf> =
        (1..ARQUIVOS).rev().map(|i| pasta.join(format!("registro.{i}.jsonl"))).chain([pasta.join("registro.jsonl")]).collect();
    lista.retain(|p| p.is_file());
    let mut numeros: Vec<u64> = fs::read_dir(pasta)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().to_str()?.strip_prefix("registro-")?.strip_suffix(".jsonl")?.parse().ok())
        .collect();
    numeros.sort_unstable();
    lista.extend(numeros.iter().map(|&n| numerado(pasta, n)));
    (lista, numeros.last().copied().unwrap_or(0))
}

fn numerado(pasta: &Path, numero: u64) -> PathBuf {
    pasta.join(format!("registro-{numero:06}.jsonl"))
}

/// O arquivo em que a próxima linha entra, se já existe.
pub(crate) fn atual(pasta: &Path) -> Option<PathBuf> {
    let (_, ultimo) = arquivos(pasta);
    (ultimo > 0).then(|| numerado(pasta, ultimo))
}

/// Grava `entrada` no fim do registro. Quem chama segura a trava de [`travar`].
pub(crate) fn acrescentar(pasta: &Path, entrada: &Entrada) -> io::Result<()> {
    acrescentar_com(pasta, entrada, TETO)
}

fn acrescentar_com(pasta: &Path, entrada: &Entrada, teto: u64) -> io::Result<()> {
    let (lista, ultimo) = arquivos(pasta);
    let mut caminho = numerado(pasta, ultimo.max(1));
    if fs::metadata(&caminho).is_ok_and(|m| m.len() >= teto) {
        caminho = numerado(pasta, ultimo + 1);
    }
    if !caminho.is_file() {
        let sobram = (lista.len() + 1).saturating_sub(ARQUIVOS);
        for antigo in lista.iter().take(sobram) {
            // Aberto por outro programa, fica para a próxima: não é erro.
            let _ = fs::remove_file(antigo);
        }
    }
    let mut arquivo = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&caminho)?;
    let tamanho = arquivo.seek(SeekFrom::End(0))?;
    arquivo.seek(SeekFrom::Start(tamanho.saturating_sub(CAUDA)))?;
    let mut cauda = Vec::new();
    arquivo.read_to_end(&mut cauda)?;
    let repetida = cauda.strip_suffix(b"\n").and_then(|c| c.rsplit(|&b| b == b'\n').next()).and_then(|ultima| {
        let anterior: Entrada = serde_json::from_slice(ultima).ok()?;
        anterior.identica(entrada).then(|| (tamanho - ultima.len() as u64 - 1, anterior.vezes.saturating_add(1)))
    });
    let mut gravada = entrada.clone();
    if let Some((inicio, vezes)) = repetida {
        arquivo.set_len(inicio)?;
        gravada.vezes = vezes;
    }
    arquivo.seek(SeekFrom::End(0))?;
    let mut linha = serde_json::to_string(&gravada).map_err(io::Error::other)?;
    linha.push('\n');
    arquivo.write_all(linha.as_bytes())
}

/// As `quantas` entradas mais novas, da mais antiga para a mais nova. Linha ilegível é pulada.
pub(crate) fn ler(pasta: &Path, quantas: usize) -> Vec<Entrada> {
    let mut entradas: Vec<Entrada> = Vec::new();
    for caminho in arquivos(pasta).0.iter().rev() {
        if entradas.len() >= quantas {
            break;
        }
        let Ok(bytes) = fs::read(caminho) else { continue };
        let mais_antigas: Vec<Entrada> = String::from_utf8_lossy(&bytes).lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
        entradas.splice(0..0, mais_antigas);
    }
    let sobra = entradas.len().saturating_sub(quantas);
    entradas.split_off(sobra)
}

#[cfg(test)]
mod testes {
    use std::os::windows::fs::OpenOptionsExt;

    use super::*;

    fn entrada(arquivo: &str, resultado: &str) -> Entrada {
        Entrada::agora("codex", "analisar_arquivo", arquivo, resultado)
    }

    fn gravar(pasta: &Path, arquivo: &str, teto: u64) {
        let _trava = travar(pasta).unwrap();
        acrescentar_com(pasta, &entrada(arquivo, "permitido"), teto).unwrap();
    }

    fn tudo(pasta: &Path) -> Vec<String> {
        ler(pasta, usize::MAX).into_iter().map(|e| e.arquivo).collect()
    }

    #[test]
    fn corta_o_comeco_do_caminho_e_guarda_o_hash() {
        let longo = format!("C:\\{}\\NOME_DO_ARQUIVO.pdf", "n".repeat(5_000));
        let e = entrada(&longo, "permitido");
        assert!(e.arquivo.ends_with("NOME_DO_ARQUIVO.pdf") && e.arquivo.chars().count() <= CAMINHO + 1);
        assert_eq!(e.caminho_sha256.as_deref().map(str::len), Some(64));
        assert_eq!(entrada("a\u{202e}fdp.exe\nx", "permitido").arquivo, "a[U+202E]fdp.exe[U+000A]x");
        assert!(entrada(&"\0".repeat(400), "permitido").arquivo.chars().count() <= CAMINHO);
    }

    #[test]
    fn so_as_identicas_em_sequencia_viram_contagem() {
        let pasta = tempfile::tempdir().unwrap();
        for arquivo in ["a", "a", "a", "b", "a"] {
            gravar(pasta.path(), arquivo, TETO);
        }
        let linhas: Vec<_> = ler(pasta.path(), 10).into_iter().map(|e| (e.arquivo, e.vezes)).collect();
        assert_eq!(linhas, [("a".into(), 3), ("b".into(), 1), ("a".into(), 1)]);
    }

    #[test]
    fn varios_gravando_juntos_nao_perdem_nada() {
        let pasta = tempfile::tempdir().unwrap();
        let threads: Vec<_> = (0..8)
            .map(|t| {
                let caminho = pasta.path().to_owned();
                std::thread::spawn(move || (0..25).for_each(|i| gravar(&caminho, &format!("{t}-{i}"), 8 * 1024)))
            })
            .collect();
        threads.into_iter().for_each(|t| t.join().unwrap());
        assert_eq!(tudo(pasta.path()).len(), 200);
    }

    #[test]
    fn so_o_mais_antigo_se_perde_mesmo_com_arquivo_aberto_por_fora() {
        let pasta = tempfile::tempdir().unwrap();
        // O registro no formato anterior, já cheio.
        for i in 0..ARQUIVOS {
            let nome = if i == 0 { "registro.jsonl".into() } else { format!("registro.{i}.jsonl") };
            let linha = serde_json::to_string(&entrada(&format!("HISTORICO{i}"), "permitido")).unwrap();
            fs::write(pasta.path().join(nome), linha + "\n").unwrap();
        }
        assert_eq!(tudo(pasta.path())[0], "HISTORICO9");
        // Aberto sem permitir apagar (1 = só compartilhar leitura).
        let preso = OpenOptions::new().read(true).share_mode(1).open(pasta.path().join("registro.9.jsonl")).unwrap();
        for i in 0..14 {
            gravar(pasta.path(), &format!("x{i}"), TETO);
        }
        let linhas = tudo(pasta.path());
        assert!((1..ARQUIVOS - 1).all(|i| linhas.contains(&format!("HISTORICO{i}"))), "{linhas:?}");
        drop(preso);
        for i in 0..200 {
            gravar(pasta.path(), &format!("y{i}"), 256);
        }
        assert_eq!(arquivos(pasta.path()).0.len(), ARQUIVOS);
        assert_eq!(tudo(pasta.path()).last().unwrap(), "y199");
    }
}
