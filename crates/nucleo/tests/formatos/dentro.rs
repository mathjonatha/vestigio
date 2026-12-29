use std::io::Cursor;

use exif::experimental::Writer;
use exif::{Field, In, Rational, Tag, Value};
use lopdf::{Stream, dictionary, text_string};
use nucleo::{Filho, Laudo};

use crate::comum::{alertas, falhas, laudo_de, valores};
use crate::imagens::jpeg;
use crate::office::zip;
use crate::pdf::{bytes, documento};

/// JPEG com EXIF: câmera, autor, data e, se pedido, localização.
pub fn jpeg_com_exif(autor: &str, gps: bool) -> Vec<u8> {
    let ascii = |t: &str| Value::Ascii(vec![t.as_bytes().to_vec()]);
    let graus = |g, m| Value::Rational(vec![Rational { num: g, denom: 1 }, Rational { num: m, denom: 1 }, Rational { num: 0, denom: 1 }]);
    let campo = |tag, value| Field { tag, ifd_num: In::PRIMARY, value };
    let mut campos = vec![
        campo(Tag::Model, ascii("Camera de Teste")),
        campo(Tag::Artist, ascii(autor)),
        campo(Tag::DateTimeOriginal, ascii("2001:02:03 04:05:06")),
    ];
    if gps {
        campos.extend([
            campo(Tag::GPSLatitude, graus(23, 30)),
            campo(Tag::GPSLatitudeRef, ascii("S")),
            campo(Tag::GPSLongitude, graus(46, 45)),
            campo(Tag::GPSLongitudeRef, ascii("W")),
        ]);
    }
    let mut escritor = Writer::new();
    campos.iter().for_each(|c| escritor.push_field(c));
    let mut tiff = Cursor::new(Vec::new());
    escritor.write(&mut tiff, false).unwrap();
    let corpo = [b"Exif\0\0".as_slice(), tiff.get_ref()].concat();
    let original = jpeg();
    let tamanho = u16::try_from(corpo.len() + 2).unwrap().to_be_bytes();
    [&original[..2], &[0xFF, 0xE1], &tamanho, &corpo, &original[2..]].concat()
}

fn filho<'a>(laudo: &'a Laudo, nome: &str) -> &'a Filho {
    laudo.filhos.iter().find(|f| f.nome.as_deref() == Some(nome)).unwrap_or_else(|| panic!("{nome}: {:?}", laudo.filhos))
}

fn dado(filho: &Filho, campo: &str) -> String {
    filho.dados.iter().find(|d| d.campo == campo).map(|d| d.valor.to_string()).unwrap_or_default()
}

fn internos(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "Arquivos internos", campo)
}

fn docx(figura: &[u8]) -> Vec<u8> {
    let incorporado = zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("xl/workbook.xml", b"<workbook/>"),
        ("docProps/core.xml", br#"<p><creator>Autora da planilha</creator></p>"#),
    ]);
    zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("word/document.xml", b"<document/>"),
        ("word/media/image1.jpg", figura),
        ("word/media/image2.jpg", &jpeg()),
        ("word/embeddings/planilha.xlsx", &incorporado),
    ])
}

#[test]
fn figura_com_exif_dentro_de_um_docx() {
    let laudo = laudo_de("prova.docx", &docx(&jpeg_com_exif("Autora da foto", true)));
    assert!(falhas(&laudo, "arquivos internos").is_empty(), "{:?}", laudo.falhas);
    let figura = filho(&laudo, "word/media/image1.jpg");
    assert_eq!((&*figura.papel, &*figura.tipo, figura.dentro_de), ("Figura do documento", "Imagem JPEG", None));
    assert_eq!(dado(figura, "Câmera"), "Camera de Teste");
    assert_eq!(dado(figura, "Autor"), "Autora da foto");
    assert_eq!(dado(figura, "Localização (GPS)"), "-23.500000, -46.750000");
    assert_eq!(dado(filho(&laudo, "word/embeddings/planilha.xlsx"), "Autor"), "Autora da planilha");
    assert_eq!(internos(&laudo, "Arquivos internos examinados"), ["3"]);
    assert_eq!(internos(&laudo, "Figuras internas sem metadado"), ["1"]);
    assert_eq!(internos(&laudo, "Arquivos internos com localização (GPS)"), ["1"]);
    assert_eq!(laudo.filhos.len(), 2);
    // A data e o autor são da figura: nada disso vale para o documento.
    assert!(
        laudo.linha_do_tempo.iter().all(|m| !m.o_que.contains("Capturada") && m.quando.local.year() != 2001),
        "{:?}",
        laudo.linha_do_tempo
    );
    assert!(!laudo.cadeia.iter().any(|p| p.detalhe.as_deref().is_some_and(|d| d.contains("Camera de Teste") || d.contains("Autora"))));
    assert!(alertas(&laudo).is_empty(), "{:?}", alertas(&laudo));

    // Para fora vai a câmera, que é declarada, e nada de nome, autor ou lugar.
    let fora = laudo.para_fora().para_json().unwrap();
    assert!(fora.contains("Camera de Teste"));
    for texto in ["Autora", "-23.5", "image1", "planilha"] {
        assert!(!fora.contains(texto), "{texto}");
    }
}

