//! Reconhecimento do formato real: contêineres OLE e assinaturas que o `infer` não cobre.

use nucleo::Laudo;

use crate::comum::{alertas, falhas, laudo_de};

fn tipo(laudo: &Laudo, campo: &str) -> Vec<String> {
    laudo.secoes.iter().flat_map(|s| &s.dados).filter(|d| d.campo == campo).map(|d| d.valor.to_string()).collect()
}

/// Contêiner OLE com um setor de tabela e um de diretório; `nomes` são filhos da raiz.
fn ole(nomes: &[&str], classe_da_raiz: [u8; 16]) -> Vec<u8> {
    let mut b = vec![0u8; 512 * 3];
    b[..8].copy_from_slice(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1");
    let escrever = |b: &mut Vec<u8>, em: usize, valor: u32| b[em..em + 4].copy_from_slice(&valor.to_le_bytes());
    b[0x1E] = 9;
    escrever(&mut b, 0x30, 1); // diretório no setor 1
    escrever(&mut b, 0x4C, 0); // tabela no setor 0
    for i in 0..128 {
        escrever(&mut b, 512 + i * 4, 0xFFFF_FFFF);
    }
    escrever(&mut b, 512, 0xFFFF_FFFD);
    escrever(&mut b, 516, 0xFFFF_FFFE); // o diretório tem um setor só
    let livre = 0xFFFF_FFFF;
    for (i, nome) in ["Root Entry"].iter().chain(nomes).enumerate() {
        let em = 1024 + i * 128;
        let unidades: Vec<u8> = nome.encode_utf16().flat_map(u16::to_le_bytes).collect();
        b[em..em + unidades.len()].copy_from_slice(&unidades);
        b[em + 0x40] = unidades.len() as u8 + 2;
        escrever(&mut b, em + 0x44, livre);
        // Os irmãos vêm encadeados pela direita.
        escrever(&mut b, em + 0x48, if i > 0 && i < nomes.len() { i as u32 + 1 } else { livre });
        escrever(&mut b, em + 0x4C, if i == 0 && !nomes.is_empty() { 1 } else { livre });
    }
    b[1024 + 0x50..1024 + 0x60].copy_from_slice(&classe_da_raiz);
    b
}

#[test]
fn conteiner_ole_e_classificado_pelo_diretorio() {
    let msi = [0x84, 0x10, 0x0C, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];
    for (nome, nomes, classe, esperado) in [
        ("a.doc", &["Data", "WordDocument"][..], [0; 16], "DOC (application/msword)"),
        ("a.xls", &["WORKBOOK"], [0; 16], "XLS (application/vnd.ms-excel)"),
        ("a.ppt", &["PowerPoint Document"], [0; 16], "PPT (application/vnd.ms-powerpoint)"),
        ("a.msg", &["__properties_version1.0"], [0; 16], "MSG (application/vnd.ms-outlook)"),
        ("a.msi", &[], msi, "MSI (application/x-msi)"),
        ("a.docx", &["EncryptionInfo", "EncryptedPackage"], [0; 16], "documento do Office protegido por senha (application/x-ole-storage)"),
        ("a.doc", &["Outra"], [0; 16], "um contêiner OLE da Microsoft (application/x-ole-storage)"),
    ] {
        let laudo = laudo_de(nome, &ole(nomes, classe));
        assert_eq!(tipo(&laudo, "Tipo real"), [esperado], "{nome} {nomes:?}");
        assert!(!alertas(&laudo).contains(&"A extensão não combina com o conteúdo"), "{nome}");
        // Do formato antigo só saem metadados: o laudo diz o que não foi examinado.
        let antigo = ["a.doc", "a.xls", "a.ppt"].contains(&nome) && !esperado.contains("contêiner");
        assert_eq!(falhas(&laudo, "Office").iter().any(|f| f.contains("formato antigo: texto")), antigo, "{nome} {:?}", laudo.falhas);
    }
    let laudo = laudo_de("a.docx", &ole(&["EncryptedPackage"], [0; 16]));
    assert_eq!(falhas(&laudo, "Office"), ["o documento tem senha: não foi aberto"]);
    let laudo = laudo_de("foto.jpg", &ole(&["WordDocument"], [0; 16]));
    assert_eq!(alertas(&laudo), ["A extensão não combina com o conteúdo"]);
}

#[test]
fn ole_com_cadeia_circular_ou_cortado_nao_trava() {
    let mut circular = ole(&["WordDocument"], [0; 16]);
    circular[516..520].copy_from_slice(&1u32.to_le_bytes());
    let curto = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1".to_vec();
    for conteudo in [circular, curto] {
        let laudo = laudo_de("a.doc", &conteudo);
        assert_eq!(tipo(&laudo, "Tipo real"), ["um contêiner OLE da Microsoft (application/x-ole-storage)"]);
    }
}

#[test]
fn assinaturas_que_o_infer_nao_cobre() {
    let mut quadro = vec![0xFF, 0xFB, 0x90, 0x00];
    quadro.resize(417, 0);
    for (nome, conteudo, esperado) in [
        ("sem-id3.mp3", quadro.repeat(4), "MP3 (audio/mpeg)"),
        ("grande.tif", b"MM\0+\0\x08\0\0\0\0\0\0\0\x10".to_vec(), "TIF (image/tiff)"),
        ("foto.heic", b"\0\0\0\x14ftyphevc\0\0\0\0\0\0\0\0".to_vec(), "HEIF (image/heif)"),
        ("bom.pdf", b"\xEF\xBB\xBF%PDF-1.3\n".to_vec(), "PDF (application/pdf)"),
    ] {
        let laudo = laudo_de(nome, &conteudo);
        assert_eq!(tipo(&laudo, "Tipo real"), [esperado], "{nome}");
        assert!(!alertas(&laudo).contains(&"A extensão não combina com o conteúdo"), "{nome}");
    }
    let laudo = laudo_de("bom.pdf", b"\xEF\xBB\xBF%PDF-1.3\n");
    assert_eq!(tipo(&laudo, "Observação sobre o formato"), ["Há 3 bytes antes do cabeçalho %PDF-; a norma tolera até 1024"]);
}
