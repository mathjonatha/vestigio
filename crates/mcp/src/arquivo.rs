//! Gravação que não deixa arquivo pela metade.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Escreve num arquivo temporário ao lado e troca pelo destino de uma vez.
pub(crate) fn gravar(destino: &Path, conteudo: &[u8]) -> io::Result<()> {
    // Se o destino é um atalho (configuração guardada em outro lugar), troca o alvo, não o atalho.
    let destino = match fs::symlink_metadata(destino) {
        Ok(m) if m.file_type().is_symlink() => fs::canonicalize(destino)?,
        _ => destino.to_owned(),
    };
    if let Some(pasta) = destino.parent() {
        fs::create_dir_all(pasta)?;
    }
    let temporario = temporario(&destino);
    let gravou = File::create(&temporario)
        .and_then(|mut f| f.write_all(conteudo).and_then(|()| f.sync_all()))
        .and_then(|()| fs::rename(&temporario, &destino));
    if gravou.is_err() {
        // Pode nem ter sido criado.
        let _ = fs::remove_file(&temporario);
    }
    gravou
}

fn temporario(destino: &Path) -> PathBuf {
    let mut nome = destino.file_name().unwrap_or_default().to_owned();
    nome.push(format!(".{}.tmp", std::process::id()));
    destino.with_file_name(nome)
}

/// O conteúdo do arquivo, ou `None` se ele não existe.
pub(crate) fn ler(caminho: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(caminho) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Apaga; não existir não é erro.
pub(crate) fn apagar(caminho: &Path) -> io::Result<()> {
    match fs::remove_file(caminho) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}
