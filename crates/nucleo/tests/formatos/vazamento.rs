//! O que sai do app não leva texto do arquivo. Para cada formato, um arquivo com o
//! marcador em todos os lugares que não são metadado declarado, título e assunto incluídos.

use lopdf::{Document, Object, Stream, StringFormat, dictionary, text_string};
use nucleo::{Laudo, analisar};

use crate::assinatura::{Modo, assinado_como};
use crate::comum::{criar, laudo_de};
use crate::office::zip;

const MARCA: &str = "CANARIO";

/// Confere o que sairia e devolve o laudo completo, para ver que o marcador foi lido.
fn conferir(nome: &str, laudo: &Laudo) {
    let mut fora = laudo.para_fora();
    // O nome e o caminho são de quem pediu a análise.
    fora.nome.clear();
    fora.caminho.clear();
    let json = fora.para_json().unwrap();
    // Também em hexadecimal, que é como identificadores e resumos aparecem.
    let hexadecimal: String = MARCA.bytes().map(|b| format!("{b:02x}")).collect();
    let onde = json.lines().find(|l| l.contains(MARCA) || l.contains(&hexadecimal));
    assert_eq!(onde, None, "{nome}");
}

fn completo(laudo: &Laudo) -> bool {
    laudo.para_json().unwrap().contains(MARCA)
}

#[test]
fn zip_e_office() {
    let zeros = vec![0; 4 * 1024 * 1024];
    let base: [(&str, &[u8]); 2] = [("[Content_Types].xml", b"<Types/>"), ("word/document.xml", b"<d>CANARIO-corpo</d>")];
    let com = |extra: &[(&str, &[u8])]| zip(&[&base[..], extra].concat());
    let personalizada = r#"<Properties><property name="CANARIO-senha-do-cofre"><lpwstr>CANARIO-v</lpwstr></property></Properties>"#;
    let core = r#"<p xmlns:dc="d"><dc:description>CANARIO-comentario</dc:description><keywords>CANARIO-chave</keywords>
        <category>CANARIO-categoria</category><contentStatus>CANARIO-situacao</contentStatus>
        <revision>CANARIO-rev</revision><created>CANARIO-data</created></p>"#;
    let app = r#"<Properties><Manager>CANARIO-gerente</Manager><Template>CANARIO-modelo</Template>
        <AppVersion>CANARIO-versao</AppVersion><TitlesOfParts><vector><lpstr>CANARIO-titulo</lpstr></vector></TitlesOfParts>
        </Properties>"#;
    let vinculo = r#"<Relationships><Relationship Type="x/oleObject" Target="file:///CANARIO-alvo" TargetMode="External"/>
        </Relationships>"#;
    for (nome, arquivo) in [
        ("nomes.zip", zip(&[("../CANARIO-gabarito.txt", b"x"), ("CANARIO-bomba.bin", &zeros), ("C:/CANARIO", b"x")])),
        ("nomes.docx", com(&[("word/../CANARIO-nome", b"x"), ("word/CANARIO.bin", &zeros)])),
        ("prop.docx", com(&[("docProps/custom.xml", personalizada.as_bytes())])),
        ("campos.docx", com(&[("docProps/core.xml", core.as_bytes()), ("docProps/app.xml", app.as_bytes())])),
        ("vinculo.docx", com(&[("word/_rels/CANARIO.xml.rels", vinculo.as_bytes())])),
        ("rels.docx", com(&[("word/_rels/CANARIO-rels.rels", b"<a><b></a>")])),
        ("xml.docx", com(&[("docProps/core.xml", b"<a><CANARIO-tag></a>"), ("docProps/app.xml", b"<CANARIO-x y='1'")])),
        ("folha.xlsx", zip(&[("[Content_Types].xml", b"<Types/>"), ("xl/workbook.xml", br#"<w><s name="CANARIO-aba"/></w>"#)])),
    ] {
        conferir(nome, &laudo_de(nome, &arquivo));
    }
    // O marcador está no laudo do app: o teste não passa por não ter lido.
    assert!(completo(&laudo_de("n.zip", &zip(&[("../CANARIO", b"x")]))));
    assert!(completo(&laudo_de("p.docx", &com(&[("docProps/custom.xml", personalizada.as_bytes())]))));
}

#[test]
fn revisoes_do_office() {
    let corpo = r#"<document><body><p><del author="CANARIO-autor" date="CANARIO-data"><r><delText>CANARIO-apagado</delText></r></del>
<ins author="CANARIO-outro"><r><t>CANARIO-inserido</t></r></ins><r><rPr><vanish/></rPr><t>CANARIO-oculto</t></r></p>
<docPr descr="C:\Users\CANARIO-usuario\a.png"/></body></document>"#;
    let comentarios = r#"<comments><comment author="CANARIO-comentarista"><p><t>CANARIO-comentario</t></p></comment></comments>"#;
    let pessoas =
        r#"<people><person author="CANARIO-pessoa"><presenceInfo providerId="CANARIO-provedor" userId="CANARIO-conta"/></person></people>"#;
    let ajustes =
        r#"<settings><rsids><rsidRoot val="CANARIO-raiz"/><rsid val="CANARIO-rsid"/></rsids><docId val="CANARIO-doc"/></settings>"#;
    let docx = zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("word/document.xml", corpo.as_bytes()),
        ("word/comments.xml", comentarios.as_bytes()),
        ("word/people.xml", pessoas.as_bytes()),
        ("word/settings.xml", ajustes.as_bytes()),
    ]);
    let pasta = r#"<workbook><sheets><sheet name="CANARIO-aba" state="hidden"/></sheets></workbook>"#;
    let notas = r#"<comments><authors><author>CANARIO-autora</author></authors><commentList><comment authorId="0"><t>CANARIO-nota</t></comment></commentList></comments>"#;
    let xlsx = zip(&[("[Content_Types].xml", b"<Types/>"), ("xl/workbook.xml", pasta.as_bytes()), ("xl/comments1.xml", notas.as_bytes())]);
    let anotacao = r#"<notes><p><r><t>CANARIO-anotacao</t></r></p></notes>"#;
    let pptx = zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("ppt/presentation.xml", b"<presentation/>"),
        ("ppt/notesSlides/notesSlide1.xml", anotacao.as_bytes()),
    ]);
    for (nome, arquivo, lidos) in [("r.docx", docx, 9), ("r.xlsx", xlsx, 2), ("r.pptx", pptx, 1)] {
        let laudo = laudo_de(nome, &arquivo);
        conferir(nome, &laudo);
        let achados = laudo.para_json().unwrap().matches(MARCA).count();
        assert!(achados >= lidos, "{nome}: só {achados} marcadores lidos");
    }
}

