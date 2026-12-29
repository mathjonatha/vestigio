//! O processo que usa a internet, e a conversa dele com o app: uma linha de JSON por
//! novidade, na saída padrão.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::rede::{self, Falha};
use crate::{ASSINATURA, MANIFESTO, Manifesto, PROGRAMA, VERSAO, maior, manifesto, troca};

const MODO: &str = "--atualizar";
const MODO_VERSAO: &str = "--versao";
const REPOSITORIO: &str = "/mathjonatha/vestigio/releases";
const MAX_MANIFESTO: usize = 64 * 1024;
const SEM_JANELA: u32 = 0x0800_0000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Novidade {
    EmDia,
    /// Baixando a versão, com a porcentagem.
    Baixando {
        versao: String,
        porcento: u8,
    },
    /// Já está no lugar da atual: vale na próxima abertura.
    Pronta {
        versao: String,
        novidades: Vec<String>,
    },
    Falhou(String),
}

/// No processo filho, ou com `--versao`. `None` quando este é o programa normal.
pub fn atender() -> Option<ExitCode> {
    let mut argumentos = std::env::args_os().skip(1);
    let modo = argumentos.next()?;
    if modo == MODO_VERSAO {
        let _ = writeln!(std::io::stdout(), "{VERSAO}");
        return Some(ExitCode::SUCCESS);
    }
    if modo != MODO {
        return None;
    }
    let ultima = std::env::current_exe().map_err(|_| "o app não achou o próprio arquivo".to_owned()).and_then(|exe| buscar(&exe, &dizer));
    dizer(&ultima.unwrap_or_else(Novidade::Falhou));
    Some(ExitCode::SUCCESS)
}

fn dizer(novidade: &Novidade) {
    if let Ok(json) = serde_json::to_string(novidade) {
        let _ = writeln!(std::io::stdout(), "{json}");
    }
}

fn explicar(falha: Falha) -> String {
    match falha {
        Falha::SemConexao => "não foi possível falar com o GitHub: confira a internet".to_owned(),
        Falha::Resposta(404) => "ainda não há versão publicada com atualização".to_owned(),
        Falha::Resposta(codigo) => format!("o GitHub respondeu com o código {codigo}"),
        Falha::Interrompido(motivo) => motivo.to_owned(),
    }
}

/// Uma busca de cada vez, mesmo com duas janelas abertas.
fn trava(exe: &Path) -> Result<Option<File>, String> {
    let aberta = OpenOptions::new().write(true).create(true).truncate(false).open(exe.with_file_name("vestigio.trava"));
    let arquivo =
        aberta.map_err(|_| "a pasta do app não aceita gravação: mova o app para uma pasta sua ou baixe a versão nova".to_owned())?;
    match arquivo.try_lock() {
        Ok(()) => Ok(Some(arquivo)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e.to_string()),
    }
}

fn buscar(exe: &Path, dizer: &dyn Fn(&Novidade)) -> Result<Novidade, String> {
    let json = rede::ler(&format!("{REPOSITORIO}/latest/download/{MANIFESTO}"), MAX_MANIFESTO).map_err(explicar)?;
    let assinatura = rede::ler(&format!("{REPOSITORIO}/latest/download/{ASSINATURA}"), MAX_MANIFESTO).map_err(explicar)?;
    let publicada = Manifesto::conferir(&json, &String::from_utf8_lossy(&assinatura))?;
    if !maior(&publicada.versao, VERSAO) {
        return Ok(Novidade::EmDia);
    }
    let pronta = Novidade::Pronta { versao: publicada.versao.clone(), novidades: publicada.novidades.clone() };
    let caminho_da_trava = exe.with_file_name("vestigio.trava");
    let Some(trava) = trava(exe)? else { return Ok(Novidade::EmDia) };
    // Outra janela pode já ter trocado: o que está no lugar é desta versão?
    let feito = if troca::testar(exe, &publicada.versao) { Ok(()) } else { instalar(exe, &publicada, dizer) };
    drop(trava);
    let _ = fs::remove_file(caminho_da_trava);
    feito.map(|()| pronta)
}

fn instalar(exe: &Path, publicada: &Manifesto, dizer: &dyn Fn(&Novidade)) -> Result<(), String> {
    let novo = troca::do_novo(exe);
    let feito = baixar(&novo, publicada, dizer).and_then(|()| {
        if !troca::testar(&novo, &publicada.versao) {
            return Err("a versão nova não abriu neste computador, e a atual foi mantida".to_owned());
        }
        troca::trocar(exe, &novo).map_err(|e| format!("a versão nova não pôde ser posta no lugar, e a atual foi mantida: {e}"))
    });
    let _ = fs::remove_file(&novo);
    feito
}

fn baixar(novo: &Path, publicada: &Manifesto, dizer: &dyn Fn(&Novidade)) -> Result<(), String> {
    let mut arquivo = File::create(novo).map_err(|e| format!("a versão nova não pôde ser gravada: {e}"))?;
    let (mut resumo, mut lidos, mut dito) = (Sha256::new(), 0u64, 0u8);
    // O endereço é montado aqui: nada do manifesto escolhe de onde se baixa.
    rede::baixar(&format!("{REPOSITORIO}/download/v{}/{PROGRAMA}", publicada.versao), |pedaco| {
        lidos += pedaco.len() as u64;
        if lidos > publicada.tamanho {
            return Err("o arquivo publicado não é o que foi assinado, e foi recusado");
        }
        resumo.update(pedaco);
        arquivo.write_all(pedaco).map_err(|_| "faltou espaço para baixar a versão nova")?;
        let porcento = (lidos * 100 / publicada.tamanho) as u8;
        if porcento > dito {
            dito = porcento;
            dizer(&Novidade::Baixando { versao: publicada.versao.clone(), porcento });
        }
        Ok(())
    })
    .map_err(explicar)?;
    arquivo.sync_all().map_err(|e| e.to_string())?;
    let certo = lidos == publicada.tamanho && manifesto::em_hex(&resumo.finalize()).eq_ignore_ascii_case(&publicada.sha256);
    if certo { Ok(()) } else { Err("o arquivo baixado não é o que foi assinado, e foi recusado".to_owned()) }
}

/// No app: abre o processo que procura a versão nova e passa cada novidade a `receber`, até
/// ele terminar. Bloqueia: chame de uma thread.
pub fn procurar(mut receber: impl FnMut(Novidade)) {
    let filho = std::env::current_exe().and_then(|exe| {
        Command::new(exe).arg(MODO).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(SEM_JANELA).spawn()
    });
    let Ok(mut filho) = filho else { return receber(Novidade::Falhou("a procura por versão nova não começou".into())) };
    let mut terminou = false;
    for linha in filho.stdout.take().into_iter().flat_map(|s| BufReader::new(s).lines()).map_while(Result::ok) {
        if let Ok(novidade) = serde_json::from_str::<Novidade>(&linha) {
            terminou = !matches!(novidade, Novidade::Baixando { .. });
            receber(novidade);
        }
    }
    let _ = filho.wait();
    if !terminou {
        receber(Novidade::Falhou("a procura por versão nova parou no meio".into()));
    }
}
