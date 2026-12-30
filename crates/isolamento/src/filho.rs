//! Os dois lados da análise isolada: quem pede e o processo que analisa.

use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::{PoisonError, RwLock};

use nucleo::{Consulta, Figura, Interrupcao, Laudo};
use vestigios::Locais;

use crate::{Cancelamento, Erro, Limites, executar};

const MODO: &str = "--analisar-isolado";
/// Extrai a ficha de comparação em vez do laudo.
const MODO_FICHA: &str = "--extrair-ficha";
const MODO_FIGURAS: &str = "--figuras-isoladas";
/// Uma imagem só, para a comparação.
const MODO_FIGURA: &str = "--figura-isolada";
/// Só o que não depende do leitor, depois de a análise completa morrer.
const MODO_BASICO: &str = "--analisar-basico";
/// O que este computador guarda sobre o arquivo, a pedido do usuário.
const MODO_VESTIGIOS: &str = "--vestigios-isolados";
/// Largura e altura máximas, em pontos, das figuras para mostrar.
const LADO: u16 = 360;

/// No processo filho: analisa, escreve o JSON e devolve o código de saída.
/// `None` quando este é o programa normal.
pub fn atender() -> Option<ExitCode> {
    // No app, no servidor e no filho: antes de ler qualquer coisa.
    crate::job::sem_relatorio_de_erros();
    let mut argumentos = std::env::args_os().skip(1);
    let modo = argumentos.next();
    if [MODO, MODO_FICHA, MODO_FIGURA, MODO_FIGURAS, MODO_BASICO, MODO_VESTIGIOS].iter().any(|m| modo.as_deref() == Some(OsStr::new(m))) {
        crate::alocador::ligar();
        crate::job::sem_memoria_no_relatorio();
    }
    if modo.as_deref() == Some(OsStr::new(MODO_FIGURAS)) {
        let arquivo = argumentos.next().unwrap_or_default();
        return Some(desenhar(Path::new(&arquivo)));
    }
    if modo.as_deref() == Some(OsStr::new(MODO_FIGURA)) {
        let arquivo = argumentos.next().unwrap_or_default();
        return Some(entregar(nucleo::figura_do_arquivo(Path::new(&arquivo), LADO).map(|f| vec![f])));
    }
    if modo.as_deref() == Some(OsStr::new(MODO_BASICO)) {
        let motivo = argumentos.next().and_then(|m| motivo_de(m.to_str()?)).unwrap_or(Interrupcao::Quebra);
        let arquivo = argumentos.next().unwrap_or_default();
        return Some(escrever(nucleo::analisar_basico(Path::new(&arquivo), motivo)));
    }
    if modo.as_deref() == Some(OsStr::new(MODO_FICHA)) {
        let arquivo = argumentos.next().unwrap_or_default();
        return Some(escrever_json(nucleo::extrair_impressao(Path::new(&arquivo)).and_then(|f| f.para_json())));
    }
    if modo.as_deref() == Some(OsStr::new(MODO_VESTIGIOS)) {
        let locais = argumentos.next().and_then(|l| serde_json::from_str::<Locais>(l.to_str()?).ok()).unwrap_or_default();
        let arquivo = argumentos.next().unwrap_or_default();
        let consulta = vestigios::consultar(&locais, Path::new(&arquivo));
        return Some(match serde_json::to_string(&(consulta.dados, consulta.falhas)) {
            Ok(json) if writeln!(std::io::stdout(), "{json}").is_ok() => ExitCode::SUCCESS,
            _ => ExitCode::FAILURE,
        });
    }
    if modo.as_deref() != Some(OsStr::new(MODO)) {
        return None;
    }
    let arquivo = argumentos.next().unwrap_or_default();
    let arquivo = Path::new(&arquivo);
    Some(escrever(nucleo::analisar(arquivo).map(|mut laudo| {
        // Um atalho é um arquivo como outro: o que está escrito nele entra no laudo.
        vestigios::do_arquivo(arquivo, &mut laudo);
        laudo
    })))
}

/// O `ExifTool.exe` que o usuário apontou, passado aos processos de análise.
static EXIFTOOL: RwLock<Option<PathBuf>> = RwLock::new(None);

pub fn definir_exiftool(caminho: Option<PathBuf>) {
    *EXIFTOOL.write().unwrap_or_else(PoisonError::into_inner) = caminho;
}