#[test]
fn email_eml_e_msg() {
    let eml = "Return-Path: <CANARIO-retorno@x.invalid>\r\n\
Received: from CANARIO-servidor (CANARIO-helo [203.0.113.1]) by CANARIO-destino for <CANARIO@x.invalid>; Tue, 5 Mar 2024 10:00:00 -0300\r\n\
Authentication-Results: CANARIO-servidor; spf=CANARIO dkim=pass; dmarc=fail reason=\"CANARIO\"\r\n\
DKIM-Signature: d=CANARIO\r\n\
From: CANARIO-nome <CANARIO-de@x.invalid>\r\nTo: CANARIO-para@x.invalid\r\nCc: CANARIO-copia@x.invalid\r\n\
Reply-To: CANARIO-resposta@x.invalid\r\nSubject: CANARIO-assunto\r\nMessage-ID: <CANARIO-id@x.invalid>\r\n\
X-Mailer: CANARIO-cliente\r\nX-Originating-IP: CANARIO-ip\r\nDate: CANARIO-data\r\nMIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=p\r\n\r\n--p\r\nContent-Type: text/plain\r\n\r\nCANARIO-corpo\r\n\
--p\r\nContent-Type: CANARIO/CANARIO\r\nContent-Disposition: attachment; filename=CANARIO-anexo.bin\r\n\r\nCANARIO-conteudo\r\n--p--\r\n";
    let laudo = laudo_de("m.eml", eml.as_bytes());
    conferir("m.eml", &laudo);
    let achados = laudo.para_json().unwrap().matches(MARCA).count();
    assert!(achados >= 10, "só {achados} marcadores lidos");

    let msg = crate::email::msg(None);
    let laudo = laudo_de("m.msg", &msg);
    let fora = laudo.para_fora().para_json().unwrap();
    for texto in ["Gabarito", "ana@exemplo.invalid", "folha.txt"] {
        assert!(laudo.para_json().unwrap().contains(texto) && !fora.contains(texto), "{texto}");
    }
}

