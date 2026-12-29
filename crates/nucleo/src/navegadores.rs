//! Histórico de downloads dos navegadores. É dado pessoal: não faz parte de
//! [`analisar`](crate::analisar) e só roda quando pedido, devolvendo apenas o que casa
//! com o arquivo procurado.
//!
//! O banco original nunca é aberto: trabalha-se numa cópia temporária, apagada no fim.

mod chromium;
mod firefox;

use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use rusqlite::limits::Limit;
use rusqlite::{Connection, OpenFlags};

use crate::{Dado, Data, Falha, Fixo, Laudo, Parte, Secao, TipoSecao, analise, cruzamentos, limites};

const MAX_BANCO: u64 = 2 * 1024 * 1024 * 1024;
const MAX_CORRESPONDENCIAS: usize = 20;
/// Downloads examinados por banco.
const MAX_LINHAS: usize = 200_000;
const ANALISADOR: &str = "navegadores";
use crate::deste_computador::DO_HISTORICO;
use crate::deste_computador::FONTE_DA_CONSULTA;

/// Onde procurar. O app usa [`PastasDeNavegadores::do_usuario`]; os testes criam as suas.
#[derive(Clone, Debug, Default)]
pub struct PastasDeNavegadores {
    /// Nome do navegador e a pasta "User Data" (Chrome, Edge, Brave, Opera).
    pub chromium: Vec<(&'static str, PathBuf)>,
    /// Pastas "Profiles" do Firefox.
    pub firefox: Vec<PathBuf>,
}

impl PastasDeNavegadores {
    /// As pastas padrão do usuário atual.
    pub fn do_usuario() -> Self {
        let de = |variavel: &str| std::env::var_os(variavel).map(PathBuf::from).filter(|p| p.is_absolute());
        let mut pastas = Self::default();
        if let Some(local) = de("LOCALAPPDATA") {
            for (nome, pasta) in [
                ("Chrome", r"Google\Chrome\User Data"),
                ("Edge", r"Microsoft\Edge\User Data"),
                ("Brave", r"BraveSoftware\Brave-Browser\User Data"),
            ] {
                pastas.chromium.push((nome, local.join(pasta)));
            }
        }
        if let Some(roaming) = de("APPDATA") {
            pastas.chromium.push(("Opera", roaming.join(r"Opera Software\Opera Stable")));
            pastas.firefox.push(roaming.join(r"Mozilla\Firefox\Profiles"));
        }
        pastas
    }
}

/// O resultado de uma consulta, pronto para entrar no laudo.
#[derive(Clone, Debug, Default)]
pub struct Consulta {
    pub dados: Vec<Dado>,
    pub falhas: Vec<Falha>,
}

impl Consulta {
    /// Põe o resultado na seção de origem do laudo.
    pub fn acrescentar_a(self, laudo: &mut Laudo) {
        analise::juntar(&mut laudo.secoes, Secao { tipo: TipoSecao::Origem, grupo: None, dados: self.dados });
        laudo.falhas.extend(self.falhas);
        limites::aplicar_ao_laudo(laudo);
        cruzamentos::aplicar(laudo);
    }
}

/// Um download registrado por um navegador.
struct Download {
    /// Onde o navegador gravou.
    destino: String,
    tamanho: Option<u64>,
    /// Da primeira (a pedida) à última (de onde veio o conteúdo).
    enderecos: Vec<String>,
    pagina: Option<String>,
    inicio: Option<Data>,
    fim: Option<Data>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Forca {
    Caminho,
    NomeETamanho,
}

struct Banco {
    navegador: &'static str,
    perfil: String,
    caminho: PathBuf,
    ler: fn(&Connection, usize) -> rusqlite::Result<Vec<Download>>,
}

/// Procura `arquivo` no histórico de downloads dos navegadores em `pastas`.
pub fn consultar_navegadores(pastas: &PastasDeNavegadores, arquivo: &Path) -> Consulta {
    let mut consulta = Consulta::default();
    let procurado = std::path::absolute(arquivo).unwrap_or_else(|_| arquivo.to_owned());
    let tamanho = std::fs::metadata(&procurado).map(|m| m.len()).ok();
    let bancos = bancos(pastas);

    let mut achados = Vec::new();
    let mut lidos = Vec::new();
    for banco in &bancos {
        // O nome do perfil é o de uma pasta do usuário: só no app.
        let onde = format!("{} (perfil {})", banco.navegador, banco.perfil);
        match ler_copia(banco) {
            Ok(downloads) => {
                lidos.push(banco.navegador);
                for download in downloads {
                    if let Some(forca) = casar(&download, &procurado, tamanho) {
                        achados.push((forca, banco.navegador, download));
                    }
                }
            }
            Err(motivo) => consulta.falhas.push(Falha::nova(ANALISADOR, motivo).com_detalhe(onde)),
        }
    }
    // Os mais fortes primeiro; entre iguais, o mais recente.
    achados.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| quando(&b.2).cmp(&quando(&a.2))));