/// Põe em disco o ExifTool que vem no app, sem esperar: a primeira análise já o encontra.
pub fn preparar_exiftool() {
    std::thread::spawn(exiftool::preparado);
}

/// O que o usuário apontou, se ainda estiver lá, ou o que vem no app.
fn exiftool_em_uso() -> Option<PathBuf> {
    let escolhido = EXIFTOOL.read().unwrap_or_else(PoisonError::into_inner).clone().filter(|c| c.is_file());
    escolhido.or_else(|| exiftool::preparado().map(Path::to_owned))
}

/// No filho: o laudo em JSON na saída padrão, ou o motivo na de erros.
fn escrever(laudo: Result<Laudo, nucleo::Erro>) -> ExitCode {
    escrever_json(laudo.and_then(|l| l.para_json()))
}

fn escrever_json(json: Result<String, nucleo::Erro>) -> ExitCode {
    match json {
        // Se o pai parou de ler, não há a quem avisar: basta sair com erro.
        Ok(json) => match writeln!(std::io::stdout(), "{json}") {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        Err(erro) => {
            eprintln!("{erro}");
            ExitCode::FAILURE
        }
    }
}

const MOTIVOS: [(&str, Interrupcao); 3] =
    [("memoria", Interrupcao::Memoria), ("tempo", Interrupcao::Tempo), ("quebra", Interrupcao::Quebra)];

fn motivo_de(nome: &str) -> Option<Interrupcao> {
    MOTIVOS.iter().find(|(n, _)| *n == nome).map(|(_, m)| *m)
}

/// Analisa `arquivo` em outro processo, com os limites padrão, e devolve o JSON do laudo.
pub fn analisar(arquivo: &Path, cancelamento: &Cancelamento) -> Result<String, Erro> {
    analisar_com(arquivo, &Limites::default(), cancelamento)
}

/// Como [`analisar`], com outros limites.
pub fn analisar_com(arquivo: &Path, limites: &Limites, cancelamento: &Cancelamento) -> Result<String, Erro> {
    let mut comando = Command::new(std::env::current_exe().map_err(Erro::Inicio)?);
    comando.arg(MODO).arg(arquivo);
    if let Some(exiftool) = exiftool_em_uso() {
        comando.env(nucleo::VARIAVEL_EXIFTOOL, exiftool);
    }
    let erro = match executar(comando, limites, cancelamento) {
        Ok(json) => return Ok(json),
        Err(erro) => erro,
    };
    // O filho morreu lendo: o que não depende do leitor ainda vale, com a falha dita.
    let motivo = match erro {
        Erro::Memoria(_) => "memoria",
        Erro::Tempo(_) => "tempo",
        Erro::Inesperado(_) => "quebra",
        outro => return Err(outro),
    };
    let mut basico = Command::new(std::env::current_exe().map_err(Erro::Inicio)?);
    basico.arg(MODO_BASICO).arg(motivo).arg(arquivo);
    executar(basico, limites, cancelamento).map_err(|_| erro)
}

/// No filho: a foto e a miniatura, cada uma numa linha `largura altura bytes-em-hexadecimal`.
fn desenhar(arquivo: &Path) -> ExitCode {
    entregar(nucleo::foto_e_miniatura(arquivo, LADO).map(|(foto, miniatura)| vec![foto, miniatura]))
}

fn entregar(figuras: Result<Vec<Figura>, nucleo::Erro>) -> ExitCode {
    match figuras {
        Ok(figuras) => {
            let mut saida = std::io::stdout().lock();
            for f in figuras {
                let hex: String = f.rgba.iter().map(|b| format!("{b:02x}")).collect();
                if writeln!(saida, "{} {} {hex}", f.largura, f.altura).is_err() {
                    return ExitCode::FAILURE;
                }
            }
            ExitCode::SUCCESS
        }
        Err(erro) => {
            eprintln!("{erro}");
            ExitCode::FAILURE
        }
    }
}

/// A foto e a miniatura de `arquivo`, decodificadas em outro processo. Aqui só chegam
/// pontos, conferidos.
pub fn figuras(arquivo: &Path, cancelamento: &Cancelamento) -> Result<[Figura; 2], Erro> {
    let mut comando = Command::new(std::env::current_exe().map_err(Erro::Inicio)?);
    comando.arg(MODO_FIGURAS).arg(arquivo);
    let limites = Limites { tempo: std::time::Duration::from_secs(30), ..Limites::default() };
    ler_figuras(&executar(comando, &limites, cancelamento)?)
}

/// Uma imagem de `arquivo`, decodificada em outro processo.
pub fn figura(arquivo: &Path, cancelamento: &Cancelamento) -> Result<Figura, Erro> {
    let mut comando = Command::new(std::env::current_exe().map_err(Erro::Inicio)?);
    comando.arg(MODO_FIGURA).arg(arquivo);
    let limites = Limites { tempo: std::time::Duration::from_secs(30), ..Limites::default() };
    let [figura] = ler_figuras(&executar(comando, &limites, cancelamento)?)?;
    Ok(figura)
}

/// O filho leu um arquivo hostil: a saída dele é conferida como qualquer entrada.
fn ler_figuras<const N: usize>(saida: &str) -> Result<[Figura; N], Erro> {
    let ruim = || Erro::DoFilho("as figuras vieram incompletas".into());
    let mut linhas = saida.lines().map(|linha| {
        let mut partes = linha.split(' ');
        let mut numero = || partes.next()?.parse::<u16>().ok().filter(|n| (1..=LADO).contains(n));
        let (largura, altura) = (numero()?, numero()?);
        let hex = partes.next()?.as_bytes();
        if hex.len() != usize::from(largura) * usize::from(altura) * 8 {
            return None;
        }
        let byte = |par: &[u8; 2]| u8::from_str_radix(std::str::from_utf8(par).ok()?, 16).ok();
        let rgba = hex.as_chunks::<2>().0.iter().map(byte).collect::<Option<Vec<u8>>>()?;
        Some(Figura { largura, altura, rgba })
    });
    let mut proxima = || linhas.next().flatten().ok_or_else(ruim);
    let mut lidas = Vec::with_capacity(N);
    for _ in 0..N {
        lidas.push(proxima()?);
    }
    lidas.try_into().map_err(|_| ruim())
}

/// Extrai em outro processo a ficha de comparação de `arquivo` e devolve o JSON dela
/// (ler com `nucleo::Impressao::de_json`).
pub fn extrair_ficha(arquivo: &Path, cancelamento: &Cancelamento) -> Result<String, Erro> {
    extrair_ficha_com(arquivo, &Limites::default(), cancelamento)
}

/// Como [`extrair_ficha`], com outros limites.
pub fn extrair_ficha_com(arquivo: &Path, limites: &Limites, cancelamento: &Cancelamento) -> Result<String, Erro> {
    let mut comando = Command::new(std::env::current_exe().map_err(Erro::Inicio)?);
    comando.arg(MODO_FICHA).arg(arquivo);
    executar(comando, limites, cancelamento)
}

/// Procura `arquivo` nos `locais` deste computador, em outro processo.
pub fn procurar_vestigios(locais: &Locais, arquivo: &Path, cancelamento: &Cancelamento) -> Result<Consulta, Erro> {
    let mut comando = Command::new(std::env::current_exe().map_err(Erro::Inicio)?);
    let locais = serde_json::to_string(locais).map_err(|e| Erro::DoFilho(e.to_string()))?;
    comando.arg(MODO_VESTIGIOS).arg(locais).arg(arquivo);
    let limites = Limites { tempo: std::time::Duration::from_secs(3 * 60), ..Limites::default() };
    let json = executar(comando, &limites, cancelamento)?;
    let (dados, falhas) = serde_json::from_str(&json).map_err(|_| Erro::DoFilho("a resposta veio incompleta".into()))?;
    Ok(Consulta { dados, falhas })
}

#[cfg(test)]
mod testes {
    use super::ler_figuras;

    #[test]
    fn so_aceita_figuras_do_tamanho_que_dizem() {
        let boa = "1 1 ff0000ff\n2 1 00000000ffffffff";
        let [a, b] = ler_figuras::<2>(boa).unwrap();
        assert_eq!((a.rgba, b.largura, b.rgba.len()), (vec![255, 0, 0, 255], 2, 8));
        for ruim in ["", "1 1 ff0000ff", "9999 1 ff\n1 1 ff0000ff", "2 2 ff\n1 1 ff0000ff", "1 1 zz0000ff\n1 1 ff0000ff"] {
            assert!(ler_figuras::<2>(ruim).is_err(), "{ruim:?}");
        }
    }
}
