//! Leitura de XML pequeno (XMP, propriedades do Office) como uma lista de elementos.
//! Não há DTD nem entidades próprias: nada se expande além do que está escrito.

use std::borrow::Cow;

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::{Erro, Fixo};

const MAX_ELEMENTOS: usize = 50_000;
const MAX_PROFUNDIDADE: usize = 64;
/// Tabelas e caixas de texto aninhadas passam de [`MAX_PROFUNDIDADE`] num documento comum.
const MAX_PROFUNDIDADE_DE_CORPO: usize = 256;

pub(crate) struct Elemento {
    /// Nomes sem prefixo, da raiz até este elemento.
    pub caminho: Vec<String>,
    pub atributos: Vec<(String, String)>,
    pub texto: String,
}

impl Elemento {
    pub fn atributo(&self, nome: &str) -> Option<&str> {
        self.atributos.iter().find(|(n, _)| n == nome).map(|(_, v)| v.as_str())
    }
}

/// Elementos na ordem em que abrem.
pub(crate) fn ler(bytes: &[u8]) -> Result<Vec<Elemento>, Erro> {
    let erro = |motivo: &'static str| Erro::analise(Fixo::compor(&[&"XML inválido: ", &motivo]));
    let texto = decodificar(bytes);
    let mut leitor = Reader::from_str(&texto);
    let mut elementos: Vec<Elemento> = Vec::new();
    // Índices dos elementos abertos.
    let mut abertos: Vec<usize> = Vec::new();
    loop {
        let evento = leitor.read_event().map_err(|_| erro("o documento está mal formado"))?;
        let pedaco = match evento {
            Event::Start(ref inicio) | Event::Empty(ref inicio) => {
                if elementos.len() >= MAX_ELEMENTOS || abertos.len() >= MAX_PROFUNDIDADE {
                    return Err(erro("passa do limite de elementos ou de profundidade"));
                }
                let pai = abertos.last().map_or_else(Vec::new, |&i| elementos[i].caminho.clone());
                if matches!(evento, Event::Start(_)) {
                    abertos.push(elementos.len());
                }
                elementos.push(novo(pai, inicio));
                continue;
            }
            Event::End(_) => {
                abertos.pop();
                continue;
            }
            Event::Text(t) => Cow::Owned(t.to_string()),
            Event::CData(t) => Cow::Owned(t.to_string()),
            Event::GeneralRef(r) => match r.resolve_char_ref() {
                Ok(Some(c)) => Cow::Owned(c.to_string()),
                _ => match &*r {
                    "amp" => Cow::Borrowed("&"),
                    "lt" => Cow::Borrowed("<"),
                    "gt" => Cow::Borrowed(">"),
                    "quot" => Cow::Borrowed("\""),
                    "apos" => Cow::Borrowed("'"),
                    outra => Cow::Owned(format!("&{outra};")),
                },
            },
            Event::Eof => break,
            _ => continue,
        };
        if let Some(&i) = abertos.last() {
            elementos[i].texto.push_str(&pedaco);
        }
    }
    if !abertos.is_empty() || elementos.is_empty() {
        return Err(erro("o documento está incompleto"));
    }
    for elemento in &mut elementos {
        elemento.texto = elemento.texto.trim().to_owned();
    }
    Ok(elementos)
}

/// Só o texto, um item por parágrafo (`<p>`) ou célula (`<si>`), até `max` letras. Serve
/// para o corpo dos documentos, que passa do limite de elementos de [`ler`].
pub(crate) fn paragrafos(bytes: &[u8], max: usize) -> Result<Vec<String>, Erro> {
    let texto = decodificar(bytes);
    let mut leitor = Reader::from_str(&texto);
    let (mut prontos, mut atual, mut letras) = (Vec::new(), String::new(), 0);
    loop {
        let evento = leitor.read_event().map_err(|_| Erro::analise("XML inválido: o documento está mal formado"))?;
        match evento {
            Event::Text(t) => atual.push_str(&t),
            Event::CData(t) => atual.push_str(&t),
            Event::GeneralRef(r) => {
                // O que interessa aqui são os caracteres escritos por número.
                if let Ok(Some(c)) = r.resolve_char_ref() {
                    atual.push(c);
                }
            }
            Event::End(e) if matches!(e.local_name().as_ref(), "p" | "si") => {
                letras += atual.len();
                prontos.push(std::mem::take(&mut atual));
            }
            Event::Eof => break,
            _ => {}
        }
        if letras + atual.len() > max {
            break;
        }
    }
    prontos.push(atual);
    Ok(prontos)
}