    registrar(&mut consulta, &bancos, &lidos, achados.len());
    for (i, (forca, navegador, download)) in achados.into_iter().take(MAX_CORRESPONDENCIAS).enumerate() {
        descrever(&mut consulta.dados, i + 1, forca, navegador, download);
    }
    consulta
}

fn quando(download: &Download) -> Option<jiff::civil::DateTime> {
    download.inicio.or(download.fim).map(|d| d.local)
}

/// O laudo diz que a consulta foi feita, onde e o que ela não prova.
fn registrar(consulta: &mut Consulta, bancos: &[Banco], lidos: &[&'static str], correspondencias: usize) {
    const FONTE: &str = FONTE_DA_CONSULTA;
    let mut nomes = lidos.to_vec();
    nomes.dedup();
    let mut partes: Vec<&dyn Parte> = vec![&"Feita em "];
    for (i, nome) in nomes.iter().enumerate() {
        if i > 0 {
            partes.push(&", ");
        }
        partes.push(nome);
    }
    let historicos = lidos.len();
    partes.push(&" (");
    partes.push(&historicos);
    partes.push(&" histórico(s)): ");
    let resultado: Fixo = if bancos.is_empty() {
        "Feita: nenhum histórico de navegador foi encontrado neste computador".into()
    } else if lidos.is_empty() {
        "Feita, mas nenhum histórico pôde ser lido".into()
    } else if correspondencias == 0 {
        partes.push(
            &"nenhum download correspondente. Isso não prova que o arquivo não foi baixado (histórico apagado, janela \
              anônima ou outro computador)",
        );
        Fixo::compor(&partes)
    } else {
        partes.push(&correspondencias);
        partes.push(&" download(s) correspondente(s)");
        Fixo::compor(&partes)
    };
    consulta.dados.push(Dado::fato("Consulta aos navegadores", resultado, FONTE));
    if correspondencias > MAX_CORRESPONDENCIAS {
        let aviso = Fixo::compor(&[&"Só os ", &MAX_CORRESPONDENCIAS, &" primeiros são descritos"]);
        consulta.dados.push(Dado::fato("Downloads não listados", aviso, FONTE));
    }
    for banco in bancos {
        consulta.dados.push(Dado::fato("Histórico procurado em", banco.caminho.display().to_string(), FONTE));
    }
}

fn descrever(dados: &mut Vec<Dado>, numero: usize, forca: Forca, navegador: &'static str, download: Download) {
    // Endereços e caminhos são `String`: não saem do app. Datas e a força saem.
    let fonte = Fixo::compor(&[&DO_HISTORICO, &navegador]);
    let campo = |nome: &'static str| Fixo::compor(&[&"Download ", &numero, &": ", &nome]);
    let como = match forca {
        Forca::Caminho => "Mesmo caminho (correspondência forte)",
        Forca::NomeETamanho => "Mesmo nome e tamanho, em outro caminho (correspondência fraca: pode ser outro arquivo)",
    };
    dados.push(Dado::indicio(campo("correspondência"), como, fonte.clone()));
    let mut enderecos = vec![("baixado de", download.enderecos.last().cloned())];
    let pedido = download.enderecos.first().filter(|p| Some(*p) != download.enderecos.last());
    enderecos.push(("endereço pedido antes do redirecionamento", pedido.cloned()));
    enderecos.push(("página de origem", download.pagina));
    enderecos.push(("gravado em", Some(download.destino)));
    for (nome, valor) in enderecos {
        if let Some(valor) = valor {
            dados.push(Dado::indicio(campo(nome), valor, fonte.clone()));
        }
    }
    for (nome, data) in [("início", download.inicio), ("fim", download.fim)] {
        if let Some(data) = data {
            dados.push(Dado::indicio(campo(nome), data, fonte.clone()));
        }
    }
}

/// Perfis com histórico em cada pasta base.
fn bancos(pastas: &PastasDeNavegadores) -> Vec<Banco> {
    let mut bancos = Vec::new();
    let mut juntar = |navegador: &'static str, base: &Path, arquivo: &str, ler| {
        // O Opera guarda o perfil na própria pasta base; os outros, em subpastas.
        let subpastas = std::fs::read_dir(base).into_iter().flatten().flatten().map(|e| e.path());
        let mut perfis: Vec<PathBuf> = std::iter::once(base.to_owned()).chain(subpastas).collect();
        perfis.sort();
        for perfil in perfis {
            let caminho = perfil.join(arquivo);
            if caminho.is_file() {
                let perfil = perfil.file_name().unwrap_or_default().to_string_lossy().into_owned();
                bancos.push(Banco { navegador, perfil, caminho, ler });
            }
        }
    };
    for &(navegador, ref base) in &pastas.chromium {
        juntar(navegador, base, "History", chromium::ler);
    }
    for base in &pastas.firefox {
        juntar("Firefox", base, "places.sqlite", firefox::ler);
    }
    bancos
}

