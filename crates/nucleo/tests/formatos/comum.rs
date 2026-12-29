use std::path::PathBuf;

use nucleo::{Dado, Laudo, analisar};
use tempfile::TempDir;

pub fn criar(nome: &str, conteudo: &[u8]) -> (TempDir, PathBuf) {
    let pasta = tempfile::tempdir().unwrap();
    let caminho = pasta.path().join(nome);
    std::fs::write(&caminho, conteudo).unwrap();
    (pasta, caminho)
}

/// Analisa o conteúdo e confere que o arquivo não foi tocado.
pub fn laudo_de(nome: &str, conteudo: &[u8]) -> Laudo {
    let (_pasta, caminho) = criar(nome, conteudo);
    let laudo = analisar(&caminho).unwrap();
    assert!(laudo.inalterado);
    // Uma continuação de linha mal escrita deixa uma barra no meio da frase.
    let frases = laudo.alertas.iter().map(|a| (&a.titulo, &a.descricao));
    for (titulo, descricao) in frases {
        assert!(!descricao.contains('\\') && !descricao.contains("  "), "{titulo}: {descricao:?}");
    }
    assert_eq!(std::fs::read(&caminho).unwrap(), conteudo);
    laudo
}

/// Os dados de metadados de um grupo ("PDF", "Office"...).
pub fn metadados<'a>(laudo: &'a Laudo, grupo: &str) -> &'a [Dado] {
    laudo.secoes.iter().find(|s| s.grupo.as_deref() == Some(grupo)).map_or(&[], |s| &s.dados)
}

/// Todos os valores de um campo, na forma mostrada na tela.
pub fn valores(laudo: &Laudo, grupo: &str, campo: &str) -> Vec<String> {
    metadados(laudo, grupo).iter().filter(|d| d.campo == campo).map(|d| d.valor.to_string()).collect()
}

pub fn falhas<'a>(laudo: &'a Laudo, analisador: &str) -> Vec<&'a str> {
    laudo.falhas.iter().filter(|f| f.analisador == analisador).map(|f| &*f.motivo).collect()
}

pub fn alertas(laudo: &Laudo) -> Vec<&str> {
    laudo.alertas.iter().map(|a| &*a.titulo).collect()
}

/// `None`, com aviso, numa máquina sem o programa.
pub fn exiftool() -> Option<PathBuf> {
    let programa = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Programs\ExifTool\ExifTool.exe");
    if !programa.is_file() {
        eprintln!("AVISO: ExifTool não instalado em {}; teste com o programa real PULADO.", programa.display());
        return None;
    }
    Some(programa)
}

/// Onde no arquivo estava cada falha de um analisador.
pub fn detalhes<'a>(laudo: &'a Laudo, analisador: &str) -> Vec<&'a str> {
    laudo.falhas.iter().filter(|f| f.analisador == analisador).filter_map(|f| f.detalhe.as_deref()).collect()
}
