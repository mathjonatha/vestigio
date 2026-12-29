//! Um laudo montado à mão por regra, e um limpo que não acusa nada.

use jiff::civil::date;
use jiff::tz::offset;

use super::*;
use crate::{Certeza, Secao};

fn data(ano: i16, mes: i8, dia: i8, hora: i8, fuso: Option<i8>) -> Valor {
    Data { local: date(ano, mes, dia).at(hora, 0, 0, 0), fuso: fuso.map(offset) }.into()
}

fn dado(campo: &'static str, valor: impl Into<Valor>, fonte: impl Into<Fixo>) -> Dado {
    let certeza = Certeza::Indicio;
    Dado { campo: campo.into(), valor: valor.into(), fonte: fonte.into(), certeza, liberado: false }
}

fn laudo(nome: &str, secoes: Vec<(TipoSecao, Option<&str>, Vec<Dado>)>) -> Laudo {
    let mut laudo = Laudo::de_json(r#"{"nome":"","caminho":"","inalterado":true,"alertas":[],"secoes":[],"falhas":[]}"#).unwrap();
    laudo.nome = nome.into();
    laudo.secoes = secoes.into_iter().map(|(tipo, grupo, dados)| Secao { tipo, grupo: grupo.map(str::to_owned), dados }).collect();
    laudo
}

fn metadados_de(grupo: &str, dados: Vec<Dado>) -> Laudo {
    laudo("a.pdf", vec![(TipoSecao::Metadados, Some(grupo), dados)])
}

fn regras(laudo: &Laudo) -> Vec<String> {
    procurar(laudo).into_iter().map(|c| c.regra.to_string()).collect()
}

#[test]
fn laudo_coerente_nao_acusa_nada() {
    let pdf = vec![
        dado("Autor", "Maria; João", INFO),
        dado("Autor", "Maria", XMP),
        dado("Autor", "João", XMP),
        dado("Data de criação", data(2024, 3, 5, 14, Some(-3)), INFO),
        dado("Data de criação", data(2024, 3, 5, 17, Some(0)), XMP),
        dado("Data de modificação", data(2024, 3, 6, 9, Some(-3)), INFO),
        dado("Produtor", "Microsoft® Word 2019", INFO),
    ];
    let sistema = vec![dado("Modificado em", data(2024, 3, 7, 9, Some(-3)), "Sistema de arquivos")];
    let laudo = laudo("IMG_20240305_140000.jpg", vec![(TipoSecao::Sistema, None, sistema), (TipoSecao::Metadados, Some("PDF"), pdf)]);
    assert_eq!(procurar(&laudo), []);
}

#[test]
fn modificacao_antes_da_criacao() {
    let l = metadados_de(
        "PDF",
        vec![dado("Data de criação", data(2024, 3, 5, 14, None), INFO), dado("Data de modificação", data(2024, 3, 5, 13, None), INFO)],
    );
    assert_eq!(regras(&l), ["modificado_antes_de_criado"]);
    let achada = &procurar(&l)[0];
    assert_eq!((achada.forca, achada.evidencias.len()), (Forca::Media, 2));
}

#[test]
fn anotacoes_diferentes_nao_se_comparam() {
    let fonte = |grupo: &'static str| Fixo::compor(&[&"ExifTool, grupo ", &grupo, &", campo X"]);
    let doc = |criacao: &'static str, modificacao: &'static str| {
        metadados_de(
            "ExifTool",
            vec![
                dado("Data de criação", data(2009, 7, 29, 15, None), fonte(criacao)),
                dado("Data de modificação", data(2009, 7, 29, 11, None), fonte(modificacao)),
            ],
        )
    };
    assert_eq!(regras(&doc("MS-DOC", "FlashPix")), Vec::<String>::new());
    assert_eq!(regras(&doc("MS-DOC", "MS-DOC")), Vec::<String>::new());
    assert_eq!(regras(&doc("FlashPix", "FlashPix")), ["modificado_antes_de_criado"]);
    assert_eq!(regras(&doc("ExifIFD", "IFD0")), ["modificado_antes_de_criado"]);
}

#[test]
fn info_e_xmp_que_divergem() {
    let l = metadados_de(
        "PDF",
        vec![
            dado("Autor", "Maria", INFO),
            dado("Autor", "Pedro", XMP),
            dado("Produtor", "Gerador A", INFO),
            dado("Produtor", "Outro B", XMP),
        ],
    );
    let achadas = procurar(&l);
    let resumo: Vec<_> = achadas.iter().map(|c| (&*c.titulo, c.forca)).collect();
    assert_eq!(
        resumo,
        [
            ("Autor: as duas anotações do PDF não dizem o mesmo", Forca::Media),
            ("Produtor: as duas anotações do PDF não dizem o mesmo", Forca::Fraca),
        ]
    );
}

#[test]
fn criacao_depois_do_download_so_com_correspondencia_forte() {
    for (como, esperado) in [("Mesmo caminho (correspondência forte)", vec!["criado_depois_do_download"]), ("fraca", vec![])] {
        let origem = vec![
            dado("Download 1: correspondência", como, "Histórico"),
            dado("Download 1: início", data(2024, 3, 5, 10, Some(-3)), "Histórico"),
        ];
        let criado = vec![dado("Data de criação", data(2024, 3, 5, 14, Some(-3)), INFO)];
        let l = laudo("a.pdf", vec![(TipoSecao::Origem, None, origem), (TipoSecao::Metadados, Some("PDF"), criado)]);
        assert_eq!(regras(&l), esperado, "{como}");
    }
}

#[test]
fn disco_mais_velho_que_o_conteudo() {
    let sistema = vec![dado("Modificado em", data(2023, 1, 1, 9, Some(-3)), "Sistema de arquivos")];
    let criado = vec![dado("Data de criação", data(2024, 3, 5, 14, None), INFO)];
    let l = laudo("a.pdf", vec![(TipoSecao::Sistema, None, sistema), (TipoSecao::Metadados, Some("PDF"), criado)]);
    assert_eq!(regras(&l), ["disco_anterior_ao_conteudo"]);
}

#[test]
fn assinatura_e_programa_fora_de_epoca() {
    let l = metadados_de(
        "PDF",
        vec![
            dado("Data de criação", data(2015, 3, 5, 14, Some(-3)), INFO),
            dado("Produtor", "Microsoft® Word LTSC", INFO),
            dado("Assinatura 1: data", data(2014, 1, 1, 9, Some(-3)), "Estrutura do PDF"),
        ],
    );
    assert_eq!(regras(&l), ["assinatura_antes_da_criacao", "programa_mais_novo_que_a_data"]);
}

#[test]
fn gps_fuso_e_hora() {
    let l = metadados_de(
        "ExifTool",
        vec![
            dado("Capturado em", data(2024, 3, 5, 14, Some(9)), "ExifTool"),
            dado("Localização (GPS)", "-23.550000, -46.630000", "ExifTool"),
            dado("Data do GPS", data(2024, 3, 5, 17, Some(0)), "ExifTool"),
        ],
    );
    assert_eq!(regras(&l), ["fuso_contra_gps", "gps_contra_captura"]);
    let coerente = metadados_de(
        "ExifTool",
        vec![
            dado("Capturado em", data(2024, 3, 5, 14, Some(-3)), "ExifTool"),
            dado("Localização (GPS)", "-23.550000, -46.630000", "ExifTool"),
            dado("Data do GPS", data(2024, 3, 5, 17, Some(0)), "ExifTool"),
        ],
    );
    assert_eq!(regras(&coerente), Vec::<String>::new());
}

#[test]
fn data_no_nome_de_camera() {
    let capturado = vec![dado("Capturado em", data(2024, 3, 5, 14, None), "ExifTool")];
    for (nome, esperado) in [
        ("PXL_20230101_101010.jpg", vec!["data_no_nome"]),
        ("Screenshot_2024-03-06-10-00.png", vec![]),
        ("IMG-20230101-WA0001.jpg", vec![]),
        ("relatorio 2020-01-01.pdf", vec![]),
    ] {
        let l = laudo(nome, vec![(TipoSecao::Metadados, Some("ExifTool"), capturado.clone())]);
        assert_eq!(regras(&l), esperado, "{nome}");
    }
}

#[test]
fn texto_longo_sem_tempo_de_edicao() {
    let office = |tempo, palavras| {
        metadados_de(
            "Office",
            vec![
                dado("Tempo de edição (minutos)", Valor::Numero { numero: tempo }, "Office"),
                dado("Palavras", Valor::Numero { numero: palavras }, "Office"),
            ],
        )
    };
    assert_eq!(regras(&office(0, 5000)), ["sem_tempo_de_edicao"]);
    assert_eq!(regras(&office(0, 100)), Vec::<String>::new());
    assert_eq!(regras(&office(30, 5000)), Vec::<String>::new());
}
