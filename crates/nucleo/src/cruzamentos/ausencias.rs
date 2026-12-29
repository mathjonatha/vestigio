//! O que se esperava encontrar num arquivo deste tipo e não está lá. Ausência não é sinal
//! de má-fé: cada uma vem com o motivo mais comum. Só se afirma quando o leitor daquele
//! dado terminou a leitura.

use crate::{Ausencia, Dado, Fixo, Laudo, Situacao, TipoSecao, Valor};

const DEPOIS_DE_COMPARTILHAR: &str =
    "É comum depois de passar por WhatsApp, redes sociais, captura de tela ou um editor, que removem os metadados.";
const GERADO_SEM_PREENCHER: &str = "Muitos programas e sistemas geram o arquivo sem preencher isso.";

pub(super) fn procurar(laudo: &Laudo) -> Vec<Ausencia> {
    let mut ausencias = Vec::new();
    let leu = |analisador: &str| laudo.cobertura.iter().any(|c| c.analisador == analisador && c.situacao == Situacao::Verificado);
    let tem = |campos: &[&str]| metadados(laudo).any(|d| campos.contains(&&*d.campo));
    let mut faltou = |o_que: Fixo, explicacao: &'static str| {
        ausencias.push(Ausencia { o_que, explicacao: explicacao.into() });
    };

    match mime(laudo).as_deref().unwrap_or_default() {
        "image/jpeg" | "image/heic" | "image/heif" | "image/tiff" if leu("ExifTool") => {
            if !tem(&["Fabricante da câmera", "Câmera"]) {
                faltou("Dados da câmera".into(), DEPOIS_DE_COMPARTILHAR);
            }
            if !tem(&["Capturado em"]) {
                faltou("Data em que a foto foi tirada".into(), DEPOIS_DE_COMPARTILHAR);
            }
        }
        "application/pdf" if leu("PDF") => {
            if !tem(&["Autor"]) {
                faltou("Autor do documento".into(), GERADO_SEM_PREENCHER);
            }
            if !tem(&["Data de criação"]) {
                faltou("Data de criação do documento".into(), GERADO_SEM_PREENCHER);
            }
        }
        m if m.starts_with("video/") && leu("ExifTool") && !tem(&["Data de criação"]) => {
            faltou("Data de gravação".into(), DEPOIS_DE_COMPARTILHAR);
        }
        _ => {}
    }
    if leu("Office") {
        if !tem(&["Autor"]) {
            faltou("Autor do documento".into(), GERADO_SEM_PREENCHER);
        }
        if !tem(&["Data de criação"]) {
            faltou("Data de criação do documento".into(), GERADO_SEM_PREENCHER);
        }
    }
    if let Some(dado) = metadados(laudo).find(|d| nao_preenchida(d)) {
        faltou(
            Fixo::compor(&[&dado.campo, &" de verdade: o campo está com o zero do relógio"]),
            "Aparelho sem data configurada, ou programa que não preenche ou limpa a data.",
        );
    }
    ausencias
}

fn metadados(laudo: &Laudo) -> impl Iterator<Item = &Dado> {
    laudo.secoes.iter().filter(|s| s.tipo == TipoSecao::Metadados).flat_map(|s| &s.dados)
}

/// O MIME que a identificação escreveu entre parênteses.
fn mime(laudo: &Laudo) -> Option<String> {
    let tipo = laudo.secoes.iter().flat_map(|s| &s.dados).find(|d| d.campo == "Tipo real")?.valor.to_string();
    Some(tipo.rsplit_once('(')?.1.trim_end_matches(')').to_owned())
}

/// Datas que programas e aparelhos gravam quando não sabem a data.
fn nao_preenchida(dado: &Dado) -> bool {
    let e_data = matches!(&*dado.campo, "Data de criação" | "Data de modificação" | "Capturado em");
    e_data
        && match &dado.valor {
            Valor::Data { data } => {
                let d = data.local;
                (d.month(), d.day(), d.hour(), d.minute(), d.second()) == (1, 1, 0, 0, 0)
                    && matches!(d.year(), 1601 | 1904 | 1970 | 1980 | 2000)
            }
            Valor::Texto(texto) => texto.starts_with("0000:00:00"),
            _ => false,
        }
}
