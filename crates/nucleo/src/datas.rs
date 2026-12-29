//! Datas como os formatos as escrevem. O fuso só existe quando o texto o diz, e data
//! incompleta ou impossível não vira data: o chamador guarda o texto.

use jiff::civil::DateTime;
use jiff::fmt::temporal::Pieces;
use jiff::tz::Offset;

use crate::{Data, Valor};

/// ISO 8601 (XMP, Office).
pub(crate) fn iso8601(texto: &str) -> Option<Data> {
    let partes = Pieces::parse(texto.trim()).ok()?;
    Some(Data { local: partes.date().to_datetime(partes.time()?), fuso: partes.to_numeric_offset() })
}

/// PDF: `D:AAAAMMDDHHmmSS` seguido de `Z` ou `±HH'mm'`.
pub(crate) fn pdf(texto: &str) -> Option<Data> {
    let texto = texto.trim();
    let texto = texto.strip_prefix("D:").unwrap_or(texto);
    let fim = texto.find(|c: char| !c.is_ascii_digit()).unwrap_or(texto.len());
    let (digitos, resto) = texto.split_at(fim);
    if !matches!(digitos.len(), 12 | 14) {
        return None;
    }
    let parte = |de: usize, ate: usize| digitos.get(de..ate).map_or(Some(0), |p| p.parse::<i16>().ok());
    let curta = |de| i8::try_from(parte(de, de + 2)?).ok();
    let local = DateTime::new(parte(0, 4)?, curta(4)?, curta(6)?, curta(8)?, curta(10)?, curta(12)?, 0).ok()?;
    let fuso = match resto {
        "" => None,
        _ => Some(fuso(&resto.replace('\'', ":"))?),
    };
    Some(Data { local, fuso })
}

/// ExifTool: `AAAA:MM:DD HH:MM[:SS[.fração]][fuso]`.
pub(crate) fn exif(texto: &str) -> Option<Data> {
    let (dia, resto) = texto.trim().split_once(' ')?;
    let (hora, fuso_lido) = match resto.find(['+', '-', 'Z']) {
        Some(i) => (&resto[..i], Some(fuso(&resto[i..])?)),
        None => (resto, None),
    };
    let mut dia = dia.split(':');
    let mut hora = hora.split(':');
    let local = DateTime::new(
        dia.next()?.parse().ok()?,
        dia.next()?.parse().ok()?,
        dia.next()?.parse().ok()?,
        hora.next()?.parse().ok()?,
        hora.next()?.parse().ok()?,
        hora.next().map_or(Some(0), |s| s.split('.').next()?.parse().ok())?,
        0,
    )
    .ok()?;
    Some(Data { local, fuso: fuso_lido })
}

/// `Z`, `±HH`, `±HH:MM` ou `±HH:MM:`.
pub(crate) fn fuso(texto: &str) -> Option<Offset> {
    let texto = texto.trim().trim_end_matches(':');
    if texto.starts_with('Z') {
        return Some(Offset::UTC);
    }
    let sinal = match texto.get(..1)? {
        "+" => 1,
        "-" => -1,
        _ => return None,
    };
    let (horas, minutos) = texto[1..].split_once(':').unwrap_or((&texto[1..], "0"));
    let segundos = horas.parse::<i32>().ok()?.checked_mul(3600)?.checked_add(minutos.parse::<i32>().ok()?.checked_mul(60)?)?;
    Offset::from_seconds(sinal * segundos).ok()
}

/// A data, ou o texto como está quando não dá para entendê-lo.
pub(crate) fn ou_texto(texto: &str, ler: fn(&str) -> Option<Data>) -> Valor {
    ler(texto).map_or_else(|| texto.into(), Valor::from)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_tem_fuso_quando_o_texto_diz() {
        for (ler, texto, esperado) in [
            (pdf as fn(&str) -> Option<Data>, "D:20240305140709-03'00'", "05/03/2024 14:07:09 (UTC-03:00)"),
            (pdf, "D:20240305140709Z", "05/03/2024 14:07:09 (UTC+00:00)"),
            (pdf, "D:202403051407", "05/03/2024 14:07:00 (fuso não informado)"),
            (pdf, "D:2024", "D:2024"),
            (iso8601, "2024-03-05T14:07:09+05:30", "05/03/2024 14:07:09 (UTC+05:30)"),
            (iso8601, "2024-03-05T14:07:09", "05/03/2024 14:07:09 (fuso não informado)"),
            (iso8601, "2024-03-05", "2024-03-05"),
            (exif, "2024:13:05 14:07:09", "2024:13:05 14:07:09"),
        ] {
            assert_eq!(ou_texto(texto, ler).to_string(), esperado, "{texto}");
        }
    }
}
