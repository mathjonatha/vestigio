//! QR e códigos de barras gerados pelo próprio teste.

use lopdf::content::{Content, Operation};
use lopdf::{Object, Stream, dictionary};
use nucleo::Laudo;
use rxing::{BarcodeFormat, Writer};

use crate::comum::{alertas, falhas, laudo_de, valores};
use crate::office::zip;
use crate::pdf::{bytes, documento};

/// Os módulos do código: largura, altura e quais são escuros.
fn modulos(texto: &str, formato: BarcodeFormat) -> (u32, u32, Vec<bool>) {
    let matriz = rxing::MultiFormatWriter.encode(texto, &formato, 1, 1).unwrap();
    let (l, a) = (matriz.width(), matriz.height());
    let escuros = (0..a).flat_map(|y| (0..l).map(move |x| (x, y))).map(|(x, y)| matriz.get(x, y)).collect();
    (l, a, escuros)
}

/// PNG em cinza com o código ampliado e a margem branca.
pub fn png_com_codigo(texto: &str, formato: BarcodeFormat) -> Vec<u8> {
    let (l, a, escuros) = modulos(texto, formato);
    let (escala, margem) = (4u32, 24u32);
    // Código de uma linha só ganha altura.
    let alto = if a < 8 { 80 } else { a * escala };
    let (largura, altura) = (l * escala + 2 * margem, alto + 2 * margem);
    let mut pontos = vec![255u8; (largura * altura) as usize];
    for y in 0..alto {
        for x in 0..l * escala {
            let linha = if a < 8 { 0 } else { y / escala };
            if escuros[(linha * l + x / escala) as usize] {
                pontos[((y + margem) * largura + x + margem) as usize] = 0;
            }
        }
    }
    let mut saida = Vec::new();
    let mut codificador = png::Encoder::new(&mut saida, largura, altura);
    codificador.set_color(png::ColorType::Grayscale);
    codificador.write_header().unwrap().write_image_data(&pontos).unwrap();
    saida
}

fn lidos(laudo: &Laudo) -> Vec<String> {
    valores(laudo, "Códigos", "Código lido")
}

const TEXTO: &str = "candidato 000123 – sala 4 https://exemplo.invalid/x";

#[test]
fn qr_e_code128_em_imagem_sem_abrir_nem_vazar() {
    let laudo = laudo_de("q.png", &png_com_codigo(TEXTO, BarcodeFormat::QR_CODE));
    assert!(falhas(&laudo, "códigos").is_empty(), "{:?}", laudo.falhas);
    assert_eq!(lidos(&laudo), [format!("QR: {TEXTO}")]);
    assert_eq!(valores(&laudo, "Códigos", "Códigos encontrados"), ["1"]);
    assert!(alertas(&laudo).is_empty());
    let fora = laudo.para_fora().para_json().unwrap();
    assert!(!fora.contains("candidato") && !fora.contains("exemplo.invalid"), "{fora}");

    let laudo = laudo_de("b.png", &png_com_codigo("LOTE-00042", BarcodeFormat::CODE_128));
    assert_eq!(lidos(&laudo), ["Code 128: LOTE-00042"]);
}

#[test]
fn codigo_em_figura_de_dentro_e_imagem_sem_codigo() {
    let figura = png_com_codigo("sala 12", BarcodeFormat::QR_CODE);
    let laudo = laudo_de("d.zip", &zip(&[("cartao.png", &figura)]));
    let filho = laudo.filhos.iter().find(|f| f.nome.as_deref() == Some("cartao.png")).unwrap_or_else(|| panic!("{:?}", laudo.filhos));
    assert!(filho.dados.iter().any(|d| d.valor.to_string() == "QR: sala 12" && !d.liberado), "{:?}", filho.dados);
    assert!(!laudo.para_fora().para_json().unwrap().contains("sala 12"));

    assert!(lidos(&laudo_de("v.png", &crate::imagens::png())).is_empty());
}

/// Um QR desenhado em quadrados, como muitos geradores de prova fazem, e outro guardado
/// como pontos soltos de um bit.
#[test]
fn qr_desenhado_e_qr_em_pontos_dentro_de_um_pdf() {
    let (l, a, escuros) = modulos("desenhado 77", BarcodeFormat::QR_CODE);
    let (mut doc, _) = documento(1);
    let mut operacoes = vec![Operation::new("g", vec![0.into()])];
    for (i, _) in escuros.iter().enumerate().filter(|(_, e)| **e) {
        let (x, y) = (i as u32 % l, i as u32 / l);
        let canto = [100 + 3 * x, 700 - 3 * y].map(|v| Object::Integer(v.into()));
        operacoes.push(Operation::new("re", vec![canto[0].clone(), canto[1].clone(), 3.into(), 3.into()]));
    }
    operacoes.push(Operation::new("f", vec![]));
    let fluxo = doc.add_object(Stream::new(dictionary! {}, Content { operations: operacoes }.encode().unwrap()));
    let pagina = doc.page_iter().next().unwrap();
    doc.get_object_mut(pagina).unwrap().as_dict_mut().unwrap().set("Contents", fluxo);

    // O outro, com 1 ponto = 1 bit, linha a linha.
    let (pl, pa, pontos) = modulos("pontos 88", BarcodeFormat::QR_CODE);
    let (escala, lado) = (4u32, pl.max(pa) * 4 + 32);
    let mut bits = vec![0xFFu8; (lado.div_ceil(8) * lado) as usize];
    for y in 0..pa * escala {
        for x in 0..pl * escala {
            if pontos[(y / escala * pl + x / escala) as usize] {
                let (x, y) = (x + 16, y + 16);
                bits[(y * lado.div_ceil(8) + x / 8) as usize] &= !(0x80 >> (x % 8));
            }
        }
    }
    let figura = dictionary! { "Type" => "XObject", "Subtype" => "Image", "Width" => i64::from(lado), "Height" => i64::from(lado),
    "BitsPerComponent" => 1, "ColorSpace" => "DeviceGray" };
    doc.add_object(Stream::new(figura, bits));
    let _ = a;
    let laudo = laudo_de("c.pdf", &bytes(doc));

    assert!(falhas(&laudo, "códigos").is_empty(), "{:?}", laudo.falhas);
    assert_eq!(lidos(&laudo), ["QR: desenhado 77"]);
    let de_dentro: Vec<String> = laudo.filhos.iter().flat_map(|f| &f.dados).map(|d| d.valor.to_string()).collect();
    assert_eq!(de_dentro, ["QR: pontos 88"], "{:?}", laudo.filhos);
}