#[test]
fn arquivos_de_dentro() {
    let figura = crate::dentro::jpeg_com_exif("CANARIO-autor", true);
    let xmp = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><d creator="CANARIO-xmp"/></x:xmpmeta>"#;
    let png = [b"\x89PNG\r\n\x1a\n".as_slice(), xmp.as_bytes()].concat();
    let core = r#"<p><title>CANARIO-titulo</title><subject>CANARIO-assunto</subject><creator>CANARIO-criador</creator>
        <lastModifiedBy>CANARIO-editor</lastModifiedBy><description>CANARIO-descricao</description></p>"#;
    let app = r#"<Properties><Company>CANARIO-empresa</Company><Manager>CANARIO-gerente</Manager></Properties>"#;
    let interno = zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("xl/workbook.xml", b"<w/>"),
        ("docProps/core.xml", core.as_bytes()),
        ("docProps/app.xml", app.as_bytes()),
    ]);
    let eml = "From: CANARIO-de@x.invalid\r\nSubject: CANARIO-assunto\r\nMessage-ID: <CANARIO@x>\r\n\r\nCANARIO-corpo\r\n";
    let arquivo = zip(&[
        ("CANARIO-foto.jpg", &figura),
        ("CANARIO-figura.png", &png),
        ("CANARIO-planilha.xlsx", &interno),
        ("CANARIO-mensagem.eml", eml.as_bytes()),
    ]);
    let laudo = laudo_de("c.zip", &arquivo);
    conferir("c.zip", &laudo);
    assert!(!laudo.para_fora().para_json().unwrap().contains("-23.5"), "localização");
    let campos = |nome: &str| laudo.filhos.iter().find(|f| f.nome.as_deref() == Some(nome)).map_or(0, |f| f.dados.len());
    for nome in ["CANARIO-foto.jpg", "CANARIO-figura.png", "CANARIO-planilha.xlsx", "CANARIO-mensagem.eml"] {
        assert!(campos(nome) > 0, "{nome}: {:?}", laudo.filhos);
    }
}

#[test]
fn documentos_dentro_de_outros() {
    use crate::dentro::{eml_com, pdf_de_duas_versoes};
    let corpo = r#"<w:p><w:del w:author="CANARIO-autor" w:date="CANARIO-data"><w:r><w:delText>CANARIO-apagado</w:delText></w:r></w:del></w:p>
<w:p><w:r><w:rPr><w:vanish/></w:rPr><w:t>CANARIO-oculto</w:t></w:r></w:p>"#;
    let comentarios = r#"<comments><comment author="CANARIO-quem"><p><t>CANARIO-comentario</t></p></comment></comments>"#;
    let docx = crate::office::docx(corpo, &[("word/comments.xml", comentarios)]);
    let pdf = pdf_de_duas_versoes("CANARIO-retirado", "CANARIO-novo");
    let (mut doc, catalogo) = crate::pdf::documento(1);
    let arquivo = doc.add_object(Stream::new(dictionary! { "Type" => "EmbeddedFile" }, docx.clone()));
    let especificacao = doc.add_object(dictionary! {
        "Type" => "Filespec", "F" => text_string("CANARIO.docx"), "EF" => dictionary! { "F" => arquivo },
    });
    let nomes = dictionary! { "EmbeddedFiles" => dictionary! { "Names" => vec![text_string("CANARIO.docx"), especificacao.into()] } };
    doc.get_object_mut(catalogo).unwrap().as_dict_mut().unwrap().set("Names", nomes);
    for (nome, arquivo) in
        [("e.eml", eml_com("CANARIO.docx", &docx)), ("z.zip", zip(&[("CANARIO.pdf", &pdf)])), ("p.pdf", crate::pdf::bytes(doc))]
    {
        let laudo = laudo_de(nome, &arquivo);
        conferir(nome, &laudo);
        let achados: usize = laudo.filhos.iter().flat_map(|f| &f.dados).filter(|d| d.valor.to_string().contains(MARCA)).count();
        assert!(achados >= 2, "{nome}: {:?}", laudo.filhos);
        assert!(!laudo.alertas.is_empty(), "{nome}");
    }
}