/// Copia o banco e o diário `-wal` para uma pasta temporária, lê e apaga.
fn ler_copia(banco: &Banco) -> Result<Vec<Download>, &'static str> {
    const COPIA: &str = "o histórico não pôde ser copiado; feche o navegador e tente de novo";
    // Apagada ao sair da função, também quando há erro.
    let pasta = tempfile::tempdir().map_err(|_| "não foi possível criar a pasta temporária")?;
    let copia = pasta.path().join("historico");
    if std::fs::metadata(&banco.caminho).map_err(|_| COPIA)?.len() > MAX_BANCO {
        return Err("o histórico é grande demais");
    }
    std::fs::copy(&banco.caminho, &copia).map_err(|_| COPIA)?;
    let mut diario = banco.caminho.clone().into_os_string();
    diario.push("-wal");
    if Path::new(&diario).is_file() {
        std::fs::copy(&diario, pasta.path().join("historico-wal")).map_err(|_| COPIA)?;
    }

    const LEITURA: &str = "o histórico não pôde ser lido: a base de dados do navegador está incompleta ou tem outro formato";
    let conexao = Connection::open_with_flags(&copia, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|_| LEITURA)?;
    preparar(&conexao).map_err(|_| LEITURA)?;
    (banco.ler)(&conexao, MAX_LINHAS).map_err(|_| LEITURA)
    // A conexão é fechada antes de a pasta ser apagada, por ter sido declarada depois.
}

/// O banco vem de fora: nada do esquema dele executa funções, e os textos têm teto.
fn preparar(conexao: &Connection) -> rusqlite::Result<()> {
    conexao.pragma_update(None, "trusted_schema", false)?;
    conexao.set_limit(Limit::SQLITE_LIMIT_LENGTH, 1024 * 1024)?;
    Ok(())
}

/// Confere que são tabelas de verdade: uma visão com o mesmo nome poderia rodar sem fim.
fn exigir_tabelas(conexao: &Connection, nomes: &[&str]) -> rusqlite::Result<()> {
    for nome in nomes {
        conexao.query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1", [nome], |_| Ok(()))?;
    }
    Ok(())
}

/// Microssegundos desde 1970 para a hora local, com o fuso.
fn data_de_microssegundos(micros: i64) -> Option<Data> {
    let local = Timestamp::from_microsecond(micros).ok()?.to_zoned(TimeZone::system());
    Some(Data { local: local.datetime(), fuso: Some(local.offset()) })
}

fn normalizar(caminho: &str) -> String {
    let caminho = caminho.replace('/', "\\");
    caminho.strip_prefix(r"\\?\").unwrap_or(&caminho).to_lowercase()
}

fn casar(download: &Download, procurado: &Path, tamanho: Option<u64>) -> Option<Forca> {
    let destino = normalizar(&download.destino);
    let procurado = normalizar(&procurado.to_string_lossy());
    if destino == procurado {
        return Some(Forca::Caminho);
    }
    let nome = |c: &str| c.rsplit('\\').next().map(str::to_owned);
    let mesmo_nome = nome(&destino).is_some_and(|n| !n.is_empty() && Some(n) == nome(&procurado));
    let mesmo_tamanho = tamanho.is_some_and(|t| t > 0 && download.tamanho == Some(t));
    (mesmo_nome && mesmo_tamanho).then_some(Forca::NomeETamanho)
}

#[cfg(test)]
mod testes_de_saida {
    use super::*;
    use crate::{Dado, Secao, TipoSecao};

    #[test]
    fn o_historico_nao_sai_do_app() {
        let arquivo = std::env::current_exe().unwrap();
        let mut laudo = crate::analisar(&arquivo).unwrap();
        let marca = Dado::indicio("Download 1: baixado de", "https://exemplo.invalido/x", "Histórico do Chrome").liberar();
        laudo.secoes.push(Secao { tipo: TipoSecao::Origem, grupo: None, dados: vec![marca] });
        Consulta::default().acrescentar_a(&mut laudo);
        let fora = laudo.para_fora().para_json().unwrap();
        assert!(laudo.para_json().unwrap().contains("exemplo.invalido"));
        assert!(!fora.contains("exemplo.invalido") && !fora.contains("Histórico do"), "{fora}");
    }
}
