//! As figuras saem do processo isolado, o executável de verdade.

use std::io::Cursor;
use std::process::Command;

use exif::experimental::Writer;
use exif::{Field, In, Tag, Value};

/// JPEG cinza de um ponto.
fn jpeg() -> Vec<u8> {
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

/// O JPEG com um EXIF que guarda ele mesmo como miniatura.
fn com_miniatura() -> Vec<u8> {
    let imagem = jpeg();
    let marca = Field { tag: Tag::Model, ifd_num: In::PRIMARY, value: Value::Ascii(vec![b"T".to_vec()]) };
    let mut escritor = Writer::new();
    escritor.push_field(&marca);
    escritor.set_jpeg(&imagem, In::THUMBNAIL);
    let mut tiff = Cursor::new(Vec::new());
    escritor.write(&mut tiff, false).unwrap();
    let corpo = [b"Exif\0\0".as_slice(), tiff.get_ref()].concat();
    let tamanho = u16::try_from(corpo.len() + 2).unwrap().to_be_bytes();
    [&imagem[..2], &[0xFF, 0xE1], &tamanho, &corpo, &imagem[2..]].concat()
}

#[test]
fn o_filho_entrega_os_pontos_da_foto_e_da_miniatura() {
    let pasta = tempfile::tempdir().unwrap();
    let foto = pasta.path().join("foto.jpg");
    std::fs::write(&foto, com_miniatura()).unwrap();
    let rodar =
        |arquivo: &std::path::Path| Command::new(env!("CARGO_BIN_EXE_vestigio")).arg("--figuras-isoladas").arg(arquivo).output().unwrap();
    let saida = rodar(&foto);
    assert!(saida.status.success(), "{}", String::from_utf8_lossy(&saida.stderr));
    let linhas: Vec<String> = String::from_utf8(saida.stdout).unwrap().lines().map(str::to_owned).collect();
    assert_eq!(linhas.len(), 2);
    assert!(linhas.iter().all(|l| l.starts_with("1 1 ") && l.len() == 4 + 8), "{linhas:?}");

    // Sem miniatura ou com lixo, o filho sai com erro e uma mensagem.
    std::fs::write(&foto, jpeg()).unwrap();
    let saida = rodar(&foto);
    assert!(!saida.status.success() && !saida.stderr.is_empty());
}
