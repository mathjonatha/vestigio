//! O que o documento diz, igual no PDF e na planilha: nada aparece em um e falta no outro.

use nucleo::{ARQUIVO_MUDOU, Certeza, Dado, Forca, Laudo, Situacao, TipoSecao, Valor};

use crate::{APP, Relatorio, leitura, paleta};

pub(crate) const COMO_LER: [(Certeza, &str); 2] = [
    (Certeza::Fato, "Medido no próprio arquivo: qualquer pessoa chega ao mesmo valor."),
    (Certeza::Indicio, "Pode faltar, estar errado ou ter sido alterado. Sozinho, não prova nada."),
];

pub(crate) const LIMITES: [&str; 3] = [
    "O laudo descreve a cópia analisada, no momento da análise. Datas do disco mudam ao copiar.",
    "Análise incompleta quer dizer que algo não pôde ser lido, não que não exista.",
    "O documento pode ser editado depois de gerado. Confira o SHA-256 informado por quem o entregou.",
];

/// Um problema de um arquivo: alerta, falha ou mudança durante a leitura.
pub(crate) struct Aviso {
    pub rotulo: &'static str,
    pub titulo: String,
    pub descricao: String,
    /// As primeiras linhas do que o alerta achou.
    pub achados: Vec<String>,
    /// Falha e mudança são graves; alerta pede atenção.
    pub grave: bool,
}

impl Aviso {
    pub fn cor(&self) -> (&'static str, u32) {
        if self.grave { ("perigo", paleta::PERIGO) } else { ("atencao", paleta::ATENCAO) }
    }
}

/// O texto do programa seguido do que veio do arquivo, como na tela.
fn com_detalhe(texto: &str, detalhe: Option<&str>) -> String {
    match detalhe {
        Some(detalhe) => format!("{texto} ({detalhe})"),
        None => texto.to_owned(),
    }
}

/// Falhas e alertas, nesta ordem. O arquivo que mudou é um alerta do nucleo, mas pesa
/// como falha: o laudo pode não valer para o que está no disco.
/// `por_ia`: o documento pedido por uma IA não leva o que foi achado dentro do arquivo.
pub(crate) fn avisos(laudo: &Laudo, por_ia: bool) -> Vec<Aviso> {
    let mut avisos: Vec<Aviso> = laudo
        .falhas
        .iter()
        .map(|f| Aviso {
            rotulo: "Falha",
            titulo: format!("Análise incompleta: {}", f.analisador),
            descricao: com_detalhe(&f.motivo, f.detalhe.as_deref()),
            achados: Vec::new(),
            grave: true,
        })
        .collect();
    avisos.extend(laudo.alertas.iter().map(|a| {
        let grave = a.titulo == *ARQUIVO_MUDOU;
        Aviso {
            rotulo: if grave { "Falha" } else { "Alerta" },
            titulo: a.titulo.to_string(),
            descricao: com_detalhe(&a.descricao, a.detalhe.as_deref()),
            achados: if por_ia { Vec::new() } else { leitura::achados(laudo, &a.titulo, a.detalhe.as_deref()) },
            grave,
        }
    }));
    // Um laudo antigo, sem o alerta, não pode esconder que o arquivo mudou.
    if !laudo.inalterado && !laudo.alertas.iter().any(|a| a.titulo == *ARQUIVO_MUDOU) {
        avisos.push(Aviso {
            rotulo: "Falha",
            titulo: ARQUIVO_MUDOU.into(),
            descricao: "Outro programa alterou o conteúdo. Analise de novo antes de usar este laudo.".into(),
            achados: Vec::new(),
            grave: true,
        });
    }
    avisos.sort_by_key(|a| !a.grave);
    avisos
}

pub(crate) fn forca(forca: Forca) -> &'static str {
    match forca {
        Forca::Fraca => "fraca",
        Forca::Media => "média",
        Forca::Forte => "forte",
    }
}

