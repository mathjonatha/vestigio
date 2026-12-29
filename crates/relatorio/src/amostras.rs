//! Laudos inventados para os testes e para conferir o visual.

use nucleo::{
    Alerta, Ausencia, CampoBruto, Certeza, Cobertura, Contradicao, Dado, Data, Etapa, Falha, Filho, Fixo, Forca, Laudo, Marco, Passo, Peso,
    Secao, Situacao, TipoSecao, Valor,
};

use crate::Relatorio;

pub(crate) fn dado_com(campo: &'static str, valor: Valor, fonte: &'static str, certeza: Certeza) -> Dado {
    Dado { campo: campo.into(), valor, fonte: fonte.into(), certeza, liberado: false }
}

pub(crate) fn dado(campo: &'static str, valor: String) -> Dado {
    dado_com(campo, Valor::Texto(valor), "Teste", Certeza::Indicio)
}

pub(crate) fn secao(dados: Vec<Dado>) -> Secao {
    Secao { tipo: TipoSecao::Metadados, grupo: Some("Teste".into()), dados }
}

fn data(ano: i16, hora: i8, fuso: Option<i8>) -> Valor {
    let local = jiff::civil::date(ano, 3, 11).at(hora, 30, 0, 0);
    Valor::Data { data: Data { local, fuso: fuso.map(jiff::tz::offset) } }
}

pub(crate) fn laudo(nome: &str) -> Laudo {
    let conteudo = "Calculado sobre todo o conteúdo";
    let disco = "Sistema de arquivos, sobre esta cópia";
    let fixa = |tipo, dados| Secao { tipo, grupo: None, dados };
    Laudo {
        versao_formato: nucleo::VERSAO_FORMATO,
        regras_de_saida: nucleo::REGRAS_DE_SAIDA,
        nome: nome.into(),
        caminho: format!(r"C:\Users\exemplo\Documents\provas\2026\{nome}"),
        inalterado: true,
        alertas: Vec::new(),
        secoes: vec![
            fixa(
                TipoSecao::Identificacao,
                vec![dado_com("Tipo real", "PDF (application/pdf)".into(), "Assinatura no início do conteúdo", Certeza::Fato)],
            ),
            fixa(
                TipoSecao::Integridade,
                vec![
                    dado_com("SHA-256", "9cd7cf199d804501d42bdac4121fab7239452011cc3d994be69cf5078218cad1".into(), conteudo, Certeza::Fato),
                    dado_com("BLAKE3", "704fb4965e192006f7498e8655b8ff893ca1e084b870d1b945d58ef52b6c4ad2".into(), conteudo, Certeza::Fato),
                ],
            ),
            fixa(
                TipoSecao::Sistema,
                vec![
                    dado_com("Tamanho", Valor::Bytes { bytes: 1_234_567 }, "Sistema de arquivos", Certeza::Fato),
                    dado_com("Criado em", data(2026, 9, Some(-3)), disco, Certeza::Indicio),
                    dado_com("Modificado em", data(2026, 14, None), disco, Certeza::Indicio),
                ],
            ),
        ],
        falhas: Vec::new(),
        campos_brutos: Vec::new(),
        contradicoes: Vec::new(),
        cobertura: Vec::new(),
        ausencias: Vec::new(),
        linha_do_tempo: Vec::new(),
        cadeia: Vec::new(),
        lacunas: Vec::new(),
        filhos: Vec::new(),
    }
}