/// PDF de uma página com um XMP e o que mais se quiser no catálogo.
fn pdf(xmp: &str, filtro: Option<&str>) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let arvore = doc.new_object_id();
    let pagina = doc.add_object(dictionary! { "Type" => "Page", "Parent" => arvore });
    doc.objects.insert(arvore, dictionary! { "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1 }.into());
    let mut fluxo = dictionary! { "Type" => "Metadata" };
    if let Some(filtro) = filtro {
        fluxo.set("Filter", Object::Name(filtro.into()));
    }
    let xmp = doc.add_object(Stream::new(fluxo, xmp.into()));
    let arquivo = doc.add_object(Stream::new(dictionary! { "Type" => "EmbeddedFile" }, b"CANARIO".to_vec()));
    let anexo = doc.add_object(dictionary! {
        "Type" => "Filespec", "F" => text_string("CANARIO-anexo.xlsx"), "EF" => dictionary! { "F" => arquivo },
    });
    let assinatura = doc.add_object(dictionary! {
        "Type" => "Sig", "SubFilter" => "CANARIO.formato", "Name" => text_string("CANARIO-nome"),
        "Reason" => text_string("CANARIO-motivo"), "Location" => text_string("CANARIO-local"),
        "M" => text_string("CANARIO-data"), "ByteRange" => vec![0.into(), 1.into(), 2.into(), 3.into()],
        "Contents" => text_string("x"),
    });
    let catalogo = doc.add_object(dictionary! {
        "Type" => "Catalog", "Pages" => arvore, "Metadata" => xmp, "AF" => vec![anexo.into()], "Assinado" => assinatura,
    });
    let info = doc.add_object(dictionary! {
        "Keywords" => text_string("CANARIO-chaves"), "CANARIO-chave" => text_string("CANARIO-valor"),
        "CreationDate" => text_string("CANARIO-quando"),
    });
    doc.trailer.set("Root", catalogo);
    doc.trailer.set("Info", info);
    let mut saida = Vec::new();
    doc.save_to(&mut saida).unwrap();
    saida
}

#[test]
fn pdf_com_marcador_em_tudo() {
    let xmp = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><d xmlns:dc="d"><dc:description><li>CANARIO-descricao</li></dc:description>
        <DocumentID>CANARIO-id</DocumentID><InstanceID>CANARIO-inst</InstanceID><CreateDate>CANARIO-data</CreateDate>
        <CANARIO-livre>CANARIO-texto</CANARIO-livre></d></x:xmpmeta>"#;
    let laudo = laudo_de("tudo.pdf", &pdf(xmp, None));
    conferir("tudo.pdf", &laudo);
    assert!(completo(&laudo));
    for (nome, filtro) in [("filtro.pdf", "CANARIO-filtro"), ("filtro2.pdf", "CANARIO/a")] {
        conferir(nome, &laudo_de(nome, &pdf("abc", Some(filtro))));
    }
    conferir("quebrado.pdf", &laudo_de("quebrado.pdf", &pdf("<a><CANARIO>", None)));
    conferir("lixo.pdf", &laudo_de("lixo.pdf", b"%PDF-1.7\n1 0 obj << /CANARIO /CANARIO >> CANARIO"));
}

#[test]
fn imagens_audio_e_disfarces() {
    fn pedaco(tipo: &[u8; 4], conteudo: &[u8]) -> Vec<u8> {
        let corpo = [&tipo[..], conteudo].concat();
        let crc = !corpo
            .iter()
            .fold(!0u32, |crc, &b| (0..8).fold(crc ^ u32::from(b), |c, _| (c >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(c & 1))));
        [&(conteudo.len() as u32).to_be_bytes()[..], &corpo, &crc.to_be_bytes()].concat()
    }
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(pedaco(b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0]));
    for texto in ["parameters\0CANARIO-prompt", "Comment\0CANARIO-com", "Description\0CANARIO-desc", "CANARIO-chave\0x", "Texto\0CANARIO-t"]
    {
        png.extend(pedaco(b"tEXt", texto.as_bytes()));
    }
    png.extend(pedaco(b"IEND", b""));

    let quadro =
        |nome: &str, conteudo: &str| [nome.as_bytes(), &(conteudo.len() as u32).to_be_bytes(), &[0, 0], conteudo.as_bytes()].concat();
    let quadros = [
        quadro("USLT", "\x03por\0CANARIO-letra"),
        quadro("TXXX", "\x03CANARIO-chave\0CANARIO-valor"),
        quadro("COMM", "\x03por\0CANARIO-comm"),
    ]
    .concat();
    let tamanho = quadros.len() as u32;
    let mp3 = [&b"ID3\x03\x00\x00"[..], &[21, 14, 7, 0].map(|d| ((tamanho >> d) & 0x7F) as u8), &quadros, b"\xff\xfb\x90\x00"].concat();

    let disfarces: [(&str, &[u8]); 7] = [
        ("texto.png", &png),
        ("musica.mp3", &mp3),
        ("disfarce.json", br#"{"a":"%PDF-1.7","Title":"CANARIO-t","Comment":"CANARIO-j","gabarito":"CANARIO-g"}"#),
        ("disfarce.svg", br#"<?xml version="1.0"?><!-- %PDF-1.7 --><svg><title>CANARIO-svg</title></svg>"#),
        ("disfarce.vcf", b"BEGIN:VCARD\r\nNOTE:%PDF-1.7\r\nTITLE:CANARIO-v\r\nFN:CANARIO-n\r\nEND:VCARD\r\n"),
        ("gif.html", b"GIF89a<html><head><title>CANARIO-html</title></head></html>"),
        ("bm.json", br#"BM{"Title": "CANARIO-bm"}"#),
    ];
    for (nome, conteudo) in disfarces {
        conferir(nome, &laudo_de(nome, conteudo));
    }
}

#[test]
fn marca_de_download() {
    let (_pasta, caminho) = criar("zona.txt", b"abc");
    let mut fluxo = caminho.clone().into_os_string();
    fluxo.push(":Zone.Identifier");
    std::fs::write(
        fluxo,
        "[ZoneTransfer]\nZoneId=CANARIO-texto no ZoneId\nOutra=CANARIO-o\nHostUrl=CANARIO-sem-esquema?t=1\n\
         ReferrerUrl=CANARIO-ref\n",
    )
    .unwrap();
    let laudo = analisar(&caminho).unwrap();
    conferir("zona.txt", &laudo);
    assert!(completo(&laudo));
}

/// Certificado, fontes, `/ID`, histórico, camada, anotação escondida e os detalhes da
/// cadeia de origem.
#[test]
fn assinatura_fontes_identificadores_e_cadeia() {
    let modo = Modo { titular: Some("CN=CANARIO-titular,O=CANARIO-organizacao"), ..Default::default() };
    let (_pasta, caminho) = criar("assinado.pdf", &assinado_como(modo));
    let mut fluxo = caminho.clone().into_os_string();
    fluxo.push(":Zone.Identifier");
    std::fs::write(fluxo, "[ZoneTransfer]\nZoneId=3\nHostUrl=https://CANARIO.invalid/prova\n").unwrap();
    let laudo = analisar(&caminho).unwrap();
    conferir("assinado.pdf", &laudo);
    let detalhes: Vec<&str> = laudo.cadeia.iter().filter_map(|p| p.detalhe.as_deref()).collect();
    assert!(detalhes.iter().any(|d| d.contains("CANARIO-titular")), "{detalhes:?}");
    assert!(detalhes.iter().any(|d| d.contains("CANARIO.invalid")), "{detalhes:?}");

    let mut doc = Document::with_version("1.7");
    let arvore = doc.new_object_id();
    let programa = doc.add_object(Stream::new(dictionary! {}, b"CANARIO-programa".to_vec()));
    let descritor = doc.add_object(dictionary! { "Type" => "FontDescriptor", "FontFile2" => programa });
    let fonte = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "TrueType", "BaseFont" => "CANARIO-Fonte", "Encoding" => "WinAnsiEncoding",
        "FontDescriptor" => descritor,
    });
    let camada = doc.add_object(dictionary! { "Type" => "OCG", "Name" => text_string("CANARIO-camada") });
    let conteudo = doc.add_object(Stream::new(
        dictionary! {},
        b"/OC /CANARIO BDC BT /F1 12 Tf 50 700 Td (CANARIO escondido na camada) Tj ET EMC".to_vec(),
    ));
    let anotacao = doc.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "FreeText", "F" => 2, "Contents" => text_string("CANARIO-anotacao"),
    });
    let pagina = doc.add_object(dictionary! {
        "Type" => "Page", "Parent" => arvore, "Contents" => conteudo, "Annots" => vec![anotacao.into()],
        "MediaBox" => vec![0.into(), 0.into(), 600.into(), 800.into()],
        "Resources" => dictionary! {
            "Font" => dictionary! { "F1" => fonte }, "Properties" => dictionary! { "CANARIO" => camada },
        },
    });
    doc.objects.insert(arvore, dictionary! { "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1 }.into());
    let historico = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><d xmlns:xmpMM="m" xmlns:stEvt="e"><xmpMM:History><Seq>
        <li stEvt:action="CANARIO-acao" stEvt:when="CANARIO-quando" stEvt:softwareAgent="CANARIO-programa"/>
        </Seq></xmpMM:History></d></x:xmpmeta>"#;
    let xmp = doc.add_object(Stream::new(dictionary! { "Type" => "Metadata" }, historico.into()));
    let catalogo = doc.add_object(dictionary! {
        "Type" => "Catalog", "Pages" => arvore, "Metadata" => xmp,
        "OCProperties" => dictionary! { "OCGs" => vec![camada.into()], "D" => dictionary! { "OFF" => vec![camada.into()] } },
    });
    doc.trailer.set("Root", catalogo);
    let id = || Object::String(b"CANARIO-identificador".to_vec(), StringFormat::Literal);
    doc.trailer.set("ID", vec![id(), id()]);
    let mut arquivo = Vec::new();
    doc.save_to(&mut arquivo).unwrap();
    let laudo = laudo_de("fontes.pdf", &arquivo);
    conferir("fontes.pdf", &laudo);
    let completo = laudo.para_json().unwrap();
    for lido in ["CANARIO-Fonte", "CANARIO-programa", "CANARIO escondido", "CANARIO-anotacao", "43414e4152494f"] {
        assert!(completo.contains(lido), "o teste não leu {lido}");
    }
}

/// Um DOC antigo com título, assunto e autor no fluxo de resumo.
fn doc_antigo(titulo: &str, assunto: &str, autor: &str) -> Vec<u8> {
    let textos = [(2u32, titulo), (3, assunto), (4, autor)];
    let mut valores = Vec::new();
    let mut indice = Vec::new();
    let inicio = 8 + 8 * textos.len();
    for (id, texto) in textos {
        indice.extend([id.to_le_bytes(), ((inicio + valores.len()) as u32).to_le_bytes()].concat());
        let mut bytes = texto.as_bytes().to_vec();
        bytes.push(0);
        valores.extend([30u32.to_le_bytes(), (bytes.len() as u32).to_le_bytes()].concat());
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        valores.extend(bytes);
    }
    let secao = [&((inicio + valores.len()) as u32).to_le_bytes()[..], &3u32.to_le_bytes(), &indice, &valores].concat();
    let formato = [0xE0, 0x85, 0x9F, 0xF2, 0xF9, 0x4F, 0x68, 0x10, 0xAB, 0x91, 0x08, 0x00, 0x2B, 0x27, 0xB3, 0xD9];
    let resumo = [&[0xFE, 0xFF, 0, 0, 6, 0, 2, 0][..], &[0; 16], &1u32.to_le_bytes(), &formato, &48u32.to_le_bytes(), &secao].concat();
    let mut arquivo = cfb::CompoundFile::create(std::io::Cursor::new(Vec::new())).unwrap();
    for (nome, conteudo) in [("WordDocument", &[0u8; 64][..]), ("\u{5}SummaryInformation", &resumo)] {
        std::io::Write::write_all(&mut arquivo.create_stream(nome).unwrap(), conteudo).unwrap();
    }
    arquivo.flush().unwrap();
    arquivo.into_inner().into_inner()
}

#[test]
fn titulo_e_assunto_nao_saem_em_formato_nenhum() {
    let xmp = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><d xmlns:dc="d"><dc:title><li>CANARIO-xmptitulo</li></dc:title>
        <dc:subject><li>CANARIO-xmpassunto</li></dc:subject></d></x:xmpmeta>"#;
    let (mut doc, catalogo) = crate::pdf::documento(1);
    let fluxo = doc.add_object(Stream::new(dictionary! { "Type" => "Metadata" }, xmp.into()));
    doc.get_object_mut(catalogo).unwrap().as_dict_mut().unwrap().set("Metadata", fluxo);
    let info = doc.add_object(dictionary! { "Title" => text_string("CANARIO-titulo"), "Subject" => text_string("CANARIO-assunto") });
    doc.trailer.set("Info", info);

    let core = r#"<p><title>CANARIO-titulo</title><subject>CANARIO-assunto</subject></p>"#.as_bytes();
    let office = |parte: &str| zip(&[("[Content_Types].xml", b"<Types/>"), (parte, b"<d/>"), ("docProps/core.xml", core)]);
    let quadro =
        |nome: &str, texto: &str| [nome.as_bytes(), &(texto.len() as u32 + 1).to_be_bytes(), &[0, 0, 3], texto.as_bytes()].concat();
    let quadros = [quadro("TIT2", "CANARIO-faixa"), quadro("TIT3", "CANARIO-subtitulo")].concat();
    let tamanho = quadros.len() as u32;
    let mp3 = [&b"ID3\x03\x00\x00"[..], &[21, 14, 7, 0].map(|d| ((tamanho >> d) & 0x7F) as u8), &quadros, b"\xff\xfb\x90\x00"].concat();

    for (nome, arquivo) in [
        ("t.pdf", crate::pdf::bytes(doc)),
        ("t.docx", office("word/document.xml")),
        ("t.xlsx", office("xl/workbook.xml")),
        ("t.pptx", office("ppt/presentation.xml")),
        ("t.doc", doc_antigo("CANARIO-titulo", "CANARIO-assunto", "Ana")),
        ("t.mp3", mp3),
    ] {
        let laudo = laudo_de(nome, &arquivo);
        conferir(nome, &laudo);
        assert!(completo(&laudo), "{nome}: o título não foi lido");
    }
}

#[test]
fn nome_com_cara_de_frase_nao_sai() {
    let longo = format!("CANARIO {}", "palavra ".repeat(12));
    for (nome, autor) in [("longo.docx", longo.as_str()), ("linhas.docx", "CANARIO\nsegunda linha")] {
        let core = format!("<p><creator>{autor}</creator><lastModifiedBy>{autor}</lastModifiedBy></p>");
        let app = format!("<Properties><Company>{autor}</Company><Application>{autor}</Application></Properties>");
        let arquivo = zip(&[
            ("[Content_Types].xml", b"<Types/>"),
            ("word/document.xml", b"<d/>"),
            ("docProps/core.xml", core.as_bytes()),
            ("docProps/app.xml", app.as_bytes()),
        ]);
        let laudo = laudo_de(nome, &arquivo);
        conferir(nome, &laudo);
        assert!(completo(&laudo), "{nome}");
    }
    // Um nome de verdade continua saindo.
    let laudo = laudo_de("curto.doc", &doc_antigo("t", "a", "Maria de Souza"));
    assert!(laudo.para_fora().para_json().unwrap().contains("Maria de Souza"), "{:?}", laudo.secoes);
}
