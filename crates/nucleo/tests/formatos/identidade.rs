//! Dois PDFs da mesma geração têm os mesmos sinais; um de outra, não.

use lopdf::{Document, Object, Stream, StringFormat, dictionary};
use nucleo::Laudo;

use crate::comum::{laudo_de, metadados, valores};

fn pdf(prefixo: &str, programa_da_fonte: &[u8], ids: [u8; 2]) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let arvore = doc.new_object_id();
    let arquivo = doc.add_object(Stream::new(dictionary! {}, programa_da_fonte.to_vec()));
    let descritor = doc.add_object(dictionary! { "Type" => "FontDescriptor", "FontFile2" => arquivo });
    let nome = format!("{prefixo}+Calibri");
    doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "TrueType", "BaseFont" => Object::Name(nome.into_bytes()),
        "FontDescriptor" => descritor,
    });
    let pagina = doc.add_object(dictionary! { "Type" => "Page", "Parent" => arvore });
    doc.objects.insert(arvore, dictionary! { "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1 }.into());
    let historico = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="r"><rdf:Description xmlns:xmpMM="m" xmlns:stEvt="e">
        <xmpMM:History><rdf:Seq><rdf:li stEvt:action="created" stEvt:when="2024-03-05T14:07:09-03:00" stEvt:softwareAgent="InDesign"/>
        <rdf:li><stEvt:action>saved</stEvt:action><stEvt:softwareAgent>Acrobat</stEvt:softwareAgent></rdf:li></rdf:Seq></xmpMM:History>
        </rdf:Description></rdf:RDF></x:xmpmeta>"#;
    let xmp = doc.add_object(Stream::new(dictionary! { "Type" => "Metadata" }, historico.into()));
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => arvore, "Metadata" => xmp });
    doc.trailer.set("Root", catalogo);
    let id = |b: u8| Object::String(vec![b; 16], StringFormat::Hexadecimal);
    doc.trailer.set("ID", vec![id(ids[0]), id(ids[1])]);
    let mut saida = Vec::new();
    doc.save_to(&mut saida).unwrap();
    saida
}

fn identidade(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "Identidade do gerador", campo)
}

#[test]
fn fontes_ids_e_historico() {
    let a = laudo_de("a.pdf", &pdf("ABCDEF", b"desenho das letras", [1, 1]));
    let b = laudo_de("b.pdf", &pdf("QWERTY", b"desenho das letras", [1, 2]));
    let c = laudo_de("c.pdf", &pdf("ABCDEF", b"outro desenho", [9, 9]));
    let resumo = |l: &Laudo| identidade(l, "Resumo do conjunto de fontes");
    assert_eq!(resumo(&a), resumo(&b), "o prefixo do subconjunto não conta");
    assert_ne!(resumo(&a), resumo(&c));
    assert_eq!(identidade(&a, "Fontes usadas"), ["1"]);
    assert_eq!(identidade(&a, "Fontes embutidas"), ["1"]);
    assert!(identidade(&a, "Lista das fontes")[0].starts_with("Calibri, subconjunto ABCDEF, programa "));
    assert_eq!(identidade(&a, "Identificador do documento (/ID)"), ["01".repeat(16)]);
    assert!(identidade(&a, "Sobre o /ID").is_empty());
    assert_eq!(identidade(&b, "Sobre o /ID").len(), 1);
    assert_eq!(identidade(&a, "Histórico de edição declarado"), ["2 eventos"]);
    assert_eq!(identidade(&a, "O que o histórico diz"), ["2024-03-05T14:07:09-03:00 · created · InDesign\nsaved · Acrobat"]);
    assert!(a.alertas.is_empty(), "{:?}", a.alertas);
    let fora = a.para_fora().para_json().unwrap();
    assert!(!fora.contains("Calibri") && !fora.contains("InDesign"), "{fora}");

    let vazio = laudo_de("limpo.pdf", b"%PDF-1.7\n1 0 obj\n<< >>\nendobj\n");
    assert!(metadados(&vazio, "Identidade do gerador").is_empty());
}