pub(crate) enum Passo<'a> {
    /// Nome sem prefixo e atributos com o nome inteiro. Um elemento vazio abre e fecha.
    Abre(&'a str, Vec<(String, String)>),
    Texto(&'a str),
    Fecha,
}

/// Percorre o XML sem guardar os elementos: para o corpo dos documentos, que passa do
/// limite de [`ler`].
pub(crate) fn percorrer(bytes: &[u8], mut visitar: impl FnMut(Passo<'_>)) -> Result<(), Erro> {
    let erro = || Erro::analise("XML inválido: o documento está mal formado");
    let texto = decodificar(bytes);
    let mut leitor = Reader::from_str(&texto);
    let mut profundidade = 0usize;
    loop {
        match leitor.read_event().map_err(|_| erro())? {
            Event::Start(inicio) => {
                profundidade += 1;
                if profundidade > MAX_PROFUNDIDADE_DE_CORPO {
                    return Err(Erro::analise("XML inválido: passa do limite de profundidade"));
                }
                visitar(Passo::Abre(inicio.local_name().as_ref(), atributos(&inicio)));
            }
            Event::Empty(inicio) => {
                visitar(Passo::Abre(inicio.local_name().as_ref(), atributos(&inicio)));
                visitar(Passo::Fecha);
            }
            Event::End(_) => {
                profundidade = profundidade.saturating_sub(1);
                visitar(Passo::Fecha);
            }
            Event::Text(t) => visitar(Passo::Texto(&t)),
            Event::CData(t) => visitar(Passo::Texto(&t)),
            Event::GeneralRef(r) => {
                let c = r.resolve_char_ref().ok().flatten().or(match &*r {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => None,
                });
                if let Some(c) = c {
                    visitar(Passo::Texto(c.encode_utf8(&mut [0; 4])));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if profundidade > 0 { Err(erro()) } else { Ok(()) }
}

fn atributos(inicio: &BytesStart) -> Vec<(String, String)> {
    inicio
        .attributes()
        .filter_map(Result::ok)
        .map(|a| {
            let valor = a.normalized_value(XmlVersion::Implicit1_0).map_or_else(|_| a.value.to_string(), Cow::into_owned);
            (a.key.as_ref().to_owned(), valor)
        })
        .collect()
}

fn novo(mut caminho: Vec<String>, inicio: &BytesStart) -> Elemento {
    caminho.push(inicio.local_name().as_ref().to_owned());
    let atributos = inicio
        .attributes()
        .filter_map(Result::ok)
        .map(|a| {
            let valor = a.normalized_value(XmlVersion::Implicit1_0).map_or_else(|_| a.value.to_string(), Cow::into_owned);
            (a.key.local_name().as_ref().to_owned(), valor)
        })
        .collect();
    Elemento { caminho, atributos, texto: String::new() }
}

/// UTF-8 ou UTF-16 com marca de ordem.
pub(crate) fn decodificar(bytes: &[u8]) -> Cow<'_, str> {
    let utf16 = |resto: &[u8], converter: fn([u8; 2]) -> u16| {
        let unidades = resto.as_chunks::<2>().0.iter().map(|p| converter(*p));
        Cow::Owned(char::decode_utf16(unidades).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect())
    };
    match bytes {
        [0xFF, 0xFE, resto @ ..] => utf16(resto, u16::from_le_bytes),
        [0xFE, 0xFF, resto @ ..] => utf16(resto, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, resto @ ..] => String::from_utf8_lossy(resto),
        _ => String::from_utf8_lossy(bytes),
    }
}

#[cfg(test)]
mod testes {
    use super::ler;

    #[test]
    fn le_texto_atributos_e_referencias() {
        let e = ler(br#"<?xml version="1.0"?><a:r x:n="1 &amp; 2"><b>Jo&#227;o &lt;j&gt;</b><c/></a:r>"#).unwrap();
        assert_eq!(e.len(), 3);
        assert_eq!(e[0].atributo("n"), Some("1 & 2"));
        assert_eq!((e[1].caminho.join("/"), e[1].texto.as_str()), ("r/b".to_owned(), "João <j>"));
        assert_eq!(e[2].caminho, ["r", "c"]);
    }

    #[test]
    fn recusa_xml_incompleto_ou_profundo_demais() {
        assert!(ler(b"<a><b>").is_err());
        assert!(ler(b"nada").is_err());
        assert!(ler("<a>".repeat(100).as_bytes()).is_err());
    }
}
