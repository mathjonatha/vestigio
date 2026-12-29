//! Os arquivos `$I` da Lixeira: o caminho original, o tamanho e a data da exclusão.

use crate::bytes::{u32_em, u64_em, utf16};

#[derive(Debug, PartialEq, Eq)]
pub struct Excluido {
    pub caminho: String,
    pub tamanho: u64,
    /// Quando foi para a Lixeira, em FILETIME.
    pub quando: u64,
}

/// Versão 1 (até o Windows 8.1) tem o caminho em espaço fixo; a 2, com o comprimento.
pub fn ler(b: &[u8]) -> Option<Excluido> {
    let (tamanho, quando) = (u64_em(b, 8)?, u64_em(b, 16)?);
    let caminho = match u64_em(b, 0)? {
        1 => utf16(b.get(24..24 + 520)?),
        2 => {
            let letras = (u32_em(b, 24)? as usize).min(32_768);
            utf16(b.get(28..28 + letras * 2)?)
        }
        _ => return None,
    };
    (!caminho.is_empty()).then_some(Excluido { caminho, tamanho, quando })
}
