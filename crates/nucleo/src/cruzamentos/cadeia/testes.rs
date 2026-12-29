//! O texto das frases, conferido inteiro, e o vocabulário que não se usa.

use jiff::civil::date;
use jiff::tz::offset;

use super::*;
use crate::{Certeza, Secao};

fn data(dia: i8, fuso: Option<i8>) -> Valor {
    Data { local: date(2024, 3, dia).at(14, 0, 0, 0), fuso: fuso.map(offset) }.into()
}

fn dado(campo: &'static str, valor: impl Into<Valor>, fonte: &'static str) -> Dado {
    let certeza = Certeza::Indicio;
    Dado { campo: campo.into(), valor: valor.into(), fonte: fonte.into(), certeza, liberado: false }
}

fn laudo(secoes: Vec<(TipoSecao, Vec<Dado>)>) -> Laudo {
    let mut laudo = Laudo::de_json(r#"{"nome":"a","caminho":"a","inalterado":true,"alertas":[],"secoes":[],"falhas":[]}"#).unwrap();
    laudo.secoes = secoes.into_iter().map(|(tipo, dados)| Secao { tipo, grupo: None, dados }).collect();
    laudo
}

fn completo() -> Laudo {
    laudo(vec![
        (TipoSecao::Sistema, vec![dado("Criado em", data(9, Some(-3)), "Sistema de arquivos")]),
        (
            TipoSecao::Origem,
            vec![
                dado("Download 1: correspondência", "Mesmo caminho (correspondência forte)", "Histórico"),
                dado("Download 1: baixado de", "https://exemplo.invalid/p.pdf", "Histórico"),
                dado("Download 1: início", data(8, Some(-3)), "Histórico"),
            ],
        ),
        (
            TipoSecao::Metadados,
            vec![
                dado("Autor", "Maria", "PDF, dicionário Info"),
                dado("Programa de origem", "Word", "PDF, dicionário Info"),
                dado("Data de criação", data(5, None), "PDF, dicionário Info"),
                dado("Versões recuperadas", Valor::Numero { numero: 3 }, "Comparação"),
                dado("Data de modificação", data(6, None), "PDF, dicionário Info"),
                dado("Assinatura 1: conferência", "Confere com o certificado que veio no arquivo", "Conferência"),
                dado("Assinatura 1: titular do certificado", "CN=Diretora", "Conferência"),
            ],
        ),
    ])
}

#[test]
fn frases_na_ordem_com_peso_e_limite() {
    let cadeia = montar(&completo());
    let frases: Vec<_> = cadeia.passos.iter().map(|p| (p.etapa, &*p.frase, p.peso)).collect();
    assert_eq!(
        frases,
        [
            (Etapa::Feito, "O arquivo declara quando foi criado", Peso::IndicioFraco),
            (Etapa::GravadoDeNovo, "O arquivo foi gravado mais de uma vez: há 3 versões dentro dele", Peso::Fato),
            (Etapa::Assinado, "O arquivo tem assinatura digital que confere com o certificado que veio nele", Peso::Fato),
            (Etapa::Baixado, "O histórico de um navegador registra o download deste arquivo, neste caminho", Peso::IndicioForte),
            (Etapa::Guardado, "Esta cópia existe neste disco desde", Peso::IndicioFraco),
        ]
    );
    let detalhes: Vec<_> = cadeia.passos.iter().map(|p| p.detalhe.as_deref()).collect();
    assert_eq!(
        detalhes,
        [Some("Autor: Maria; Programa de origem: Word"), None, Some("CN=Diretora"), Some("https://exemplo.invalid/p.pdf"), None]
    );
    assert!(cadeia.passos.iter().all(|p| !p.nao_mostra.is_empty()));
    assert_eq!(cadeia.lacunas.len(), 1, "{:?}", cadeia.lacunas);
}

#[test]
fn sem_nada_as_lacunas_dizem_o_que_falta() {
    let cadeia = montar(&laudo(Vec::new()));
    assert!(cadeia.passos.is_empty());
    let lacunas: Vec<&str> = cadeia.lacunas.iter().map(|l| &**l).collect();
    assert_eq!(
        lacunas,
        [
            "Não há registro de quando nem com o que o arquivo foi feito",
            "Não há registro de onde o arquivo veio",
            "Não há registro de quem abriu, imprimiu ou enviou o arquivo: o app ainda não verifica isso",
        ]
    );
}

#[test]
fn nunca_diz_autentico_falso_nem_prova_que() {
    let cadeia = montar(&completo());
    let tudo = format!("{:?}{:?}", cadeia.passos, cadeia.lacunas).to_lowercase();
    for proibido in ["autêntic", "falso", "falsific", "prova que", "comprova"] {
        assert!(!tudo.contains(proibido), "{proibido}");
    }
}

/// Lixeira, atalhos e impressão também têm "correspondência": nada disso é download.
#[test]
fn achado_deste_computador_nao_vira_download() {
    let forte = "Mesmo caminho (correspondência forte)";
    for campo in ["Excluído 1: correspondência", "Atalho 1: correspondência", "Impressão 1: correspondência"] {
        let cadeia = montar(&laudo(vec![(TipoSecao::Origem, vec![dado(campo, forte, "Lixeira deste computador")])]));
        assert!(cadeia.passos.iter().all(|p| p.etapa != Etapa::Baixado), "{campo}");
    }
}

/// Quem carimba a hora não é quem assina.
#[test]
fn a_autoridade_do_carimbo_nao_aparece_como_assinante() {
    let dados = vec![
        dado("Assinatura 1: conferência", "Confere com o certificado que veio no arquivo", "Assinatura"),
        dado("Assinatura 1: titular do certificado", "CN=Pessoa", "Assinatura"),
        dado("Carimbo do tempo 1: titular do certificado", "CN=Autoridade", "Assinatura"),
    ];
    let cadeia = montar(&laudo(vec![(TipoSecao::Metadados, dados)]));
    let assinado = cadeia.passos.iter().find(|p| p.etapa == Etapa::Assinado).unwrap();
    assert_eq!(assinado.detalhe.as_deref(), Some("CN=Pessoa"));
}
