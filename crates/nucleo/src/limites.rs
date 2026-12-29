//! Tetos do laudo. O arquivo é hostil e pode declarar milhões de campos ou textos
//! enormes; todo corte aparece no próprio laudo.

use crate::{Alerta, CampoBruto, Dado, Fixo, Laudo, Valor};

pub(crate) const MAX_DADOS: usize = 500;
pub(crate) const MAX_BRUTOS: usize = 1000;
const MAX_ALERTAS: usize = 50;
/// Um documento anexado traz os próprios trechos apagados e comentários.
const MAX_DADOS_POR_FILHO: usize = 400;
/// Somando todos os analisadores. Mantêm o JSON bem abaixo do que o isolamento aceita
/// (64 MB) mesmo no pior caso.
const MAX_DADOS_NO_LAUDO: usize = 4000;
const MAX_BRUTOS_NO_LAUDO: usize = 2000;
const MAX_ALERTAS_NO_LAUDO: usize = 200;
const MAX_FALHAS_NO_LAUDO: usize = 100;
/// Em caracteres.
const MAX_VALOR: usize = 2000;
const MAX_VALOR_BRUTO: usize = 1000;
const MAX_NOME: usize = 200;
const TITULO_DE_CORTE: &str = "Parte do laudo foi cortada";
const MAX_DESCRICAO: usize = 1000;

/// Corta o que um analisador achou e devolve os avisos sobre o que ficou de fora.
pub(crate) fn aplicar(analisador: &'static str, dados: &mut Vec<Dado>, alertas: &mut Vec<Alerta>, brutos: &mut Vec<CampoBruto>) {
    let mut avisos = Vec::new();
    for (lista, total, teto) in [("dados", dados.len(), MAX_DADOS), ("campos no JSON", brutos.len(), MAX_BRUTOS)] {
        if total > teto {
            avisos.push(Fixo::compor(&[
                &"A análise \"",
                &analisador,
                &"\" achou ",
                &total,
                &" ",
                &lista,
                &"; só os primeiros ",
                &teto,
                &" estão neste laudo.",
            ]));
        }
    }
    dados.truncate(MAX_DADOS);
    brutos.truncate(MAX_BRUTOS);
    if alertas.len() > MAX_ALERTAS {
        avisos.push(Fixo::compor(&[
            &"A análise \"",
            &analisador,
            &"\" gerou ",
            &alertas.len(),
            &" alertas; só os primeiros ",
            &MAX_ALERTAS,
            &" aparecem.",
        ]));
        alertas.truncate(MAX_ALERTAS);
    }

    cortar_valores(dados);
    for bruto in brutos {
        bruto.grupo = cortar(&bruto.grupo, MAX_NOME);
        bruto.campo = cortar(&bruto.campo, MAX_NOME);
        bruto.valor = cortar(&bruto.valor, MAX_VALOR_BRUTO);
    }
    for alerta in alertas.iter_mut() {
        alerta.detalhe = alerta.detalhe.as_deref().map(|d| cortar(d, MAX_DESCRICAO));
    }
    alertas.extend(avisos.into_iter().map(|descricao| Alerta::novo(TITULO_DE_CORTE, descricao)));
}

fn cortar_valores(dados: &mut [Dado]) {
    for dado in dados {
        if let Valor::Texto(texto) = &mut dado.valor {
            // Um endereço pode levar senha ou chave: não sai nem quando o campo sairia.
            dado.liberado &= !texto.contains("://");
            *texto = cortar(texto, MAX_VALOR);
        }
    }
}

/// Os tetos do laudo inteiro, aplicados depois de todos os analisadores.
pub(crate) fn aplicar_ao_laudo(laudo: &mut Laudo) {
    let mut sobra = MAX_DADOS_NO_LAUDO;
    let mut cortou = false;
    for secao in &mut laudo.secoes {
        cortou |= secao.dados.len() > sobra;
        secao.dados.truncate(sobra);
        sobra -= secao.dados.len();
    }
    laudo.secoes.retain(|s| !s.dados.is_empty());
    for filho in &mut laudo.filhos {
        filho.nome = filho.nome.as_deref().map(|n| cortar(n, MAX_NOME));
        if filho.dados.len() > sobra.min(MAX_DADOS_POR_FILHO) {
            cortou = true;
            filho.incompleto.push("parte dos dados não coube no laudo".into());
        }
        filho.dados.truncate(sobra.min(MAX_DADOS_POR_FILHO));
        sobra -= filho.dados.len();
        cortar_valores(&mut filho.dados);
    }
    cortou |= laudo.campos_brutos.len() > MAX_BRUTOS_NO_LAUDO
        || laudo.falhas.len() > MAX_FALHAS_NO_LAUDO
        || laudo.alertas.len() > MAX_ALERTAS_NO_LAUDO;
    laudo.campos_brutos.truncate(MAX_BRUTOS_NO_LAUDO);
    laudo.alertas.truncate(MAX_ALERTAS_NO_LAUDO);
    laudo.falhas.truncate(MAX_FALHAS_NO_LAUDO);
    for falha in &mut laudo.falhas {
        falha.detalhe = falha.detalhe.as_deref().map(|d| cortar(d, MAX_DESCRICAO));
    }
    if cortou {
        let descricao = "O laudo inteiro passou do tamanho máximo; o fim das listas ficou de fora.";
        laudo.alertas.push(Alerta::novo(TITULO_DE_CORTE, descricao));
    }
}

/// Limpa caracteres de controle (um NUL encerraria o texto na interface) e corta,
/// avisando dentro do próprio valor.
pub(crate) fn cortar(texto: &str, max: usize) -> String {
    let limpo = texto.trim_end_matches('\0');
    let total = limpo.chars().count();
    let mut saida: String = limpo.chars().take(max).map(|c| if c.is_control() && c != '\n' && c != '\t' { ' ' } else { c }).collect();
    if total > max {
        saida.push_str(&format!(" … [cortado: {max} de {total} caracteres]"));
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corta_e_avisa() {
        assert_eq!(cortar("abc", 3), "abc");
        assert_eq!(cortar("ação longa", 4), "ação … [cortado: 4 de 10 caracteres]");
        assert_eq!(cortar("a\u{1}b\0\0", 10), "a b");
    }
}
