//! O texto de PDF como o Word e o InDesign o gravam: fonte composta com `ToUnicode`,
//! codificação própria (`Differences`) e texto dentro de Form XObject. Conferido pelas
//! versões anteriores, que mostram o que foi lido.

use lopdf::{Document, IncrementalDocument, Object, ObjectId, Stream, dictionary};

use crate::comum::{laudo_de, valores};

/// Mapa `ToUnicode` de dois bytes: o código é o número da letra no alfabeto dado.
fn mapa(letras: &str) -> Vec<u8> {
    let linhas: String = letras.chars().enumerate().map(|(i, c)| format!("<{:04X}> <{:04X}>\n", i + 1, u32::from(c))).collect();
    format!(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CMapName /Adobe-Identity-UCS def\n\
         /CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n{} beginbfchar\n{linhas}endbfchar\n\
         endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend",
        letras.chars().count()
    )
    .into_bytes()
}

fn codificar(letras: &str, texto: &str) -> String {
    texto.chars().map(|c| format!("{:04X}", letras.chars().position(|l| l == c).unwrap() + 1)).collect()
}

const LETRAS: &str = " abcdefghijklmnopqrstuvwxyzGPR:ãç123";

/// Uma página cujo texto está num formulário, com fonte composta; e o id do formulário.
fn documento(linhas: &[&str]) -> (Vec<u8>, ObjectId) {
    let mut doc = Document::with_version("1.7");
    let arvore = doc.new_object_id();
    let tabela = doc.add_object(Stream::new(dictionary! {}, mapa(LETRAS)));
    let descendente = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "CIDFontType2", "DW" => 500 });
    let fonte = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type0", "BaseFont" => "ABCDEF+Calibri", "Encoding" => "Identity-H",
        "DescendantFonts" => vec![descendente.into()], "ToUnicode" => tabela,
    });
    let formulario = doc.add_object(Stream::new(
        dictionary! {
            "Type" => "XObject", "Subtype" => "Form", "BBox" => vec![0.into(), 0.into(), 600.into(), 800.into()],
            "Resources" => dictionary! { "Font" => dictionary! { "F1" => fonte } },
        },
        desenho(linhas),
    ));
    let conteudo = doc.add_object(Stream::new(dictionary! {}, b"q 1 0 0 1 0 0 cm /Fm0 Do Q".to_vec()));
    let pagina = doc.add_object(dictionary! {
        "Type" => "Page", "Parent" => arvore, "Contents" => conteudo,
        "MediaBox" => vec![0.into(), 0.into(), 600.into(), 800.into()],
        "Resources" => dictionary! { "XObject" => dictionary! { "Fm0" => formulario } },
    });
    doc.objects.insert(arvore, dictionary! { "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1 }.into());
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => arvore });
    doc.trailer.set("Root", catalogo);
    let mut saida = Vec::new();
    doc.save_to(&mut saida).unwrap();
    (saida, formulario)
}

fn desenho(linhas: &[&str]) -> Vec<u8> {
    let mut texto = String::new();
    for (i, linha) in linhas.iter().enumerate() {
        texto.push_str(&format!("BT /F1 12 Tf 1 0 0 1 50 {} Tm <{}> Tj ET\n", 700 - i * 20, codificar(LETRAS, linha)));
    }
    texto.into_bytes()
}

#[test]
fn le_formulario_com_fonte_composta() {
    let (original, formulario) = documento(&["Prova 1", "Resposta: c"]);
    let anterior = Document::load_mem(&original).unwrap();
    let mut incremental = IncrementalDocument::create_from(original, anterior);
    let mut novo = incremental.get_prev_documents().get_object(formulario).unwrap().clone();
    if let Object::Stream(fluxo) = &mut novo {
        fluxo.set_plain_content(desenho(&["Prova 1", "Resposta: a"]));
    }
    incremental.new_document.objects.insert(formulario, novo);
    let mut arquivo = Vec::new();
    incremental.save_to(&mut arquivo).unwrap();

    let laudo = laudo_de("formulario.pdf", &arquivo);
    assert_eq!(valores(&laudo, "Versões do PDF", "Versão 1 → 2: Texto que saiu"), ["Resposta: c"]);
    assert_eq!(valores(&laudo, "Versões do PDF", "Versão 1 → 2: Texto que entrou"), ["Resposta: a"]);
}

/// Uma página com uma fonte simples que troca o desenho de alguns códigos.
#[test]
fn le_codificacao_com_diferencas() {
    let mut doc = Document::with_version("1.7");
    let arvore = doc.new_object_id();
    let fonte = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
        "Encoding" => dictionary! {
            "Type" => "Encoding", "BaseEncoding" => "WinAnsiEncoding",
            "Differences" => vec![1.into(), "G".into(), "a".into(), "b".into()],
        },
    });
    // Os códigos 1, 2 e 3 valem G, a e b.
    let conteudo = doc.add_object(Stream::new(dictionary! {}, b"BT /F1 12 Tf 50 700 Td <010203> Tj ET".to_vec()));
    let pagina = doc.add_object(dictionary! {
        "Type" => "Page", "Parent" => arvore, "Contents" => conteudo,
        "Resources" => dictionary! { "Font" => dictionary! { "F1" => fonte } },
    });
    doc.objects.insert(arvore, dictionary! { "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1 }.into());
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => arvore });
    doc.trailer.set("Root", catalogo);
    let mut original = Vec::new();
    doc.save_to(&mut original).unwrap();

    let anterior = Document::load_mem(&original).unwrap();
    let mut incremental = IncrementalDocument::create_from(original, anterior);
    let novo = Stream::new(dictionary! {}, b"BT /F1 12 Tf 50 700 Td <0302> Tj ET".to_vec());
    incremental.new_document.objects.insert(conteudo, novo.into());
    let mut arquivo = Vec::new();
    incremental.save_to(&mut arquivo).unwrap();

    let laudo = laudo_de("diferencas.pdf", &arquivo);
    assert_eq!(valores(&laudo, "Versões do PDF", "Versão 1 → 2: Texto que saiu"), ["Gab"]);
    assert_eq!(valores(&laudo, "Versões do PDF", "Versão 1 → 2: Texto que entrou"), ["ba"]);
}
