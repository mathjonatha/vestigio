//! Um PDF para cada jeito de esconder conteúdo, e os limpos que não acusam nada.

use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary, text_string};
use nucleo::Laudo;

use crate::comum::{alertas, laudo_de, metadados, valores};

const ALERTA: &str = "Há conteúdo no PDF que não aparece na página";

/// Uma página de 600×800 com o conteúdo dado; `mexer` acrescenta camadas, imagens etc.
fn pdf(conteudo: &str, mexer: impl FnOnce(&mut Document, ObjectId, &mut Dictionary)) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let arvore = doc.new_object_id();
    let fonte =
        doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding" });
    let conteudo = doc.add_object(Stream::new(dictionary! {}, conteudo.into()));
    let pagina = doc.new_object_id();
    let mut recursos = dictionary! { "Font" => dictionary! { "F1" => fonte } };
    mexer(&mut doc, pagina, &mut recursos);
    let mut dicionario = dictionary! {
        "Type" => "Page", "Parent" => arvore, "Contents" => conteudo, "Resources" => recursos,
        "MediaBox" => vec![0.into(), 0.into(), 600.into(), 800.into()],
    };
    if let Ok(Object::Dictionary(extra)) = doc.get_object(pagina) {
        dicionario.extend(extra);
    }
    doc.objects.insert(pagina, dicionario.into());
    doc.objects.insert(arvore, dictionary! { "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1 }.into());
    let catalogo = match doc.trailer.get(b"Root").and_then(Object::as_reference) {
        Ok(id) => id,
        Err(_) => doc.add_object(dictionary! {}),
    };
    let d = doc.get_dictionary_mut(catalogo).unwrap();
    d.set("Type", "Catalog");
    d.set("Pages", arvore);
    doc.trailer.set("Root", catalogo);
    let mut saida = Vec::new();
    doc.save_to(&mut saida).unwrap();
    saida
}

fn texto(y: i32, frase: &str, antes: &str) -> String {
    format!("BT /F1 12 Tf {antes} 50 {y} Td ({frase}) Tj ET\n")
}

fn oculto(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "Conteúdo escondido", campo)
}

fn conferir(nome: &str, conteudo: &str, jeito: &str, frase: &str) {
    let laudo = laudo_de(nome, &pdf(conteudo, |_, _, _| {}));
    assert_eq!(oculto(&laudo, jeito), ["1 trecho, página(s) 1"], "{nome}: {:?}", metadados(&laudo, "Conteúdo escondido"));
    assert_eq!(oculto(&laudo, &format!("{jeito}: o que diz")), [frase], "{nome}");
    assert_eq!(alertas(&laudo), [ALERTA], "{nome}");
    assert!(!laudo.para_fora().para_json().unwrap().contains(frase), "{nome}");
}

#[test]
fn cada_jeito_de_esconder() {
    let visivel = texto(700, "Enunciado", "");
    for (nome, extra, jeito) in [
        ("tr3.pdf", texto(650, "Gabarito B", "3 Tr"), "Texto invisível"),
        ("fora.pdf", texto(-300, "Gabarito B", ""), "Texto fora da página"),
        ("minusculo.pdf", "BT /F1 0.4 Tf 50 650 Td (Gabarito B) Tj ET\n".to_owned(), "Texto pequeno demais para ler"),
        ("branco.pdf", format!("1 g\n{}0 g\n", texto(650, "Gabarito B", "")), "Texto da mesma cor do fundo"),
        ("tarja.pdf", format!("{}0 g 40 640 300 30 re f\n", texto(650, "Gabarito B", "")), "Texto coberto por uma forma ou imagem"),
    ] {
        conferir(nome, &format!("{visivel}{extra}"), jeito, "Gabarito B");
    }
}

