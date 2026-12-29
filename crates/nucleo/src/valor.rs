use std::fmt;

use jiff::civil::DateTime;
use jiff::fmt::temporal::Pieces;
use jiff::tz::Offset;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// O valor de um dado. No JSON, texto é uma string simples (como na versão 1 do laudo);
/// os outros tipos vêm com o nome do tipo, por exemplo `{"bytes": 1234}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Valor {
    Texto(String),
    Numero { numero: i64 },
    Bytes { bytes: u64 },
    Data { data: Data },
}

/// A data como o arquivo a registra. Muitos metadados (EXIF, ZIP) não dizem o fuso,
/// e ele nunca é presumido.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Data {
    pub local: DateTime,
    pub fuso: Option<Offset>,
}

impl From<String> for Valor {
    fn from(texto: String) -> Self {
        Self::Texto(texto)
    }
}

impl From<&str> for Valor {
    fn from(texto: &str) -> Self {
        Self::Texto(texto.to_owned())
    }
}

impl From<&String> for Valor {
    fn from(texto: &String) -> Self {
        Self::Texto(texto.clone())
    }
}

impl From<Data> for Valor {
    fn from(data: Data) -> Self {
        Self::Data { data }
    }
}

impl Valor {
    /// O mesmo valor para quem lê: frações de segundo não contam.
    pub(crate) fn equivale(&self, outro: &Self) -> bool {
        let sem_fracao = |d: &Data| (d.local.date(), d.local.hour(), d.local.minute(), d.local.second(), d.fuso);
        match (self, outro) {
            (Self::Data { data: a }, Self::Data { data: b }) => sem_fracao(a) == sem_fracao(b),
            _ => self == outro,
        }
    }
}

/// A forma em português do Brasil, usada nas telas.
impl fmt::Display for Valor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Texto(texto) => f.write_str(texto),
            Self::Numero { numero } => {
                let sinal = if *numero < 0 { "-" } else { "" };
                write!(f, "{sinal}{}", com_milhares(numero.unsigned_abs()))
            }
            Self::Bytes { bytes: 1 } => f.write_str("1 byte"),
            Self::Bytes { bytes } => write!(f, "{} bytes", com_milhares(*bytes)),
            Self::Data { data } => data.fmt(f),
        }
    }
}

impl fmt::Display for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.local.strftime("%d/%m/%Y %H:%M:%S"))?;
        match self.fuso {
            Some(fuso) => write!(f, " (UTC{})", deslocamento(fuso)),
            None => f.write_str(" (fuso não informado)"),
        }
    }
}

/// `-03:00`. Os segundos só existem em fusos anteriores à padronização.
fn deslocamento(fuso: Offset) -> String {
    let segundos = fuso.seconds();
    let sinal = if segundos < 0 { '-' } else { '+' };
    let s = segundos.unsigned_abs();
    match s % 60 {
        0 => format!("{sinal}{:02}:{:02}", s / 3600, s / 60 % 60),
        resto => format!("{sinal}{:02}:{:02}:{resto:02}", s / 3600, s / 60 % 60),
    }
}

pub(crate) fn com_milhares(numero: u64) -> String {
    let digitos = numero.to_string();
    let mut saida = String::with_capacity(digitos.len() + digitos.len() / 3);
    for (i, digito) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
            saida.push('.');
        }
        saida.push(digito);
    }
    saida
}

/// No JSON: ISO 8601, com o fuso só quando ele é conhecido.
impl Serialize for Data {
    fn serialize<S: Serializer>(&self, serializador: S) -> Result<S::Ok, S::Error> {
        match self.fuso {
            Some(fuso) => serializador.collect_str(&format_args!("{}{}", self.local, deslocamento(fuso))),
            None => serializador.collect_str(&self.local),
        }
    }
}

impl<'de> Deserialize<'de> for Data {
    fn deserialize<D: Deserializer<'de>>(leitor: D) -> Result<Self, D::Error> {
        let texto = String::deserialize(leitor)?;
        let partes = Pieces::parse(&texto).map_err(de::Error::custom)?;
        let hora = partes.time().ok_or_else(|| de::Error::custom("data sem hora"))?;
        Ok(Self { local: partes.date().to_datetime(hora), fuso: partes.to_numeric_offset() })
    }
}

#[cfg(test)]
mod testes {
    use jiff::civil::date;
    use jiff::tz::offset;

    use super::*;

    #[test]
    fn mostra_em_portugues() {
        let local = date(2026, 12, 28).at(22, 39, 0, 0);
        for (valor, esperado) in [
            (Valor::Bytes { bytes: 1 }, "1 byte"),
            (Valor::Bytes { bytes: 1234 }, "1.234 bytes"),
            (Valor::Numero { numero: -1_234_567 }, "-1.234.567"),
            (Data { local, fuso: Some(offset(-3)) }.into(), "28/12/2026 22:39:00 (UTC-03:00)"),
            (Data { local, fuso: None }.into(), "28/12/2026 22:39:00 (fuso não informado)"),
        ] {
            assert_eq!(valor.to_string(), esperado);
        }
    }

    #[test]
    fn json_guarda_o_que_se_sabe_da_data() {
        let local = date(2026, 12, 28).at(22, 39, 5, 0);
        for (fuso, esperado) in [
            (Some(offset(-3)), r#"{"data":"2026-12-28T22:39:05-03:00"}"#),
            (Some(offset(0)), r#"{"data":"2026-12-28T22:39:05+00:00"}"#),
            (None, r#"{"data":"2026-12-28T22:39:05"}"#),
        ] {
            let valor = Valor::from(Data { local, fuso });
            let json = serde_json::to_string(&valor).unwrap();
            assert_eq!(json, esperado);
            assert_eq!(serde_json::from_str::<Valor>(&json).unwrap(), valor);
        }
    }
}
