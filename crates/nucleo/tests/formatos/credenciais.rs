//! C2PA assinado no próprio teste, com um certificado criado na hora.

use std::io::Cursor;

use c2pa::assertions::DataHash;
use c2pa::{Builder, Context, EphemeralSigner, HashRange, Signer};
use lopdf::dictionary;
use nucleo::{Certeza, Laudo};
use serde_json::json;

use crate::comum::{alertas, falhas, laudo_de, metadados, valores};
use crate::imagens::jpeg;

fn assinar() -> Vec<u8> {
    let definicao = json!({
        "claim_generator_info": [{ "name": "Teste", "version": "1.0" }],
        "title": "foto de teste",
        "assertions": [{ "label": "c2pa.actions", "data": { "actions": [{
            "action": "c2pa.created",
            "digitalSourceType": "http://cv.iptc.org/newscodes/digitalsourcetype/digitalCapture"
        }] } }]
    });
    let mut construtor = Builder::from_context(Context::new()).with_definition(definicao).unwrap();
    let assinante = EphemeralSigner::new("assinante.teste").unwrap();
    let mut saida = Cursor::new(Vec::new());
    construtor.sign(&assinante, "image/jpeg", &mut Cursor::new(jpeg()), &mut saida).unwrap();
    saida.into_inner()
}

fn c2pa(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "C2PA", campo)
}

#[test]
fn assinatura_valida_de_emissor_desconhecido() {
    let laudo = laudo_de("assinada.jpg", &assinar());
    assert!(falhas(&laudo, "C2PA").is_empty(), "{:?}", laudo.falhas);
    assert_eq!(c2pa(&laudo, "Credenciais de conteúdo (C2PA)"), ["Presentes"]);
    assert_eq!(
        c2pa(&laudo, "Assinatura C2PA"),
        ["A assinatura confere com o conteúdo, mas o emissor do certificado não é reconhecido: não se sabe quem assinou de fato"]
    );
    assert_eq!(c2pa(&laudo, "Programa que gerou as credenciais"), ["Teste 1.0"]);
    assert_eq!(c2pa(&laudo, "Assinado por (nome no certificado)"), ["assinante.teste"]);
    assert_eq!(c2pa(&laudo, "Ação declarada"), ["c2pa.created"]);
    assert!(!alertas(&laudo).contains(&"As credenciais de conteúdo não conferem"));
    let texto = format!("{:?}", metadados(&laudo, "C2PA")).to_lowercase();
    assert!(!texto.contains("autêntic"), "{texto}");
    let certeza = |campo: &str| metadados(&laudo, "C2PA").iter().find(|d| d.campo == campo).unwrap().certeza;
    assert_eq!((certeza("Assinatura C2PA"), certeza("Ação declarada")), (Certeza::Fato, Certeza::Indicio));
}

#[test]
fn conteudo_alterado_depois_de_assinado() {
    let mut alterada = assinar();
    // O último byte da imagem comprimida, antes do marcador de fim.
    let posicao = alterada.len() - 3;
    alterada[posicao] ^= 0x01;
    let laudo = laudo_de("alterada.jpg", &alterada);
    assert_eq!(c2pa(&laudo, "Assinatura C2PA"), ["A assinatura NÃO confere"]);
    assert_eq!(c2pa(&laudo, "Problema encontrado"), ["o conteúdo não é o que foi assinado (hash diferente)"]);
    assert!(alertas(&laudo).contains(&"As credenciais de conteúdo não conferem"), "{:?}", laudo.alertas);
}

#[test]
fn sem_credenciais_nao_ha_secao_nem_falha() {
    let laudo = laudo_de("comum.jpg", &jpeg());
    assert!(metadados(&laudo, "C2PA").is_empty() && falhas(&laudo, "C2PA").is_empty());
}

#[test]
fn credenciais_cortadas_geram_falha() {
    let mut cortada = assinar();
    cortada.truncate(cortada.len() / 2);
    let laudo = laudo_de("cortada.jpg", &cortada);
    assert_eq!(falhas(&laudo, "C2PA"), ["o arquivo tem sinais de credenciais C2PA, mas elas estão quebradas e não puderam ser conferidas"]);
}

