//! O arquivo de exemplo da primeira abertura: um PDF fictício com texto escondido.

use std::io;

const NOME: &str = "exemplo do Vestígio - proposta com tarja.pdf";
static CONTEUDO: &[u8] = include_bytes!("../../../../exemplos/proposta-com-tarja.pdf");

/// Grava o exemplo na pasta temporária e devolve o caminho. Se já está lá, não grava de novo.
pub fn gravar() -> io::Result<String> {
    let caminho = std::env::temp_dir().join(NOME);
    if std::fs::read(&caminho).ok().as_deref() != Some(CONTEUDO) {
        std::fs::write(&caminho, CONTEUDO)?;
    }
    Ok(caminho.display().to_string())
}

#[cfg(test)]
mod testes {
    /// O exemplo serve para mostrar o app achando algo.
    #[test]
    fn o_exemplo_tem_alerta() {
        let caminho = super::gravar().unwrap();
        assert!(!nucleo::analisar(std::path::Path::new(&caminho)).unwrap().alertas.is_empty());
    }
}