#[test]
fn camada_desligada_e_anotacao_escondida() {
    let conteudo = format!("{}/OC /Segredo BDC\n{}EMC\n", texto(700, "Enunciado", ""), texto(650, "Gabarito C", ""));
    let arquivo = pdf(&conteudo, |doc, pagina, recursos| {
        let camada = doc.add_object(dictionary! { "Type" => "OCG", "Name" => text_string("Respostas") });
        recursos.set("Properties", dictionary! { "Segredo" => camada });
        let catalogo = doc.add_object(dictionary! {
            "OCProperties" => dictionary! { "OCGs" => vec![camada.into()], "D" => dictionary! { "OFF" => vec![camada.into()] } },
        });
        doc.trailer.set("Root", catalogo);
        let anotacao = doc.add_object(dictionary! {
            "Type" => "Annot", "Subtype" => "FreeText", "F" => 2, "Contents" => text_string("cópia do fiscal 7"),
        });
        let tarja = doc.add_object(dictionary! { "Type" => "Annot", "Subtype" => "Redact" });
        doc.objects.insert(pagina, dictionary! { "Annots" => vec![anotacao.into(), tarja.into()] }.into());
    });
    let laudo = laudo_de("camada.pdf", &arquivo);
    assert_eq!(oculto(&laudo, "Texto em camada desligada: o que diz"), ["Gabarito C"]);
    assert_eq!(oculto(&laudo, "Anotação escondida: o que diz"), ["cópia do fiscal 7"]);
    assert_eq!(oculto(&laudo, "Tarja não aplicada"), ["1 marca de tarja sem aplicar"]);
    assert_eq!(alertas(&laudo), [ALERTA]);
}

#[test]
fn documento_digitalizado_com_ocr_nao_alarma() {
    let conteudo = format!("q 600 0 0 800 0 0 cm /Im0 Do Q\n{}", texto(650, "palavra reconhecida", "3 Tr"));
    let arquivo = pdf(&conteudo, |doc, _, recursos| {
        let imagem =
            doc.add_object(Stream::new(dictionary! { "Type" => "XObject", "Subtype" => "Image", "Width" => 1, "Height" => 1 }, vec![0]));
        recursos.set("XObject", dictionary! { "Im0" => imagem });
    });
    let laudo = laudo_de("digitalizado.pdf", &arquivo);
    assert_eq!(oculto(&laudo, "Texto de reconhecimento (OCR)"), ["1 trecho, página(s) 1"]);
    assert!(oculto(&laudo, "Texto invisível").is_empty());
    assert!(laudo.alertas.is_empty(), "{:?}", laudo.alertas);
}

/// Texto branco sobre faixa escura, caixa pintada antes do texto, destaque transparente e
/// contorno: nada disso esconde.
#[test]
fn layout_comum_nao_acusa_nada() {
    let conteudo = format!(
        "{}0 0 0.4 rg 40 640 300 30 re f\n1 g {}0 g\n0.9 g 40 590 300 30 re f 0 g {}{}/Marca gs 1 1 0 rg 40 540 300 30 re f\n",
        texto(700, "Enunciado", ""),
        texto(650, "Título em branco", ""),
        texto(600, "Caixa de resposta", ""),
        texto(550, "Trecho destacado", ""),
    );
    // Texto em branco escrito de lado sobre uma faixa vertical escura, como numa lombada.
    let conteudo =
        format!("{conteudo}/Lixo gs 0 0 0.4 rg 560 100 30 300 re f 1 g BT /F1 12 Tf 0 1 -1 0 580 110 Tm (Lombada da revista) Tj ET 0 g\n");
    // Numa tinta especial, 1 é a tinta cheia: não é branco. E uma letra só sob um desenho é
    // rótulo de figura.
    let conteudo =
        format!("{conteudo}/Tinta cs 1 scn {}0 g {}0 g 40 440 20 30 re f\n", texto(500, "Tinta especial", ""), texto(450, "s", ""));
    let arquivo = pdf(&conteudo, |doc, _, recursos| {
        let tinta = vec!["Separation".into(), "Preto".into(), "DeviceGray".into(), Object::Null];
        recursos.set("ColorSpace", dictionary! { "Tinta" => tinta });
        let estado = doc.add_object(dictionary! { "Type" => "ExtGState", "BM" => "Multiply" });
        recursos.set("ExtGState", dictionary! { "Marca" => estado });
    });
    let laudo = laudo_de("limpo.pdf", &arquivo);
    assert!(metadados(&laudo, "Conteúdo escondido").is_empty(), "{:?}", metadados(&laudo, "Conteúdo escondido"));
    assert!(laudo.alertas.is_empty(), "{:?}", laudo.alertas);
}