/// Um PDF assinado na hora: o manifesto vai num anexo, e o hash dos dados cobre tudo o que
/// não é o próprio manifesto.
fn pdf_assinado() -> Vec<u8> {
    let definicao = json!({ "claim_generator_info": [{ "name": "Teste", "version": "1.0" }], "title": "documento de teste",
        "assertions": [{ "label": "c2pa.actions", "data": { "actions": [{ "action": "c2pa.created",
            "digitalSourceType": "http://cv.iptc.org/newscodes/digitalsourcetype/digitalCreation" }] } }] });
    let assinante = EphemeralSigner::new("assinante.teste").unwrap();
    let mut construtor = Builder::from_context(Context::new()).with_definition(definicao).unwrap();
    let vaga = construtor.data_hashed_placeholder(Signer::reserve_size(&assinante), "application/c2pa").unwrap();

    let mut doc = lopdf::Document::with_version("1.7");
    let anexo = doc.add_object(lopdf::Stream::new(dictionary! { "Type" => "EmbeddedFile" }, vaga.clone()).with_compression(false));
    let especificacao = doc.add_object(dictionary! {
        "Type" => "Filespec", "AFRelationship" => "C2PA_Manifest",
        "F" => lopdf::Object::string_literal("manifesto.c2pa"), "EF" => dictionary! { "F" => anexo },
    });
    let paginas = doc.add_object(dictionary! { "Type" => "Pages", "Kids" => Vec::<lopdf::Object>::new(), "Count" => 0 });
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => paginas, "AF" => vec![especificacao.into()] });
    doc.trailer.set("Root", catalogo);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes).unwrap();

    let inicio = bytes.windows(vaga.len()).position(|j| j == vaga).unwrap();
    let mut hash = DataHash::new("manifesto", "sha256");
    hash.add_exclusion(HashRange::new(inicio as u64, vaga.len() as u64));
    hash.gen_hash_from_stream(&mut Cursor::new(&bytes)).unwrap();
    let manifesto = construtor.sign_data_hashed_embeddable(&assinante, &hash, "application/c2pa").unwrap();
    assert_eq!(manifesto.len(), vaga.len());
    bytes[inicio..inicio + manifesto.len()].copy_from_slice(&manifesto);
    bytes
}

#[test]
fn pdf_com_credenciais_e_conferido() {
    let assinado = pdf_assinado();
    let laudo = laudo_de("assinado.pdf", &assinado);
    assert!(falhas(&laudo, "C2PA").is_empty() && falhas(&laudo, "PDF").iter().all(|f| !f.contains("C2PA")), "{:?}", laudo.falhas);
    assert!(
        c2pa(&laudo, "Assinatura C2PA").first().is_some_and(|a| a.starts_with("A assinatura confere com o conteúdo")),
        "{:?} {:?}",
        laudo.falhas,
        metadados(&laudo, "C2PA")
    );
    assert_eq!(c2pa(&laudo, "Assinado por (nome no certificado)"), ["assinante.teste"]);
    // O manifesto é um anexo da norma, e o título declarado fica no app.
    assert!(!alertas(&laudo).contains(&"O PDF traz arquivos anexados"), "{:?}", laudo.alertas);
    assert!(!laudo.para_fora().para_json().unwrap().contains("documento de teste"));

    // Acrescentar uma gravação ao fim muda o que foi assinado.
    let mut alterado = assinado;
    alterado.extend_from_slice(b"\n% acrescentado depois\n");
    let laudo = laudo_de("alterado.pdf", &alterado);
    assert_eq!(c2pa(&laudo, "Assinatura C2PA"), ["A assinatura NÃO confere"], "{:?}", laudo.falhas);
    assert!(alertas(&laudo).contains(&"As credenciais de conteúdo não conferem"), "{:?}", laudo.alertas);
}
