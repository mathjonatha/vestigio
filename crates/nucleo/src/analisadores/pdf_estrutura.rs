//! Percorre os objetos de um PDF atrás de assinaturas, anexos e JavaScript.
//! Só acusa a presença: nada é extraído nem executado.

use lopdf::{Dictionary, Document, Object};

use super::c2pa;
use super::pdf::texto;
use crate::{Valor, datas};

#[derive(Default)]
pub(super) struct Estrutura {
    pub assinaturas: Vec<Assinatura>,
    /// Nomes dos arquivos anexados.
    pub anexos: Vec<String>,
    pub javascript: bool,
    /// Há um manifesto de credenciais de conteúdo anexado.
    pub c2pa: bool,
}

pub(super) struct Assinatura {
    /// O que o dicionário da assinatura diz, sem conferência.
    pub declarado: Vec<(&'static str, Valor)>,
    /// O `ByteRange`: que bytes a assinatura cobre.
    pub faixa: Option<[u64; 4]>,
    /// O `Contents`: a assinatura em si, com os zeros de enchimento.
    pub conteudo: Vec<u8>,
    /// O `SubFilter`: o formato do envelope.
    pub subfiltro: Vec<u8>,
    /// Carimbo do tempo do documento, e não assinatura de alguém.
    pub carimbo: bool,
}

pub(super) fn examinar(documento: &Document) -> Estrutura {
    let mut estrutura = Estrutura::default();
    // Cada objeto é visitado uma vez e referências não são seguidas: não há ciclo, e o
    // aninhamento direto é limitado pelo leitor.
    for objeto in documento.objects.values() {
        visitar(documento, objeto, &mut estrutura);
    }
    estrutura
}

fn visitar(documento: &Document, objeto: &Object, estrutura: &mut Estrutura) {
    let dicionario = match objeto {
        Object::Dictionary(d) => d,
        Object::Stream(s) => &s.dict,
        Object::Array(itens) => {
            itens.iter().for_each(|item| visitar(documento, item, estrutura));
            return;
        }
        _ => return,
    };
    let nome = |chave: &[u8]| dicionario.get(chave).and_then(Object::as_name).ok();

    if dicionario.has(b"JS") || dicionario.has(b"JavaScript") || nome(b"S") == Some(b"JavaScript") {
        estrutura.javascript = true;
    }
    estrutura.c2pa |= nome(b"AFRelationship") == Some(b"C2PA_Manifest");
    // O manifesto de credenciais é um anexo da própria norma: já é dito à parte.
    let manifesto = nome(b"AFRelationship") == Some(b"C2PA_Manifest")
        && c2pa::conteudo_do_anexo(documento, dicionario).is_some_and(|b| c2pa::e_manifesto(&b));
    if dicionario.has(b"EF") && !manifesto {
        let anexo = texto(documento, dicionario, b"UF").or_else(|| texto(documento, dicionario, b"F"));
        estrutura.anexos.push(anexo.unwrap_or_else(|| "(sem nome)".into()));
    }
    if dicionario.has(b"ByteRange") && dicionario.has(b"Contents") {
        estrutura.assinaturas.push(assinatura(documento, dicionario));
    }
    for (_, valor) in dicionario.iter() {
        visitar(documento, valor, estrutura);
    }
}

fn assinatura(documento: &Document, dicionario: &Dictionary) -> Assinatura {
    let declarado = [("Name", "nome"), ("M", "data"), ("Reason", "motivo"), ("Location", "local"), ("SubFilter", "formato")]
        .into_iter()
        .filter_map(|(chave, rotulo)| {
            let valor = texto(documento, dicionario, chave.as_bytes())?;
            let valor = if chave == "M" { datas::ou_texto(&valor, datas::pdf) } else { valor.into() };
            Some((rotulo, valor))
        })
        .collect();
    let faixa = dicionario.get(b"ByteRange").and_then(Object::as_array).ok().and_then(|faixa| {
        let numeros: Vec<u64> = faixa.iter().filter_map(|n| u64::try_from(n.as_i64().ok()?).ok()).collect();
        numeros.try_into().ok()
    });
    let conteudo = dicionario.get(b"Contents").and_then(Object::as_str).map(<[u8]>::to_vec).unwrap_or_default();
    let nome = |chave: &[u8]| dicionario.get(chave).and_then(Object::as_name).map(<[u8]>::to_vec).unwrap_or_default();
    let subfiltro = nome(b"SubFilter");
    let carimbo = subfiltro == b"ETSI.RFC3161" || nome(b"Type") == b"DocTimeStamp";
    Assinatura { declarado, faixa, conteudo, subfiltro, carimbo }
}
