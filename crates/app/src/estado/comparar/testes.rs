use std::time::{Duration, Instant};

use comparacao::Camada;

use super::*;
use crate::estado::Item;
use crate::servicos::{Analise, Resultado};

/// A extração no próprio processo: os arquivos são do teste.
pub(crate) fn no_processo() -> Extrair {
    Arc::new(|caminho, _| {
        let ficha = nucleo::extrair_impressao(caminho).map_err(|e| e.to_string())?;
        let figura = nucleo::figura_do_arquivo(caminho, 360).ok();
        Ok((ficha, figura))
    })
}

fn estado_com(arquivos: &[(&str, &[u8])], pasta: &std::path::Path) -> Estado {
    let mut e = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise".into())));
    e.ligar_comparacao(no_processo());
    for (nome, bytes) in arquivos {
        let caminho = pasta.join(nome);
        std::fs::write(&caminho, bytes).unwrap();
        let laudo = nucleo::analisar(&caminho).unwrap();
        let resultado = Resultado { json: String::new(), laudo, salvo_em: None };
        e.itens.push(Item::novo(caminho, Situacao::Pronto(Box::new(resultado))));
    }
    e.selecionado = Some(0);
    e
}

fn esperar(e: &mut Estado) {
    let inicio = Instant::now();
    while (e.comparar.andando || e.comparar.exportando) && inicio.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(5));
        e.receber_comparacao();
    }
}

#[test]
fn compara_mostra_o_que_difere_e_exporta() {
    let pasta = tempfile::tempdir().unwrap();
    let mut e = estado_com(
        &[("a.txt", b"um texto igual\nfim"), ("b.txt", b"um texto igual\noutro fim"), ("c.txt", b"um texto igual\nfim")],
        pasta.path(),
    );
    e.abrir_comparacao();
    assert_eq!(e.comparar.escolhendo, Some(1));
    e.escolher_lado(1, pasta.path().join("c.txt"));
    esperar(&mut e);
    let camada = |e: &Estado| e.comparar.resultado.as_ref().unwrap().as_ref().unwrap().comparacao.camada;
    assert_eq!(camada(&e), Camada::Identicos);
    e.escolher_lado(1, pasta.path().join("b.txt"));
    esperar(&mut e);
    assert_ne!(camada(&e), Camada::Identicos);
    let linhas = e.linhas_de_metadados().unwrap();
    assert!(linhas.iter().any(|l| l.campo.ends_with("SHA-256") && l.difere()));
    // O que é desta cópia e os hashes ficam no fim; a identificação vem antes.
    let lugar = |fim: &str| linhas.iter().position(|l| l.campo.ends_with(fim)).unwrap();
    assert!(lugar("Tipo real") < lugar("Acessado em") && lugar("Acessado em") < lugar("SHA-256"), "{linhas:?}");
    assert!(linhas.iter().any(|l| l.campo.ends_with("Tipo real") && !l.difere()));
    e.exportar_comparacao(pasta.path().display().to_string());
    esperar(&mut e);
    let gravado = e.comparar.exportado.clone().unwrap().unwrap();
    assert!(std::fs::read(gravado).unwrap().starts_with(b"%PDF"));
    // O mesmo dos dois lados troca os lados, e não compara um arquivo com ele mesmo.
    let b = pasta.path().join("b.txt");
    e.escolher_lado(0, b.clone());
    assert_eq!(e.comparar.lados, [Some(b), Some(pasta.path().join("a.txt"))]);
}

#[test]
fn cancelar_descarta_o_resultado_e_o_erro_diz_o_arquivo() {
    let pasta = tempfile::tempdir().unwrap();
    let mut e = estado_com(&[("a.txt", b"x"), ("b.txt", b"y")], pasta.path());
    e.abrir_comparacao();
    e.escolher_lado(1, pasta.path().join("b.txt"));
    e.parar_comparacao();
    std::thread::sleep(Duration::from_millis(100));
    e.receber_comparacao();
    assert!(e.comparar.resultado.is_none() && !e.comparar.andando);
    std::fs::remove_file(pasta.path().join("b.txt")).unwrap();
    e.comparar_os_dois();
    esperar(&mut e);
    let Some(Err(motivo)) = &e.comparar.resultado else { panic!("tinha de falhar") };
    assert!(motivo.starts_with("b.txt: "), "{motivo}");
}

/// Cada camada com cada relação chega ao documento com a frase da mesma função da tela.
#[test]
fn o_documento_diz_o_mesmo_que_a_tela_em_toda_combinacao() {
    let pasta = tempfile::tempdir().unwrap();
    let mut e = estado_com(&[("a.txt", b"x"), ("b.txt", b"y")], pasta.path());
    e.abrir_comparacao();
    e.escolher_lado(1, pasta.path().join("b.txt"));
    esperar(&mut e);
    for camada in relatorio::CAMADAS {
        for relacao in relatorio::RELACOES {
            let Some(Ok(feita)) = &mut e.comparar.resultado else { panic!("sem resultado") };
            (feita.comparacao.camada, feita.comparacao.relacao) = (camada, relacao);
            feita.comparacao.incompleto.clear();
            feita.comparacao.diferencas = vec!["página 1: o texto difere".into(), "word/document.xml: só em A".into()];
            let documento = e.documento_da_comparacao().unwrap();
            assert_eq!(documento.frase, relatorio::frase(camada, relacao, false));
            assert_eq!(documento.ressalva.as_deref(), relatorio::ressalva(camada, relacao));
            assert_eq!((documento.diferencas.len(), documento.partes.len()), (1, 1));
        }
    }
}

/// Duas imagens iguais fora de um retângulo: a área chega à tela, em frações.
#[test]
fn a_area_alterada_chega_em_fracoes_da_imagem() {
    let pasta = tempfile::tempdir().unwrap();
    let png = |tarja: bool| {
        let mut bytes = Vec::new();
        let mut codificador = png::Encoder::new(&mut bytes, 400, 320);
        codificador.set_color(png::ColorType::Grayscale);
        let mut escritor = codificador.write_header().unwrap();
        let pontos: Vec<u8> = (0..400 * 320)
            .map(|i| {
                let (x, y) = (i % 400, i / 400);
                if tarja && (80..160).contains(&x) && (64..96).contains(&y) { 0 } else { ((x * 7 + y * 13) % 200) as u8 + 40 }
            })
            .collect();
        escritor.write_image_data(&pontos).unwrap();
        drop(escritor);
        bytes
    };
    let mut e = estado_com(&[("a.png", &png(false)), ("b.png", &png(true))], pasta.path());
    e.abrir_comparacao();
    e.escolher_lado(1, pasta.path().join("b.png"));
    esperar(&mut e);
    let Some(Ok(feita)) = &e.comparar.resultado else { panic!("sem resultado") };
    let [x, y, l, a] = feita.comparacao.area.expect("tem de apontar a área");
    assert!(x <= 0.2 && x + l >= 0.4 && y <= 0.2 && y + a >= 0.3, "{x} {y} {l} {a}");
    assert!(l < 0.35 && a < 0.25, "{l} {a}");
}