/// Três arquivos como num caso de verdade: um limpo, um com alerta e um com falha.
pub(crate) fn tres() -> Vec<Laudo> {
    let mut limpo = laudo("avaliação de física — 2º bimestre.pdf");
    let pdf = [
        ("Autor", "Marina Quintela"),
        ("Título", "Avaliação bimestral de Física: cinemática, leis de Newton e energia mecânica (versão do 2º ano, turma B)"),
        ("Programa", "Microsoft® Word para Microsoft 365"),
        ("Produtor", "Microsoft® Word para Microsoft 365"),
        ("Páginas", "4"),
        ("Revisões", "1"),
    ];
    limpo.secoes.push(Secao {
        tipo: TipoSecao::Metadados,
        grupo: Some("PDF".into()),
        dados: pdf.iter().map(|(c, v)| dado_com(c, (*v).into(), "Dicionário Info do PDF", Certeza::Indicio)).collect(),
    });
    limpo.campos_brutos = vec![CampoBruto { grupo: "XMP".into(), campo: "a".into(), valor: "b".into() }];

    let mut alerta = laudo("contrato assinado.jpg");
    alerta.alertas.push(
        Alerta::novo("A extensão não combina com o conteúdo", "O nome termina em .jpg, mas o conteúdo é PDF.")
            .com_detalhe("assinatura %PDF no byte 0".into()),
    );
    alerta.contradicoes.push(Contradicao {
        regra: "datas".into(),
        titulo: "O arquivo diz ter sido modificado antes de ser criado".into(),
        evidencias: vec![
            dado_com("Criado em", data(2026, 9, Some(-3)), "Dicionário Info do PDF", Certeza::Indicio),
            dado_com("Modificado em", data(2025, 8, None), "Metadados XMP", Certeza::Indicio),
        ],
        explicacao: "O relógio de um dos computadores estava errado, ou o programa copiou a data de um modelo.".into(),
        forca: Forca::Media,
    });
    alerta.alertas.push(Alerta::novo("Há conteúdo no PDF que não aparece na página", "Encontrado: comentário escondido."));
    let verificado = |analisador: &'static str, situacao| Cobertura { analisador: Fixo::from(analisador), situacao };
    alerta.cobertura = vec![
        verificado("tipo do arquivo", Situacao::Verificado),
        verificado("integridade", Situacao::Verificado),
        verificado("PDF", Situacao::Verificado),
        verificado("Office", Situacao::NaoSeAplica),
    ];
    alerta.ausencias = vec![Ausencia { o_que: "Assinatura digital".into(), explicacao: "A maioria dos PDFs não é assinada.".into() }];
    alerta.secoes.push(secao(vec![
        dado_com("Assinatura 1: titular do certificado", "CN=Exemplo".into(), "Conferência da assinatura digital", Certeza::Indicio),
        dado_com("Assinatura 1: bytes assinados", "todos".into(), "Conferência da assinatura digital", Certeza::Fato),
        dado_com("Comentário escondido", "1 trecho, página 1".into(), "Estrutura do PDF", Certeza::Fato),
        dado_com("Comentário escondido: o que diz", "gabarito: letra C\nsegunda linha".into(), "Estrutura do PDF", Certeza::Indicio),
        dado_com("Autor", "=CMD|'/C calc'!A0".into(), "Dicionário Info do PDF", Certeza::Indicio),
        dado("Endereço", format!("https://exemplo.invalido/{}", "segmento-comprido/".repeat(8))),
    ]));

    historia(&mut alerta);
    alerta.filhos = vec![
        Filho {
            dentro_de: None,
            papel: "anexo".into(),
            nome: Some("fotos.zip".into()),
            tipo: "ZIP".into(),
            tamanho: 2048,
            sha256: "a".repeat(64),
            dados: Vec::new(),
            incompleto: vec!["o conteúdo passou do teto".into()],
        },
        Filho {
            dentro_de: Some(0),
            papel: "figura".into(),
            nome: Some("recorte da sala.jpg".into()),
            tipo: "JPEG".into(),
            tamanho: 1024,
            sha256: "b".repeat(64),
            dados: vec![dado_com("Câmera", "Canon EOS".into(), "EXIF da figura", Certeza::Indicio)],
            incompleto: Vec::new(),
        },
    ];

    let mut falho = laudo("gabarito_final_versao_entregue_ao_coordenador_pedagogico_revisado_2026.pdf");
    falho.inalterado = false;
    falho.falhas.push(Falha::nova("PDF", "a estrutura do PDF não pôde ser lida").com_detalhe("falta a tabela de referências".into()));
    vec![limpo, alerta, falho]
}

/// Uma cadeia com um passo e uma lacuna, e datas dos dois grupos.
fn historia(laudo: &mut Laudo) {
    let Valor::Data { data: criado } = data(2026, 9, Some(-3)) else { return };
    let Valor::Data { data: sem_fuso } = data(2026, 14, None) else { return };
    laudo.cadeia = vec![Passo {
        etapa: Etapa::Feito,
        frase: "O arquivo declara quando foi criado".into(),
        detalhe: Some("Autor: Marina Quintela".into()),
        quando: Some(criado),
        fonte: "Dicionário Info do PDF".into(),
        peso: Peso::IndicioFraco,
        nao_mostra: "Quem fez de fato".into(),
    }];
    laudo.lacunas = vec!["Não há registro de onde o arquivo veio".into()];
    let marco = |quando: Data, o_que: &'static str, do_sistema, contradito| Marco {
        quando,
        mais_cedo: quando,
        mais_tarde: quando,
        o_que: o_que.into(),
        fonte: "Dicionário Info do PDF".into(),
        do_sistema,
        certeza: Certeza::Indicio,
        contradito,
    };
    laudo.linha_do_tempo = vec![marco(criado, "Data de criação", false, true), marco(sem_fuso, "Modificado em", true, false)];
}

pub(crate) fn relatorio(laudos: &[Laudo]) -> Relatorio<'_> {
    let quando = jiff::civil::date(2026, 12, 29).at(10, 20, 30, 0).to_zoned(jiff::tz::TimeZone::fixed(jiff::tz::offset(-3)));
    Relatorio {
        laudos,
        quando: quando.unwrap_or_default(),
        versao_app: "0.1.0",
        responsavel: Some("Ana Souza"),
        caso: None,
        pedido_por_ia: false,
    }
}