/// O que um documento de gráfica tem de "escondido" e ninguém estranharia.
#[test]
fn marcas_de_impressao_letras_soltas_e_rotulos_nao_alertam() {
    let visivel = texto(700, "Capa do simulado anual", "");
    let tarja = |y: i32| format!("0 g 40 {} 400 30 re f\n", y - 10);
    let conteudo = [
        visivel,
        texto(-300, "apostila_modelo.indd 1 05/03/2024 14:07:09", ""),
        texto(650, "C C C C", ""),
        tarja(650),
        texto(600, "4 5 8 9", ""),
        tarja(600),
        texto(550, "RASCUNHO", ""),
        tarja(550),
        texto(500, "Simulado anual", ""),
        tarja(500),
    ]
    .concat();
    let laudo = laudo_de("grafica.pdf", &pdf(&conteudo, |_, _, _| {}));
    assert!(laudo.alertas.is_empty(), "{:?} {:?}", laudo.alertas, metadados(&laudo, "Conteúdo escondido"));
    assert_eq!(oculto(&laudo, "Marcas de impressão"), ["apostila_modelo.indd, 05/03/2024 14:07, 1 página"]);
    let motivos = metadados(&laudo, "Conteúdo escondido").iter().filter(|d| d.campo.ends_with("por que não há alerta")).count();
    assert!(motivos >= 3, "{:?}", metadados(&laudo, "Conteúdo escondido"));
}

#[test]
fn frase_numero_comprido_e_resposta_escondidos_continuam_alertando() {
    for frase in ["Gabarito B", "<Ajustar título do eixo vertical>", "123.456.789-00", "a resposta correta é a alternativa d"] {
        let conteudo = format!("{}{}0 g 40 640 400 30 re f\n", texto(700, "Enunciado", ""), texto(650, frase, ""));
        let laudo = laudo_de("t.pdf", &pdf(&conteudo, |_, _, _| {}));
        assert_eq!(alertas(&laudo), [ALERTA], "{frase}");
    }
    // Uma linha de estranhar no meio de muitas desculpáveis ainda alerta e aparece.
    let soltas: String = (0..40).map(|i| texto(-100 - 20 * i, "4 5", "")).collect();
    let conteudo = format!("{}{soltas}{}", texto(700, "Enunciado", ""), texto(-2000, "lista dos aprovados antes do resultado", ""));
    let laudo = laudo_de("u.pdf", &pdf(&conteudo, |_, _, _| {}));
    assert_eq!(alertas(&laudo), [ALERTA]);
    assert!(oculto(&laudo, "Texto fora da página: o que diz")[0].contains("lista dos aprovados"));
}

#[test]
fn titulo_visivel_em_outra_parte_data_de_impressao_e_estado_de_revisao_nao_alertam() {
    // Na mesma página o título aparece com as letras afastadas, e escondido sem afastar.
    let conteudo = format!(
        "{}{}0 g 40 640 400 30 re f\n{}",
        texto(700, "C a d e r n o   d e   p r o v a s   a z u l", ""),
        texto(650, "Caderno de provas azul", ""),
        texto(-300, "06/04/2025   12:30:17", ""),
    );
    let arquivo = pdf(&conteudo, |doc, pagina, _| {
        let estado = doc.add_object(dictionary! {
            "Type" => "Annot", "Subtype" => "Text", "F" => 30, "State" => text_string("Rejected"),
            "Contents" => text_string("Rejected definida por revisora"),
        });
        doc.objects.insert(pagina, dictionary! { "Annots" => vec![estado.into()] }.into());
    });
    let laudo = laudo_de("v.pdf", &arquivo);
    assert!(laudo.alertas.is_empty(), "{:?} {:?}", laudo.alertas, metadados(&laudo, "Conteúdo escondido"));
    assert_eq!(oculto(&laudo, "Marcas de impressão"), ["06/04/2025 12:30, 1 página"]);
    assert_eq!(oculto(&laudo, "Estado de revisão anotado"), ["Rejected definida por revisora"]);
    assert!(!laudo.para_fora().para_json().unwrap().contains("revisora"));
}

