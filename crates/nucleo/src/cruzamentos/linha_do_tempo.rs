//! Todas as datas do laudo numa linha só, cada uma com a fonte. Uma data sem fuso é uma
//! faixa: o fuso nunca é presumido.

use jiff::Timestamp;
use jiff::tz::Offset;

use super::instante::faixa;
use crate::{Dado, Data, Laudo, Marco, TipoSecao, Valor};

const MAX_MARCOS: usize = 200;

/// A data de acesso é mexida por qualquer leitura, inclusive a desta análise.
const IGNORADOS: &[&str] = &["Acessado em"];

pub(super) fn montar(laudo: &Laudo) -> Vec<Marco> {
    let contraditos: Vec<&Dado> = laudo.contradicoes.iter().flat_map(|c| &c.evidencias).collect();
    let mut marcos: Vec<Marco> = laudo
        .secoes
        .iter()
        .flat_map(|s| s.dados.iter().map(move |d| (s.tipo, d)))
        .filter_map(|(tipo, dado)| {
            let Valor::Data { data } = dado.valor else { return None };
            // A validade de um certificado não é um acontecimento deste arquivo.
            if IGNORADOS.contains(&&*dado.campo) || dado.campo.contains("certificado") {
                return None;
            }
            let (cedo, tarde) = faixa(data)?;
            Some(Marco {
                quando: data,
                mais_cedo: utc(cedo)?,
                mais_tarde: utc(tarde)?,
                o_que: dado.campo.clone(),
                fonte: dado.fonte.clone(),
                // O que este computador registra não é data que o documento declara.
                do_sistema: tipo == TipoSecao::Sistema || crate::deste_computador::veio_daqui(&dado.fonte),
                certeza: dado.certeza,
                contradito: contraditos.iter().any(|c| c.campo == dado.campo && c.valor == dado.valor),
            })
        })
        .collect();
    marcos.sort_by(|a, b| {
        let chave = |m: &Marco| (m.mais_cedo.local, m.mais_tarde.local);
        chave(a).cmp(&chave(b))
    });
    marcos.dedup_by(|a, b| a.quando == b.quando && a.o_que == b.o_que);
    marcos.truncate(MAX_MARCOS);
    marcos
}

fn utc(segundos: i64) -> Option<Data> {
    let instante = Timestamp::from_second(segundos).ok()?;
    Some(Data { local: Offset::UTC.to_datetime(instante), fuso: Some(Offset::UTC) })
}
