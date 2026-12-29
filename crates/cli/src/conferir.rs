//! `--conferir`: os arquivos do manifesto ainda são os mesmos?

use std::fs::File;
use std::path::{Component, Path, PathBuf, Prefix};
use std::process::ExitCode;

use relatorio::{Arquivo, Manifesto, Situacao, sha256_de};

pub fn conferir(manifesto: &Path) -> Result<ExitCode, String> {
    let json = std::fs::read_to_string(manifesto).map_err(|e| format!("{} não pôde ser lido: {e}", manifesto.display()))?;
    let lido = Manifesto::de_json(&json)?;
    let pasta = manifesto.parent().unwrap_or(Path::new("."));
    let resultados = lido.conferir(|arquivo, saida| {
        let caminho = local(pasta, arquivo, saida)?;
        sha256_de(File::open(caminho).ok()?).ok()
    });
    let mut tudo_igual = !resultados.is_empty();
    for (arquivo, situacao) in resultados {
        let palavra = match situacao {
            Situacao::Igual => "igual  ",
            Situacao::Mudou => "MUDOU  ",
            Situacao::Ausente => "AUSENTE",
        };
        tudo_igual &= situacao == Situacao::Igual;
        println!("{palavra}  {}", arquivo.caminho);
    }
    Ok(if tudo_igual { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

/// O manifesto pode vir de fora: saída só ao lado dele, e entrada só em disco local, para
/// conferir não virar acesso à rede.
fn local(pasta: &Path, arquivo: &Arquivo, saida: bool) -> Option<PathBuf> {
    let caminho = Path::new(&arquivo.caminho);
    if saida {
        let nome = caminho.file_name().filter(|n| Path::new(n) == caminho)?;
        return Some(pasta.join(nome));
    }
    match caminho.components().next() {
        Some(Component::Prefix(p)) if !matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) => None,
        _ => Some(caminho.to_owned()),
    }
}
