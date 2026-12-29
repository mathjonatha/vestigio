//! As listas de atalhos (Jump Lists, `*.automaticDestinations-ms`): um contêiner OLE com um
//! `.lnk` por entrada e a `DestList`, que diz quando cada um foi usado.

use std::io::{Read, Seek};

use crate::atalho::{self, Atalho};
use crate::bytes::{u16_em, u32_em, u64_em, utf16};

const MAX_ENTRADAS: usize = 2_000;
const MAX_FLUXO: u64 = 4 * 1024 * 1024;

pub struct Entrada {
    pub caminho: String,
    /// Último acesso, em FILETIME.
    pub usado: u64,
    pub atalho: Atalho,
}

fn fluxo<F: Read + Seek>(cfb: &mut cfb::CompoundFile<F>, nome: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    cfb.open_stream(nome).ok()?.take(MAX_FLUXO).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// `None` se não é uma lista de atalhos.
pub fn ler<F: Read + Seek>(arquivo: F) -> Option<Vec<Entrada>> {
    let mut cfb = cfb::CompoundFile::open(arquivo).ok()?;
    let lista = fluxo(&mut cfb, "DestList")?;
    // Windows 7 e 8 usam entradas menores que as do 10 em diante.
    let (fixo, sobra) = match u32_em(&lista, 0)? {
        1 => (114, 0),
        _ => (130, 4),
    };
    let mut entradas = Vec::new();
    let mut em = 32;
    while entradas.len() < MAX_ENTRADAS && em + fixo <= lista.len() {
        let numero = u32_em(&lista, em + 88)?;
        let usado = u64_em(&lista, em + 100)?;
        let letras = usize::from(u16_em(&lista, em + fixo - 2)?);
        let fim = em + fixo + letras * 2;
        let caminho = utf16(lista.get(em + fixo..fim)?);
        let atalho = fluxo(&mut cfb, &format!("{numero:x}")).and_then(|b| atalho::ler(&b)).unwrap_or_default();
        entradas.push(Entrada { caminho, usado, atalho });
        em = fim + sobra;
    }
    Some(entradas)
}