/// Uma imagem que cobre a página inteira, ou quase.
const PAGINA_INTEIRA: &str = "q 612 0 0 792 0 0 cm BI /W 1 /H 1 /BPC 8 /CS /G ID x EI Q\n";

#[test]
fn texto_sob_a_imagem_da_pagina_e_reconhecimento_e_algo_menor_por_cima_alerta() {
    let pagina = |extra: &str| {
        let frase = "o gabarito oficial deste caderno de prova fica com o fiscal";
        let conteudo = format!("{}{PAGINA_INTEIRA}{extra}", texto(650, frase, ""));
        laudo_de("d.pdf", &pdf(&conteudo, |_, _, _| {}))
    };
    let digitalizada = pagina("");
    assert!(digitalizada.alertas.is_empty(), "{:?}", metadados(&digitalizada, "Conteúdo escondido"));
    assert!(oculto(&digitalizada, "Texto de reconhecimento (OCR): o que diz")[0].contains("fiscal"));
    // Com uma tarja menor sobre o mesmo texto, além da imagem, é outra coisa.
    let conteudo = format!("{}0 g 40 640 400 30 re f\n{PAGINA_INTEIRA}", texto(650, "nota do candidato sete", ""));
    assert_eq!(alertas(&laudo_de("t.pdf", &pdf(&conteudo, |_, _, _| {}))), [ALERTA]);
}

#[test]
fn codigo_de_composicao_repetido_em_todas_as_paginas_nao_alerta() {
    let (mut doc, _) = crate::pdf::documento(5);
    let fonte = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
    let paginas: Vec<_> = doc.page_iter().collect();
    for (i, pagina) in paginas.iter().enumerate() {
        let conteudo = format!(
            "{}{}",
            texto(700, "Enunciado", ""),
            texto(
                -300,
                &format!("P1: KNP composer {} {} {i}, 2006 1{i}:3{i}", 9 * i * i, ["June", "July", "December", "March", "May"][i]),
                ""
            )
        );
        let fluxo = doc.add_object(lopdf::Stream::new(dictionary! {}, conteudo.into_bytes()));
        let dicionario = doc.get_object_mut(*pagina).unwrap().as_dict_mut().unwrap();
        dicionario.set("MediaBox", vec![0.into(), 0.into(), 612.into(), 792.into()]);
        dicionario.set("Contents", fluxo);
        dicionario.set("Resources", dictionary! { "Font" => dictionary! { "F1" => fonte } });
    }
    let laudo = laudo_de("c.pdf", &crate::pdf::bytes(doc));
    assert!(laudo.alertas.is_empty(), "{:?}", metadados(&laudo, "Conteúdo escondido"));
    let marcas = oculto(&laudo, "Marcas de impressão");
    assert!(marcas.len() == 1 && marcas[0].ends_with("5 páginas"), "{marcas:?}");
}

#[test]
fn lixo_de_fonte_sem_mapa_e_entrada_de_indice_nao_alertam() {
    let visivel = texto(700, "Enunciado", "");
    let lixo = format!(
        "{visivel}{}{}{}",
        texto(-300, "81115555", ""),
        texto(-320, "0'8 ';, 8 / '''555", ""),
        texto(-340, "F51'F55 GML@=JF!GD?=J8>AF9D$", "")
    );
    let indice = format!("{visivel}{}", texto(650, "Index 453", "3 Tr"));
    for (nome, conteudo) in [("lixo.pdf", lixo), ("indice.pdf", indice)] {
        let laudo = laudo_de(nome, &pdf(&conteudo, |_, _, _| {}));
        assert!(laudo.alertas.is_empty(), "{nome}: {:?}", metadados(&laudo, "Conteúdo escondido"));
        assert!(!metadados(&laudo, "Conteúdo escondido").is_empty(), "{nome}");
    }
    // Com uma frase que se lê no meio, continua a alertar.
    let conteudo = format!("{visivel}{}{}", texto(-300, "F51'F55 GML@=JF", ""), texto(-320, "senha do cofre da sala", ""));
    assert_eq!(alertas(&laudo_de("m.pdf", &pdf(&conteudo, |_, _, _| {}))), [ALERTA]);
}

