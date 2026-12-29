//! Restos dentro do PDF e caracteres escondidos, em arquivos feitos para isso e limpos.

use lopdf::{Document, Object, Stream, dictionary};
use nucleo::Laudo;

use crate::comum::{alertas, laudo_de, metadados, valores};
use crate::office::zip;

const RESTOS: &str = "Há restos com conteúdo dentro do PDF";
const ESCONDIDOS: &str = "Há caracteres escondidos no texto";

/// Uma página com a fonte e o conteúdo dados; `mexer` acrescenta o que o teste quiser.
fn pdf(fonte: lopdf::Dictionary, conteudo: &str, mexer: impl FnOnce(&mut Document)) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let arvore = doc.new_object_id();
    let fonte = doc.add_object(fonte);
    let conteudo = doc.add_object(Stream::new(dictionary! {}, conteudo.into()));
    let pagina = doc.add_object(dictionary! {
        "Type" => "Page", "Parent" => arvore, "Contents" => conteudo,
        "Resources" => dictionary! { "Font" => dictionary! { "F1" => fonte } },
    });
    doc.objects.insert(arvore, dictionary! { "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1 }.into());
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => arvore });
    doc.trailer.set("Root", catalogo);
    mexer(&mut doc);
    let mut saida = Vec::new();
    doc.save_to(&mut saida).unwrap();
    saida
}

fn helvetica() -> lopdf::Dictionary {
    dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding" }
}

fn restos(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "Restos no PDF", campo)
}

#[test]
fn pdf_limpo_nao_tem_restos_nem_caracteres_escondidos() {
    let laudo = laudo_de("limpo.pdf", &pdf(helvetica(), "BT /F1 12 Tf 50 700 Td (Texto comum) Tj ET", |_| {}));
    assert!(metadados(&laudo, "Restos no PDF").is_empty(), "{:?}", metadados(&laudo, "Restos no PDF"));
    assert!(metadados(&laudo, "Texto escondido").is_empty());
    assert!(laudo.alertas.is_empty(), "{:?}", laudo.alertas);
}

#[test]
fn acha_o_que_nenhuma_pagina_usa() {
    let arquivo = pdf(helvetica(), "BT /F1 12 Tf (Atual) Tj ET", |doc| {
        doc.add_object(Stream::new(dictionary! {}, b"BT /F1 12 Tf (Gabarito antigo: C) Tj ET".to_vec()));
        doc.add_object(Stream::new(dictionary! { "Type" => "XObject", "Subtype" => "Image", "Width" => 640, "Height" => 480 }, vec![0; 4]));
        // Códigos de dois bytes, como os de uma fonte embutida: não viram texto.
        doc.add_object(Stream::new(dictionary! {}, b"BT <00370048005600570049> Tj ET".to_vec()));
        doc.add_object(dictionary! { "Type" => "Page" });
        let pecas = dictionary! { "Editor" => dictionary! { "Private" => Object::Null } };
        doc.catalog_mut().unwrap().set("PieceInfo", pecas);
    });
    let laudo = laudo_de("sobras.pdf", &arquivo);
    assert_eq!(restos(&laudo, "Objetos que nada usa"), ["4"]);
    assert_eq!(restos(&laudo, "Páginas retiradas que continuam no arquivo"), ["1"]);
    assert_eq!(restos(&laudo, "Imagens que nenhuma página usa"), ["640×480 (1 no total)"]);
    assert_eq!(restos(&laudo, "Texto que nenhuma página usa"), ["Gabarito antigo: C"]);
    assert_eq!(restos(&laudo, "Programas que guardaram dados próprios"), ["Editor"]);
    assert_eq!(alertas(&laudo), [RESTOS]);
    assert!(!laudo.para_fora().para_json().unwrap().contains("Gabarito antigo"));
}