/// O que foi olhado, agrupado pela situação: só os grupos que têm alguém.
pub(crate) fn verificacoes(laudo: &Laudo) -> Vec<(&'static str, Vec<&str>)> {
    [(Situacao::Verificado, "Verificado"), (Situacao::Falhou, "Falhou"), (Situacao::NaoSeAplica, "Não se aplica")]
        .into_iter()
        .map(|(situacao, rotulo)| {
            (rotulo, laudo.cobertura.iter().filter(|c| c.situacao == situacao).map(|c| &*c.analisador).collect::<Vec<_>>())
        })
        .filter(|(_, nomes)| !nomes.is_empty())
        .collect()
}

pub(crate) fn titulo_secao(tipo: TipoSecao, grupo: Option<&str>) -> String {
    let titulo = match tipo {
        TipoSecao::Identificacao => "Identificação",
        TipoSecao::Integridade => "Integridade",
        TipoSecao::Sistema => "Arquivo no disco",
        TipoSecao::Origem => "Origem",
        TipoSecao::Metadados => "Metadados",
    };
    match grupo {
        Some(grupo) => format!("{titulo}: {grupo}"),
        None => titulo.to_owned(),
    }
}

pub(crate) fn certeza(certeza: Certeza) -> (&'static str, &'static str, u32) {
    match certeza {
        Certeza::Fato => ("Fato", "sucesso", paleta::SUCESSO),
        Certeza::Indicio => ("Indício", "atencao", paleta::ATENCAO),
    }
}

fn dado<'a>(laudo: &'a Laudo, tipo: TipoSecao, campo: &str) -> Option<&'a Dado> {
    laudo.secoes.iter().filter(|s| s.tipo == tipo).flat_map(|s| &s.dados).find(|d| d.campo == campo)
}

pub(crate) fn tipo_real(laudo: &Laudo) -> Option<&Valor> {
    dado(laudo, TipoSecao::Identificacao, "Tipo real").map(|d| &d.valor)
}

pub(crate) fn tamanho(laudo: &Laudo) -> Option<&Valor> {
    dado(laudo, TipoSecao::Sistema, "Tamanho").map(|d| &d.valor)
}

pub(crate) fn hash(laudo: &Laudo) -> Option<String> {
    dado(laudo, TipoSecao::Integridade, "SHA-256").map(|d| d.valor.to_string())
}

/// O aviso sobre o que só existe no JSON, ou `None`.
pub(crate) fn brutos(laudo: &Laudo) -> Option<String> {
    let quantos = laudo.campos_brutos.len();
    match quantos {
        0 => None,
        1 => Some("Há mais 1 campo bruto, sem tradução, só no JSON.".to_owned()),
        _ => Some(format!("Há mais {quantos} campos brutos, sem tradução, só no JSON.")),
    }
}

pub(crate) fn titulo(relatorio: &Relatorio) -> String {
    match relatorio.laudos {
        [unico] => format!("Laudo de {}", unico.nome),
        varios => format!("Laudo de {} arquivos", varios.len()),
    }
}

/// As linhas da capa, abaixo do título.
/// Aviso do documento pedido por uma IA.
pub(crate) const PEDIDO_POR_IA: &str = "Versão gerada a pedido de uma IA: textos do arquivo omitidos.";

pub(crate) fn capa(relatorio: &Relatorio) -> Vec<String> {
    let quando = &relatorio.quando;
    let mut linhas = vec![
        format!("Gerado em {} (UTC{})", quando.strftime("%d/%m/%Y %H:%M:%S"), quando.strftime("%:z")),
        format!("{APP}, versão {}", relatorio.versao_app),
    ];
    linhas.extend(relatorio.responsavel.map(|r| format!("Responsável: {r}")));
    linhas.extend(relatorio.caso.map(|c| format!("Caso: {c}")));
    linhas.push(match relatorio.laudos.len() {
        1 => "1 arquivo".to_owned(),
        n => format!("{n} arquivos"),
    });
    linhas
}