/// Cinco páginas: as de `cobertas` têm o texto sob uma imagem da página inteira; as
/// outras, texto comum à vista.
fn com_paginas_cobertas(cobertas: &[usize]) -> Laudo {
    let (mut doc, _) = crate::pdf::documento(5);
    let fonte = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
    let paginas: Vec<_> = doc.page_iter().collect();
    for (i, pagina) in paginas.iter().enumerate() {
        let conteudo = if cobertas.contains(&i) {
            format!("{}{PAGINA_INTEIRA}", texto(650, &format!("a lista reservada da pagina numero {i}"), ""))
        } else {
            texto(700, &format!("um paragrafo comum que se le na pagina {i}"), "")
        };
        let fluxo = doc.add_object(lopdf::Stream::new(dictionary! {}, conteudo.into_bytes()));
        let dicionario = doc.get_object_mut(*pagina).unwrap().as_dict_mut().unwrap();
        dicionario.set("MediaBox", vec![0.into(), 0.into(), 612.into(), 792.into()]);
        dicionario.set("Contents", fluxo);
        dicionario.set("Resources", dictionary! { "Font" => dictionary! { "F1" => fonte } });
    }
    laudo_de("c.pdf", &crate::pdf::bytes(doc))
}

#[test]
fn pagina_isolada_sob_imagem_alerta_e_documento_digitalizado_nao() {
    // Uma página coberta num documento de texto comum: esconderam-na.
    let isolada = com_paginas_cobertas(&[2]);
    assert_eq!(alertas(&isolada), [ALERTA]);
    assert!(oculto(&isolada, "Texto coberto por uma forma ou imagem: o que diz")[0].contains("lista reservada"));
    // Todas, ou quase todas, cobertas: é digitalização, mesmo com uma folha nativa no meio.
    for cobertas in [&[0, 1, 2, 3, 4][..], &[0, 1, 3, 4]] {
        let laudo = com_paginas_cobertas(cobertas);
        assert!(laudo.alertas.is_empty(), "{cobertas:?}: {:?}", metadados(&laudo, "Conteúdo escondido"));
        assert!(oculto(&laudo, "Texto de reconhecimento (OCR): o que diz")[0].contains("lista reservada"));
    }
}

#[test]
fn titulo_sob_a_arte_da_capa_com_figura_menor_nao_alerta() {
    let logo = "q 300 0 0 100 20 620 cm BI /W 1 /H 1 /BPC 8 /CS /G ID x EI Q\n";
    let conteudo = format!("{}{PAGINA_INTEIRA}{logo}{}", texto(650, "Caderno azul", ""), texto(700, "um paragrafo comum que se le", ""));
    let laudo = laudo_de("capa.pdf", &pdf(&conteudo, |_, _, _| {}));
    assert!(laudo.alertas.is_empty(), "{:?}", metadados(&laudo, "Conteúdo escondido"));
}

#[test]
fn titulo_curto_de_capa_nao_alerta_e_frase_sob_a_mesma_arte_alerta() {
    // O fundo da arte e a imagem, do tamanho da página, e uma faixa branca sobre o título.
    let fundo = "0.2 0.6 1 rg 0 0 612 792 re f\n";
    let faixa = "1 1 1 rg 40 630 380 80 re f 0 g\n";
    let capa = |titulo: &str| {
        let conteudo =
            format!("{}{fundo}{PAGINA_INTEIRA}{faixa}{}", texto(650, titulo, ""), texto(750, "um paragrafo comum que se le", ""));
        laudo_de("capa.pdf", &pdf(&conteudo, |_, _, _| {}))
    };
    let curto = capa("5o CADERNO azul");
    assert!(curto.alertas.is_empty(), "{:?}", metadados(&curto, "Conteúdo escondido"));
    let frase = capa("a senha do cofre da sala dois fica na gaveta");
    assert_eq!(alertas(&frase), [ALERTA]);
}
