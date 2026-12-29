//! Leitura conferida de bytes hostis: fora do tamanho é `None`, nunca pânico.

pub(crate) fn u16_em(b: &[u8], em: usize) -> Option<u16> {
    b.get(em..em.checked_add(2)?)?.try_into().ok().map(u16::from_le_bytes)
}

pub(crate) fn u32_em(b: &[u8], em: usize) -> Option<u32> {
    b.get(em..em.checked_add(4)?)?.try_into().ok().map(u32::from_le_bytes)
}

pub(crate) fn u64_em(b: &[u8], em: usize) -> Option<u64> {
    b.get(em..em.checked_add(8)?)?.try_into().ok().map(u64::from_le_bytes)
}

/// Texto UTF-16 até o primeiro zero ou o fim.
pub(crate) fn utf16(b: &[u8]) -> String {
    let unidades = b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|&u| u != 0);
    String::from_utf16_lossy(&unidades.collect::<Vec<_>>())
}

/// Texto do código de página do Windows, até o primeiro zero. Os acentos do português
/// coincidem com o Latin-1.
pub(crate) fn ansi(b: &[u8]) -> String {
    b.iter().take_while(|&&c| c != 0).map(|&c| char::from(c)).collect()
}

/// Um FILETIME (centenas de nanossegundos desde 1601) no fuso deste computador.
pub(crate) fn data(filetime: u64) -> Option<nucleo::Data> {
    const ATE_1970: i64 = 11_644_473_600;
    let segundos = i64::try_from(filetime / 10_000_000).ok()?.checked_sub(ATE_1970)?;
    // Zero e datas antes de 1980 querem dizer "sem data".
    if segundos < 315_532_800 {
        return None;
    }
    data_de_instante(jiff::Timestamp::from_second(segundos).ok()?)
}

pub(crate) fn data_de_instante(instante: jiff::Timestamp) -> Option<nucleo::Data> {
    let aqui = instante.to_zoned(jiff::tz::TimeZone::system());
    Some(nucleo::Data { local: aqui.datetime(), fuso: Some(aqui.offset()) })
}
