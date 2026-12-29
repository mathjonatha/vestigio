//! Um `.lnk` que o usuário pediu para analisar: o que está escrito nele. Não é vestígio
//! deste computador, é o conteúdo do arquivo.

use std::path::Path;

use nucleo::{Certeza, Dado, Laudo, Secao, TipoSecao, Valor};

use crate::{atalho, bytes, ler_bytes, unidade};

const FONTE: &str = "Conteúdo do atalho";

/// Acrescenta ao laudo o que um atalho diz. `false` se o arquivo não é um.
pub fn do_arquivo(arquivo: &Path, laudo: &mut Laudo) -> bool {
    let Some(atalho) = ler_bytes(arquivo).and_then(|b| atalho::ler(&b)) else { return false };
    let mut campos = Vec::new();
    campos.extend(atalho.caminho.clone().map(|c| ("Aponta para", Valor::Texto(c))));
    let datas = [("Alvo criado em", atalho.criado), ("Alvo modificado em", atalho.modificado), ("Alvo acessado em", atalho.acessado)];
    campos.extend(datas.into_iter().filter_map(|(nome, f)| Some((nome, Valor::Data { data: bytes::data(f)? }))));
    campos.push(("Tamanho do alvo", Valor::Bytes { bytes: atalho.tamanho.into() }));
    campos.extend(unidade(&atalho).into_iter().map(|(nome, valor)| (rotulo(nome), valor)));
    let dados = campos
        .into_iter()
        .map(|(campo, valor)| Dado { campo: campo.into(), valor, fonte: FONTE.into(), certeza: Certeza::Indicio, liberado: false })
        .collect();
    laudo.secoes.push(Secao { tipo: TipoSecao::Metadados, grupo: Some("Atalho".into()), dados });
    // Refaz os cruzamentos, para as datas entrarem na linha do tempo.
    nucleo::Consulta::default().acrescentar_a(laudo);
    true
}

fn rotulo(nome: &str) -> &'static str {
    match nome {
        "unidade" => "Unidade do alvo",
        "compartilhamento" => "Compartilhamento",
        "computador" => "Computador onde o alvo estava",
        _ => "Placa de rede desse computador",
    }
}