#[test]
fn figura_e_anexo_de_um_pdf() {
    let (mut doc, catalogo) = documento(1);
    let figura = jpeg_com_exif("Autora", false);
    let imagem = dictionary! { "Type" => "XObject", "Subtype" => "Image", "Filter" => "DCTDecode", "Width" => 1, "Height" => 1 };
    doc.add_object(Stream::new(imagem, figura).with_compression(false));
    let interno = zip(&[("dentro.jpg", &jpeg_com_exif("Outra", false))]);
    let arquivo = doc.add_object(Stream::new(dictionary! { "Type" => "EmbeddedFile" }, interno));
    let especificacao = doc.add_object(dictionary! {
        "Type" => "Filespec", "F" => text_string("fotos.zip"), "EF" => dictionary! { "F" => arquivo },
    });
    let nomes = dictionary! { "EmbeddedFiles" => dictionary! { "Names" => vec![text_string("fotos.zip"), especificacao.into()] } };
    doc.get_object_mut(catalogo).unwrap().as_dict_mut().unwrap().set("Names", nomes);
    let laudo = laudo_de("prova.pdf", &bytes(doc));

    assert!(falhas(&laudo, "arquivos internos").is_empty(), "{:?}", laudo.falhas);
    assert!(laudo.filhos.iter().any(|f| f.papel == "Figura do PDF" && dado(f, "Autor") == "Autora"), "{:?}", laudo.filhos);
    let anexo = laudo.filhos.iter().position(|f| f.nome.as_deref() == Some("fotos.zip")).unwrap();
    let dentro = filho(&laudo, "dentro.jpg");
    assert_eq!((dentro.dentro_de, dado(dentro, "Autor").as_str()), (Some(anexo), "Outra"));
}

#[test]
fn para_de_abrir_no_terceiro_nivel() {
    let mut conteudo = jpeg_com_exif("Fundo", false);
    for nome in ["a.jpg", "n3.zip", "n2.zip", "n1.zip"] {
        conteudo = zip(&[(nome, &conteudo)]);
    }
    let laudo = laudo_de("n0.zip", &conteudo);
    let nomes: Vec<&str> = laudo.filhos.iter().filter_map(|f| f.nome.as_deref()).collect();
    assert_eq!(nomes, ["n1.zip", "n2.zip", "n3.zip"]);
}

#[test]
fn teto_de_tamanho_e_de_quantidade_vira_falha() {
    let grande = vec![0; 33 * 1024 * 1024];
    let laudo = laudo_de("g.zip", &zip(&[("grande.bin", &grande), ("pequeno.bin", b"x")]));
    assert!(falhas(&laudo, "arquivos internos").iter().any(|m| m.contains("limite de tamanho")), "{:?}", laudo.falhas);
    // A entrada pequena não tem o que dizer: só é contada.
    assert!(laudo.filhos.is_empty());
    assert_eq!(internos(&laudo, "Outras entradas sem metadado"), ["1"]);

    let vazio = zip(&[]);
    let nomes: Vec<String> = (0..250).map(|i| format!("{i}.bin")).collect();
    let entradas: Vec<(&str, &[u8])> = nomes.iter().map(|n| (n.as_str(), vazio.as_slice())).collect();
    let laudo = laudo_de("m.zip", &zip(&entradas));
    assert_eq!(laudo.filhos.len(), 200);
    assert!(falhas(&laudo, "arquivos internos").iter().any(|m| m.contains("demais")), "{:?}", laudo.falhas);
}

