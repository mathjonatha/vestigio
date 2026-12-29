//! `vestigio-cli <arquivo>`: o laudo em JSON na saída padrão. Com `--pdf`, `--xlsx` ou
//! `--manifesto`, grava documentos; `--conferir` confere um manifesto. `--navegadores`
//! procura o arquivo no histórico de downloads.
//!
//! A leitura do arquivo roda no processo isolado, com os mesmos limites do app: o próprio
//! executável faz o papel do filho.

mod conferir;
mod exportar;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use isolamento::Cancelamento;
use nucleo::{Laudo, PastasDeNavegadores, consultar_navegadores};

const USO: &str = "Uso: vestigio-cli <arquivo> [--navegadores]
     vestigio-cli <arquivos...> [--pdf <destino>] [--xlsx <destino>] [--manifesto <destino>]
              [--responsavel <nome>] [--caso <nome>] [--navegadores]
     vestigio-cli --conferir <manifesto>
  --navegadores  procura o arquivo no histórico de downloads dos navegadores deste usuário";

#[derive(Default)]
pub struct Pedido {
    pub arquivos: Vec<PathBuf>,
    pub pdf: Option<PathBuf>,
    pub xlsx: Option<PathBuf>,
    pub manifesto: Option<PathBuf>,
    pub responsavel: Option<String>,
    pub caso: Option<String>,
    pub conferir: Option<PathBuf>,
    pub navegadores: bool,
}

fn ler(argumentos: impl Iterator<Item = OsString>) -> Option<Pedido> {
    let mut pedido = Pedido::default();
    let mut argumentos = argumentos.peekable();
    while let Some(argumento) = argumentos.next() {
        let Some(opcao) = argumento.to_str().filter(|a| a.starts_with("--")) else {
            pedido.arquivos.push(argumento.into());
            continue;
        };
        if opcao == "--navegadores" {
            pedido.navegadores = true;
            continue;
        }
        let valor = argumentos.next()?;
        match opcao {
            "--pdf" => pedido.pdf = Some(valor.into()),
            "--xlsx" => pedido.xlsx = Some(valor.into()),
            "--manifesto" => pedido.manifesto = Some(valor.into()),
            "--responsavel" => pedido.responsavel = Some(valor.into_string().ok()?),
            "--caso" => pedido.caso = Some(valor.into_string().ok()?),
            "--conferir" => pedido.conferir = Some(valor.into()),
            _ => return None,
        }
    }
    Some(pedido)
}

fn main() -> ExitCode {
    if let Some(codigo) = isolamento::atender() {
        return codigo;
    }
    let Some(pedido) = ler(std::env::args_os().skip(1)) else { return uso() };
    let exporta = pedido.pdf.is_some() || pedido.xlsx.is_some() || pedido.manifesto.is_some();
    let resultado = match (&pedido.conferir, pedido.arquivos.as_slice()) {
        (Some(manifesto), []) if !exporta => conferir::conferir(manifesto),
        (None, [_, ..]) if exporta => exportar::exportar(&pedido).map(|()| ExitCode::SUCCESS),
        (None, [arquivo]) => em_json(arquivo, pedido.navegadores).map(|()| ExitCode::SUCCESS),
        _ => return uso(),
    };
    resultado.unwrap_or_else(|erro| {
        eprintln!("Erro: {erro}");
        ExitCode::FAILURE
    })
}

fn uso() -> ExitCode {
    eprintln!("{USO}");
    ExitCode::from(2)
}

/// O laudo de um arquivo. O histórico dos navegadores é dado pessoal: só é lido a pedido.
pub fn analisar(arquivo: &Path, navegadores: bool) -> Result<Laudo, String> {
    let json = isolamento::analisar(arquivo, &Cancelamento::default()).map_err(|e| format!("{}: {e}", arquivo.display()))?;
    let mut laudo = Laudo::de_json(&json).map_err(|e| e.to_string())?;
    if navegadores {
        consultar_navegadores(&PastasDeNavegadores::do_usuario(), arquivo).acrescentar_a(&mut laudo);
    }
    Ok(laudo)
}

fn em_json(arquivo: &Path, navegadores: bool) -> Result<(), String> {
    let json = analisar(arquivo, navegadores)?.para_json().map_err(|e| e.to_string())?;
    println!("{json}");
    Ok(())
}
