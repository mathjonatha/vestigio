//! Os metadados de uma figura que está dentro de outro arquivo, lidos sem programa
//! externo: EXIF e o essencial do XMP.

use std::io::Cursor;

use exif::{Exif, In, Tag, Value};

use super::exiftool::{LOCALIZACAO, cidade_de};
use crate::{Dado, Data, Valor, datas, xml};

const EXIF: &str = "EXIF da figura";
const XMP: &str = "XMP da figura";
const MAX_XMP: usize = 256 * 1024;

fn texto(exif: &Exif, tag: Tag) -> Option<String> {
    let Value::Ascii(partes) = &exif.get_field(tag, In::PRIMARY)?.value else { return None };
    let texto = String::from_utf8_lossy(partes.first()?).trim_matches(['\0', ' ']).to_owned();
    (!texto.is_empty()).then_some(texto)
}

fn data(exif: &Exif, tag: Tag, fuso: Tag) -> Option<Data> {
    let mut data = datas::exif(&texto(exif, tag)?)?;
    data.fuso = texto(exif, fuso).and_then(|f| datas::fuso(&f));
    Some(data)
}

/// Graus, minutos e segundos viram graus decimais.
fn graus(exif: &Exif, valor: Tag, referencia: Tag, negativo: &str) -> Option<f64> {
    let Value::Rational(partes) = &exif.get_field(valor, In::PRIMARY)?.value else { return None };
    let [g, m, s] = partes.get(..3)?.try_into().ok()?;
    let [g, m, s]: [exif::Rational; 3] = [g, m, s];
    let total = g.to_f64() + m.to_f64() / 60.0 + s.to_f64() / 3600.0;
    let sinal = if texto(exif, referencia)? == negativo { -1.0 } else { 1.0 };
    (total.is_finite() && total <= 180.0).then_some(sinal * total)
}

pub(super) fn ler(bytes: &[u8]) -> Vec<Dado> {
    let mut dados = Vec::new();
    if let Ok(exif) = exif::Reader::new().read_from_container(&mut Cursor::new(bytes)) {
        do_exif(&exif, &mut dados);
    }
    do_xmp(bytes, &mut dados);
    dados
}

fn do_exif(exif: &Exif, dados: &mut Vec<Dado>) {
    let textos = [
        ("Fabricante da câmera", Tag::Make, true),
        ("Câmera", Tag::Model, true),
        ("Lente", Tag::LensModel, true),
        ("Programa", Tag::Software, true),
        ("Autor", Tag::Artist, false),
        ("Direitos autorais", Tag::Copyright, false),
        ("Descrição", Tag::ImageDescription, false),
        ("Número de série", Tag::BodySerialNumber, false),
    ];
    for (campo, tag, declarado) in textos {
        if let Some(valor) = texto(exif, tag) {
            let dado = Dado::indicio(campo, valor, EXIF);
            dados.push(if declarado { dado.liberar() } else { dado });
        }
    }
    let datas =
        [("Capturada em", Tag::DateTimeOriginal, Tag::OffsetTimeOriginal), ("Data gravada na figura", Tag::DateTime, Tag::OffsetTime)];
    for (campo, tag, fuso) in datas {
        if let Some(data) = data(exif, tag, fuso) {
            dados.push(Dado::indicio(campo, Valor::Data { data }, EXIF));
        }
    }
    let latitude = graus(exif, Tag::GPSLatitude, Tag::GPSLatitudeRef, "S");
    let longitude = graus(exif, Tag::GPSLongitude, Tag::GPSLongitudeRef, "W");
    if let (Some(latitude), Some(longitude)) = (latitude, longitude) {
        let coordenada = format!("{latitude:.6}, {longitude:.6}");
        let cidade = cidade_de(&coordenada);
        dados.push(Dado::indicio(LOCALIZACAO, coordenada, EXIF));
        dados.extend(cidade);
    }
}

/// O pacote XMP é texto dentro do binário: acha-se pelas marcas dele.
fn do_xmp(bytes: &[u8], dados: &mut Vec<Dado>) {
    let posicao = |de: &[u8], marca: &[u8]| de.windows(marca.len()).position(|j| j == marca);
    let Some(inicio) = posicao(bytes, b"<x:xmpmeta") else { return };
    let resto = &bytes[inicio..bytes.len().min(inicio + MAX_XMP)];
    let Some(fim) = posicao(resto, b"</x:xmpmeta>") else { return };
    let Ok(elementos) = xml::ler(&resto[..fim + b"</x:xmpmeta>".len()]) else { return };
    for (nome, campo, declarado) in [("CreatorTool", "Programa de origem", true), ("creator", "Autor", false)] {
        let em_elementos = elementos.iter().filter(|e| !e.texto.is_empty() && e.caminho.iter().any(|p| p == nome));
        let valor = em_elementos.map(|e| e.texto.as_str()).chain(elementos.iter().filter_map(|e| e.atributo(nome))).next();
        if let Some(valor) = valor {
            let dado = Dado::indicio(campo, valor.to_owned(), XMP);
            dados.push(if declarado { dado.liberar() } else { dado });
        }
    }
}