#[test]
fn anexo_de_email() {
    let foto = zip(&[("f.jpg", &jpeg_com_exif("Remetente", false))]);
    let base64: String = base64(&foto);
    let eml = format!(
        "From: a@x.invalid\r\nMessage-ID: <1@x>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=p\r\n\r\n\
         --p\r\nContent-Type: application/zip\r\nContent-Disposition: attachment; filename=fotos.zip\r\n\
         Content-Transfer-Encoding: base64\r\n\r\n{base64}\r\n--p--\r\n"
    );
    let laudo = laudo_de("m.eml", eml.as_bytes());
    assert_eq!(filho(&laudo, "fotos.zip").papel, "Anexo do e-mail");
    assert_eq!(dado(filho(&laudo, "f.jpg"), "Autor"), "Remetente");
}

fn base64(bytes: &[u8]) -> String {
    const LETRAS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut saida = String::new();
    for pedaco in bytes.chunks(3) {
        let n = pedaco.iter().enumerate().fold(0u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
        for i in 0..4 {
            let letra = LETRAS[(n >> (18 - 6 * i)) as usize & 63];
            saida.push(if i <= pedaco.len() { char::from(letra) } else { '=' });
        }
    }
    saida
}

/// PDF de uma página gravado duas vezes: a segunda troca o texto, e a primeira continua lá.
pub fn pdf_de_duas_versoes(antigo: &str, novo: &str) -> Vec<u8> {
    let texto = |t: &str| {
        let fluxo = format!("BT /F1 12 Tf 50 700 Td ({t}) Tj ET");
        format!("<< /Length {} >>\nstream\n{fluxo}\nendstream", fluxo.len())
    };
    let objetos = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>".to_owned(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
        texto(antigo),
    ];
    let mut saida = String::from("%PDF-1.7\n");
    let mut posicoes = Vec::new();
    for (i, objeto) in objetos.iter().enumerate() {
        posicoes.push(saida.len());
        saida += &format!("{} 0 obj\n{objeto}\nendobj\n", i + 1);
    }
    let tabela = saida.len();
    saida += "xref\n0 6\n0000000000 65535 f \n";
    posicoes.iter().for_each(|p| saida += &format!("{p:010} 00000 n \n"));
    saida += &format!("trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{tabela}\n%%EOF\n");
    let posicao = saida.len();
    saida += &format!("5 0 obj\n{}\nendobj\n", texto(novo));
    let segunda = saida.len();
    saida +=
        &format!("xref\n5 1\n{posicao:010} 00000 n \ntrailer\n<< /Size 6 /Root 1 0 R /Prev {tabela} >>\nstartxref\n{segunda}\n%%EOF\n");
    saida.into_bytes()
}

/// E-mail com um anexo.
pub fn eml_com(nome: &str, anexo: &[u8]) -> Vec<u8> {
    format!(
        "From: a@x.invalid\r\nMessage-ID: <1@x>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=p\r\n\r\n\
         --p\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename={nome}\r\n\
         Content-Transfer-Encoding: base64\r\n\r\n{}\r\n--p--\r\n",
        base64(anexo)
    )
    .into_bytes()
}

/// Uma prova com trecho apagado, comentário, texto oculto e uma foto com miniatura antiga.
pub fn prova_suja() -> Vec<u8> {
    use crate::sobra::{cena, codificar, com_miniatura};
    let corpo = r#"<w:p><w:del w:author="Autora" w:date="2024-03-05T10:00:00Z"><w:r><w:delText>Gabarito: 1-D, 2-A</w:delText></w:r></w:del>
<w:r><w:rPr><w:vanish/></w:rPr><w:t>resposta escondida</w:t></w:r></w:p>"#;
    let comentarios =
        r#"<w:comments xmlns:w="urn:w"><w:comment w:author="Revisor"><w:p><w:r><w:t>trocar a 3</w:t></w:r></w:p></w:comment></w:comments>"#;
    let limpa = codificar(&cena(160, 120, false, false), 160, 120, 70);
    let figura = com_miniatura(&codificar(&cena(640, 480, true, false), 640, 480, 90), &limpa);
    let documento = format!(r#"<w:document xmlns:w="urn:w"><w:body>{corpo}</w:body></w:document>"#);
    zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("word/document.xml", documento.as_bytes()),
        ("word/comments.xml", comentarios.as_bytes()),
        ("word/media/image1.jpg", &figura),
    ])
}

fn titulos(laudo: &Laudo) -> Vec<&str> {
    let mut titulos = alertas(laudo);
    titulos.sort_unstable();
    titulos
}

