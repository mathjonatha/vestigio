//! JPEG, PNG e TIFF, com os metadados gravados pelo próprio ExifTool.

use std::path::Path;
use std::process::Command;

use nucleo::{Certeza, analisar};

use crate::comum::{criar, exiftool, falhas, laudo_de, metadados, valores};

fn gravar(programa: &Path, arquivo: &Path, etiquetas: &[&str]) {
    let resposta = Command::new(programa)
        .args(["-config", "", "-charset", "filename=utf8", "-overwrite_original"])
        .args(etiquetas)
        .arg(arquivo)
        .output()
        .unwrap();
    assert!(resposta.status.success(), "{}", String::from_utf8_lossy(&resposta.stderr));
}

/// JPEG cinza de um pixel.
pub fn jpeg() -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8, 0xFF, 0xDB, 0x00, 0x43, 0x00];
    b.extend([1; 64]);
    b.extend([0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x00, 0x01, 0x00, 0x01, 0x01, 0x01, 0x11, 0x00]);
    for classe in [0x00, 0x10] {
        b.extend([0xFF, 0xC4, 0x00, 0x14, classe, 0x01]);
        b.extend([0; 15]);
        b.push(0);
    }
    b.extend([0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x3F, 0x00, 0x3F, 0xFF, 0xD9]);
    b
}

fn crc32(dados: &[u8]) -> u32 {
    !dados.iter().fold(!0u32, |crc, &byte| (0..8).fold(crc ^ u32::from(byte), |c, _| (c >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(c & 1))))
}

/// PNG cinza de 1×1.
pub fn png() -> Vec<u8> {
    let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
    // O IDAT é um zlib sem compressão com os bytes [filtro, pixel].
    let idat: &[u8] = &[0x78, 0x01, 0x01, 0x02, 0x00, 0xFD, 0xFF, 0x00, 0x00, 0x00, 0x02, 0x00, 0x01];
    for (tipo, dados) in [(b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0][..]), (b"IDAT", idat), (b"IEND", &[])] {
        b.extend((dados.len() as u32).to_be_bytes());
        let inicio = b.len();
        b.extend(tipo);
        b.extend(dados);
        b.extend(crc32(&b[inicio..]).to_be_bytes());
    }
    b
}

/// TIFF cinza de 1×1.
fn tiff() -> Vec<u8> {
    const ENTRADAS: u16 = 8;
    let dados_em = 8 + 2 + u32::from(ENTRADAS) * 12 + 4;
    let mut b = b"II*\0\x08\0\0\0".to_vec();
    b.extend(ENTRADAS.to_le_bytes());
    // Largura, altura, bits, compressão, cor, início, linhas e bytes da faixa.
    for (etiqueta, valor) in [(256u16, 1u32), (257, 1), (258, 8), (259, 1), (262, 1), (273, dados_em), (278, 1), (279, 1)] {
        b.extend(etiqueta.to_le_bytes());
        b.extend(4u16.to_le_bytes()); // LONG
        b.extend(1u32.to_le_bytes());
        b.extend(valor.to_le_bytes());
    }
    b.extend([0; 4]);
    b.push(0);
    b
}

#[test]
fn metadados_de_jpeg_png_e_tiff() {
    let Some(programa) = exiftool() else { return };
    for (nome, conteudo) in [("foto ação.jpg", jpeg()), ("-figura.png", png()), ("digitalização.tif", tiff())] {
        let (_pasta, caminho) = criar(nome, &conteudo);
        gravar(
            &programa,
            &caminho,
            &[
                "-EXIF:Artist=Maria Souza",
                "-EXIF:Make=Fabrica",
                "-EXIF:Model=Modelo 1",
                "-EXIF:Software=Editor 2.0",
                "-EXIF:DateTimeOriginal=2024:03:05 14:07:09",
                "-EXIF:OffsetTimeOriginal=-03:00",
                "-EXIF:ModifyDate=2024:03:06 08:00:00",
                "-EXIF:GPSLatitude=23.5505",
                "-EXIF:GPSLatitudeRef=S",
                "-EXIF:GPSLongitude=46.6333",
                "-EXIF:GPSLongitudeRef=W",
                "-EXIF:GPSImgDirection=245.3",
                "-EXIF:FNumber=1.8",
                "-EXIF:ExposureTime=1/120",
                "-EXIF:ISO=100",
                "-EXIF:FocalLength=4.2",
                "-EXIF:Flash#=24",
                "-EXIF:WhiteBalance#=0",
            ],
        );
        let gravado = std::fs::read(&caminho).unwrap();
        let laudo = analisar(&caminho).unwrap();

        assert_eq!(std::fs::read(&caminho).unwrap(), gravado, "{nome}: o arquivo mudou");
        assert!(laudo.falhas.is_empty(), "{nome}: {:?}", laudo.falhas);
        let valor = |campo| valores(&laudo, "ExifTool", campo);
        assert_eq!(valor("Autor"), ["Maria Souza"], "{nome}");
        assert_eq!(valor("Fabricante da câmera"), ["Fabrica"], "{nome}");
        assert_eq!(valor("Câmera"), ["Modelo 1"], "{nome}");
        assert_eq!(valor("Programa"), ["Editor 2.0"], "{nome}");
        assert_eq!(valor("Capturado em"), ["05/03/2024 14:07:09 (UTC-03:00)"], "{nome}");
        assert_eq!(valor("Data de modificação"), ["06/03/2024 08:00:00 (fuso não informado)"], "{nome}");
        assert_eq!(valor("Localização (GPS)"), ["-23.550500, -46.633300"], "{nome}");
        assert_eq!(valor("Cidade de referência"), ["São Paulo, São Paulo, Brasil (a menos de 1 km do centro)"], "{nome}");
        assert_eq!(valor("Direção da câmera"), ["245° (sudoeste)"], "{nome}");
        assert_eq!(valor("Abertura"), ["f/1.8"], "{nome}");
        assert_eq!(valor("Tempo de exposição"), ["1/120 s"], "{nome}");
        assert_eq!(valor("ISO"), ["100"], "{nome}");
        assert_eq!(valor("Distância focal"), ["4,2 mm"], "{nome}");
        assert_eq!(valor("Flash"), ["não disparou, no automático"], "{nome}");
        assert_eq!(valor("Balanço de branco"), ["automático"], "{nome}");
        // Os ajustes podem ir para a IA; o lugar da foto, não.
        let fora = laudo.para_fora();
        let sai = |campo| metadados(&fora, "ExifTool").iter().find(|d| &*d.campo == campo).unwrap().valor.to_string();
        assert_eq!(sai("Abertura"), "f/1.8", "{nome}");
        for campo in ["Localização (GPS)", "Cidade de referência", "Direção da câmera"] {
            assert!(sai(campo).starts_with("omitido"), "{nome}: {campo}");
        }
        assert_eq!(valor("Dimensões"), ["1x1"], "{nome}");
        assert!(metadados(&laudo, "ExifTool").iter().all(|d| d.certeza == Certeza::Indicio));
    }
}

#[test]
fn imagem_corrompida_nao_derruba_o_laudo() {
    if exiftool().is_none() {
        return;
    }
    let mut cortado = jpeg();
    cortado.truncate(12);
    let laudo = laudo_de("cortado.jpg", &cortado);
    assert_eq!(falhas(&laudo, "ExifTool"), ["o ExifTool não leu o arquivo inteiro: a estrutura JPEG está quebrada"]);
    assert!(laudo.secoes.len() >= 3);
}