#[test]
fn caracteres_invisiveis_num_pdf() {
    // Uma fonte que traduz o código "z" para o espaço de largura zero.
    let mapa = "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
                /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n\
                /CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n\
                1 begincodespacerange\n<00> <FF>\nendcodespacerange\n\
                1 beginbfchar\n<7A> <200B>\nendbfchar\n\
                endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend";
    let mut doc_fonte = None;
    // Os códigos fora do mapa seguem o WinAnsi.
    let arquivo = pdf(helvetica(), "BT /F1 12 Tf 50 700 Td (Gazbazrizto) Tj ET", |doc| {
        let cmap = doc.add_object(Stream::new(dictionary! {}, mapa.into()));
        let (id, _) = doc.objects.iter().find(|(_, o)| o.as_dict().is_ok_and(|d| d.has(b"BaseFont"))).unwrap();
        doc_fonte = Some(*id);
        doc.get_dictionary_mut(doc_fonte.unwrap()).unwrap().set("ToUnicode", cmap);
    });
    let laudo = laudo_de("marcado.pdf", &arquivo);
    assert_eq!(valores(&laudo, "Texto escondido", "Caracteres invisíveis"), ["3"]);
    assert_eq!(valores(&laudo, "Texto escondido", "Quais são"), ["3 × espaço de largura zero"]);
    assert_eq!(valores(&laudo, "Texto escondido", "Páginas com caracteres invisíveis"), ["1"]);
    assert_eq!(alertas(&laudo), [ESCONDIDOS]);
}

#[test]
fn marca_e_letras_trocadas_num_docx() {
    let corpo = "<w:document xmlns:w=\"w\"><w:body><w:p><w:r><w:t>Ga\u{200B}ba\u{200C}ri</w:t></w:r>\
                 <w:r><w:t>\u{200B}to e gab\u{0430}rito</w:t></w:r></w:p></w:body></w:document>";
    let docx = zip(&[("[Content_Types].xml", b"<Types/>"), ("word/document.xml", corpo.as_bytes())]);
    let laudo = laudo_de("marcado.docx", &docx);
    let texto = |campo| valores(&laudo, "Texto escondido", campo);
    assert_eq!(texto("Caracteres invisíveis"), ["3"]);
    assert_eq!(texto("Sequência que eles formam"), ["010"]);
    assert_eq!(texto("Palavras com letras de outro alfabeto"), ["1"]);
    assert_eq!(texto("Exemplos dessas palavras"), ["gab\u{0430}rito"]);
    assert_eq!(alertas(&laudo), [ESCONDIDOS]);
    let fora = laudo.para_fora().para_json().unwrap();
    assert!(!fora.contains("rito") && !fora.contains("\"010\""), "{fora}");
}

/// Como o Word grava: vários pedaços por palavra, propriedades de formatação, correção
/// ortográfica marcada, cabeçalho e rodapé. A marca fica dividida entre os pedaços.
#[test]
fn marca_num_docx_como_o_word_grava() {
    let ns = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
    let pedaco = |texto: &str| {
        format!("<w:r w:rsidR=\"00A1\"><w:rPr><w:lang w:val=\"pt-BR\"/></w:rPr><w:t xml:space=\"preserve\">{texto}</w:t></w:r>")
    };
    let paragrafo = |pedacos: &[&str]| {
        let dentro: String = pedacos.iter().map(|p| pedaco(p)).collect();
        format!("<w:p><w:pPr><w:pStyle w:val=\"Normal\"/></w:pPr><w:proofErr w:type=\"spellStart\"/>{dentro}</w:p>")
    };
    let corpo = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document {ns}><w:body>{}{}{}</w:body></w:document>",
        paragrafo(&["Avaliação de ", "Ciências"]),
        paragrafo(&["1. Qual é a fór", "\u{200B}\u{200C}mula da \u{200B}", "água?"]),
        paragrafo(&["Temperatura de ebulição: 100 °C (μ = 2 μm, ΔT)."]),
    );
    let rodape = format!("<w:ftr {ns}>{}</w:ftr>", paragrafo(&["Cópia da turm\u{0430} B"]));
    let docx = zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("_rels/.rels", b"<Relationships/>"),
        ("word/document.xml", corpo.as_bytes()),
        ("word/footer1.xml", rodape.as_bytes()),
        ("word/styles.xml", b"<w:styles/>"),
        ("docProps/app.xml", b"<Properties><Application>Microsoft Office Word</Application></Properties>"),
    ]);
    let laudo = laudo_de("avaliacao.docx", &docx);
    let texto = |campo| valores(&laudo, "Texto escondido", campo);
    assert_eq!(texto("Caracteres invisíveis"), ["3"]);
    assert_eq!(texto("Sequência que eles formam"), ["010"]);
    assert_eq!(texto("Exemplos dessas palavras"), ["turm\u{0430}"]);
    assert_eq!(alertas(&laudo), [ESCONDIDOS]);
}
