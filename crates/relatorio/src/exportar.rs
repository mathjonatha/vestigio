//! Os documentos de uma exportação, com nomes que não passam por cima de nada. Quem chama
//! grava; [`gravar_novo`] é o jeito de gravar sem passar por cima de nada.

use std::fs::OpenOptions;
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use crate::{Erro, Manifesto, Relatorio, pdf, sha256, xlsx};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formato {
    Pdf,
    Planilha,
}

impl Formato {
    pub fn extensao(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Planilha => "xlsx",
        }
    }
}

/// Um documento gravado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Documento {
    /// Só o nome do arquivo.
    pub nome: String,
    pub sha256: String,
}

/// Quantos nomes numerados tentar antes de desistir.
const TENTATIVAS: u32 = 1000;

/// Grava um arquivo novo em `pasta`. [`ErrorKind::AlreadyExists`] se o nome já está em uso,
/// inclusive por uma pasta, que o Windows recusaria como acesso negado.
pub fn gravar_novo(pasta: &Path, nome: &str, bytes: &[u8]) -> io::Result<()> {
    let destino = pasta.join(nome);
    match OpenOptions::new().write(true).create_new(true).open(&destino) {
        Ok(mut arquivo) => arquivo.write_all(bytes),
        Err(_) if destino.symlink_metadata().is_ok() => Err(ErrorKind::AlreadyExists.into()),
        Err(e) => Err(e),
    }
}

/// Gera os documentos pedidos e, se `manifesto`, o JSON com os hashes.
///
/// `criar` grava um arquivo **novo** e devolve [`ErrorKind::AlreadyExists`] se o nome já
/// existir: então o próximo é tentado, `nome (2).pdf`.
pub fn exportar(
    relatorio: &Relatorio,
    formatos: &[Formato],
    manifesto: bool,
    mut criar: impl FnMut(&str, &[u8]) -> io::Result<()>,
) -> Result<Vec<Documento>, Erro> {
    // Gera tudo antes de gravar: uma falha não deixa metade no disco.
    let gerados: Vec<(Formato, Vec<u8>)> = formatos
        .iter()
        .map(|&f| {
            let bytes = match f {
                Formato::Pdf => pdf(relatorio),
                Formato::Planilha => xlsx(relatorio),
            };
            bytes.map(|b| (f, b))
        })
        .collect::<Result<_, _>>()?;
    let base = relatorio.nome_base();
    let mut gravados = Vec::new();
    for (formato, bytes) in &gerados {
        let nome = com_nome_livre(&base, formato.extensao(), bytes, &mut criar)?;
        gravados.push((Documento { nome, sha256: sha256(bytes) }, bytes.as_slice()));
    }
    if manifesto {
        let saidas: Vec<(&str, &[u8])> = gravados.iter().map(|(d, b)| (d.nome.as_str(), *b)).collect();
        let json = Manifesto::novo(relatorio, &saidas).para_json();
        let nome = com_nome_livre(&format!("{base}-manifesto"), "json", json.as_bytes(), &mut criar)?;
        let mut documentos: Vec<Documento> = gravados.into_iter().map(|(d, _)| d).collect();
        documentos.push(Documento { nome, sha256: sha256(json.as_bytes()) });
        return Ok(documentos);
    }
    Ok(gravados.into_iter().map(|(d, _)| d).collect())
}

fn com_nome_livre(base: &str, extensao: &str, bytes: &[u8], criar: &mut impl FnMut(&str, &[u8]) -> io::Result<()>) -> Result<String, Erro> {
    for numero in 1..=TENTATIVAS {
        let nome = if numero == 1 { format!("{base}.{extensao}") } else { format!("{base} ({numero}).{extensao}") };
        match criar(&nome, bytes) {
            Ok(()) => return Ok(nome),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(Erro::Gravacao(nome, e)),
        }
    }
    Err(Erro::Gravacao(format!("{base}.{extensao}"), ErrorKind::AlreadyExists.into()))
}
