//! Arquivos montados para prender a análise: o trabalho repetido sai de uma conta só, o
//! que passa dos tetos vira falha, e o que identifica o arquivo sempre sai.

use std::time::{Duration, Instant};

use lopdf::{Stream, dictionary};
use nucleo::Laudo;

use crate::comum::{alertas, falhas, laudo_de};
use crate::pdf::{bytes, documento};

/// PDF de `paginas` páginas sobre o mesmo fluxo de `linhas` linhas de texto invisível.
fn repetido(paginas: i64, linhas: usize) -> Vec<u8> {
    let (mut doc, _) = documento(paginas);
    let conteudo = "BT /F1 12 Tf 3 Tr 10 100 Td (linha invisivel repetida) Tj ET\n".repeat(linhas);
    let fluxo = doc.add_object(Stream::new(dictionary! {}, conteudo.into_bytes()));
    let fonte = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
    let paginas: Vec<_> = doc.page_iter().collect();
    for pagina in paginas {
        let dicionario = doc.get_object_mut(pagina).unwrap().as_dict_mut().unwrap();
        dicionario.set("Contents", fluxo);
        // Cada página com o seu dicionário de recursos, igual ao das outras.
        dicionario.set("Resources", dictionary! { "Font" => dictionary! { "F1" => fonte } });
    }
    bytes(doc)
}

fn hashes(laudo: &Laudo) -> bool {
    laudo.secoes.iter().flat_map(|s| &s.dados).any(|d| d.campo == "SHA-256")
}

#[test]
fn paginas_iguais_sao_interpretadas_uma_vez() {
    // Sem reaproveitar, o teto de operações acabaria antes da décima página. A página não é
    // maior que isto para a compilação sem otimização caber no orçamento de tempo.
    let arquivo = repetido(60, 6_000);
    let inicio = Instant::now();
    let laudo = laudo_de("r.pdf", &arquivo);
    assert!(falhas(&laudo, "conteúdo escondido").is_empty(), "{:?}", laudo.falhas);
    assert!(falhas(&laudo, "caracteres ocultos").is_empty(), "{:?}", laudo.falhas);
    // Sessenta vezes o que uma página sozinha tem.
    let trechos = |laudo: &Laudo| -> usize {
        let dado = laudo.secoes.iter().flat_map(|s| &s.dados).find(|d| d.campo == "Texto invisível").unwrap();
        dado.valor.to_string().split_once(" trechos").unwrap().0.parse().unwrap()
    };
    assert_eq!(trechos(&laudo), 60 * trechos(&laudo_de("um.pdf", &repetido(1, 6_000))), "{:?}", alertas(&laudo));
    assert!(hashes(&laudo));
    // Folga para a compilação sem otimização; em release são poucos segundos.
    assert!(inicio.elapsed() < Duration::from_secs(90), "{:?}", inicio.elapsed());
}

#[test]
fn aninhamento_absurdo_nao_vai_para_o_exiftool() {
    let fundo = format!("%PDF-1.7\n1 0 obj << /Type /Catalog /X {}{} >> endobj\n%%EOF\n", "[".repeat(6_000), "]".repeat(6_000));
    let inicio = Instant::now();
    let laudo = laudo_de("f.pdf", fundo.as_bytes());
    let motivos = falhas(&laudo, "ExifTool");
    assert!(motivos.len() == 1 && motivos[0].contains("aninhadas"), "{motivos:?}");
    assert!(hashes(&laudo));
    assert!(inicio.elapsed() < Duration::from_secs(20), "{:?}", inicio.elapsed());
}