#[test]
fn documento_anexado_tem_os_proprios_achados() {
    let laudo = laudo_de("mensagem.eml", &eml_com("prova.docx", &prova_suja()));
    let prova = filho(&laudo, "prova.docx");
    assert!(prova.incompleto.is_empty(), "{:?}", prova.incompleto);
    for (campo, parte) in
        [("Trecho apagado", "Gabarito: 1-D, 2-A"), ("Texto oculto", "resposta escondida"), ("Comentário de revisão", "trocar a 3")]
    {
        assert!(dado(prova, campo).contains(parte), "{campo}: {:?}", prova.dados);
    }
    assert_eq!(
        titulos(&laudo),
        [
            "Anexo do e-mail: Há conteúdo guardado que não aparece na leitura normal",
            "Figura do documento: A miniatura da foto não é igual à imagem"
        ]
    );
    let alerta = laudo.alertas.iter().find(|a| a.titulo.starts_with("Anexo")).unwrap();
    assert_eq!(alerta.detalhe.as_deref(), Some("prova.docx"));
    // Datas e autores são do anexo, e não da mensagem.
    assert!(laudo.linha_do_tempo.iter().all(|m| !m.o_que.contains("alteração")), "{:?}", laudo.linha_do_tempo);
    assert!(laudo.cadeia.iter().all(|p| !p.frase.contains("revisões")), "{:?}", laudo.cadeia);
    let fora = laudo.para_fora().para_json().unwrap();
    for texto in ["Gabarito", "Autora", "Revisor", "escondida", "trocar", "prova.docx"] {
        assert!(!fora.contains(texto), "{texto}");
    }
}

#[test]
fn pdf_de_duas_versoes_dentro_de_zip_e_docx_dentro_de_pdf() {
    let pdf = pdf_de_duas_versoes("questao anulada", "questao nova");
    let laudo = laudo_de("p.zip", &zip(&[("prova.pdf", &pdf)]));
    let prova = filho(&laudo, "prova.pdf");
    assert!(prova.dados.iter().any(|d| d.valor.to_string().contains("questao anulada")), "{:?}", prova.dados);
    // Um só dos dois alertas sobre a regravação, como no arquivo aberto direto.
    assert_eq!(titulos(&laudo), ["Entrada do compactado: Há texto retirado que continua dentro do PDF"]);

    let (mut doc, catalogo) = documento(1);
    let arquivo = doc.add_object(Stream::new(dictionary! { "Type" => "EmbeddedFile" }, prova_suja()));
    let especificacao = doc.add_object(dictionary! {
        "Type" => "Filespec", "F" => text_string("anexa.docx"), "EF" => dictionary! { "F" => arquivo },
    });
    let nomes = dictionary! { "EmbeddedFiles" => dictionary! { "Names" => vec![text_string("anexa.docx"), especificacao.into()] } };
    doc.get_object_mut(catalogo).unwrap().as_dict_mut().unwrap().set("Names", nomes);
    let laudo = laudo_de("capa.pdf", &bytes(doc));
    assert!(dado(filho(&laudo, "anexa.docx"), "Trecho apagado").contains("Gabarito"), "{:?}", laudo.filhos);
    assert!(alertas(&laudo).contains(&"Anexo do PDF: Há conteúdo guardado que não aparece na leitura normal"), "{:?}", alertas(&laudo));
}

#[test]
fn o_que_nao_foi_examinado_por_inteiro_diz_isso() {
    // O e-mail de dentro está no terceiro nível: o anexo dele não é aberto.
    let mut conteudo = eml_com("prova.docx", &prova_suja());
    for nome in ["m.eml", "b.zip", "a.zip"] {
        conteudo = zip(&[(nome, &conteudo)]);
    }
    let laudo = laudo_de("n.zip", &conteudo);
    let fundo = filho(&laudo, "m.eml");
    assert!(fundo.incompleto.iter().any(|m| m.contains("profundidade")), "{fundo:?}");
    assert!(falhas(&laudo, "arquivos internos").iter().any(|m| m.contains("por inteiro")), "{:?}", laudo.falhas);

    let laudo = laudo_de("q.zip", &zip(&[("quebrado.docx", b"PK\x03\x04 lixo que nao abre")]));
    assert!(!filho(&laudo, "quebrado.docx").incompleto.is_empty(), "{:?}", laudo.filhos);
}
