//! O texto das páginas de um PDF, linha a linha, com teto. Os trechos são juntados pela
//! posição na página: a linha quebra quando a altura muda, e um vão vira espaço.

use std::collections::HashMap;

use lopdf::Document;

use super::pdf_conteudo::{Chave, Leitor, Trecho};

const MAX_PAGINAS: usize = 100;
const MAX_LETRAS: usize = 200_000;

/// As linhas de cada uma das primeiras páginas, na ordem em que o texto foi escrito, e
/// se alguma página ficou de fora.
pub(super) fn por_pagina(documento: &Document) -> (Vec<Vec<String>>, bool) {
    let mut letras = 0;
    let mut leitor = Leitor::novo(documento);
    let mut feitas: HashMap<Chave, Vec<String>> = HashMap::new();
    let mut paginas = Vec::new();
    for pagina in documento.page_iter().take(MAX_PAGINAS) {
        let Some((chave, conteudo)) = leitor.pagina(pagina) else { break };
        let linhas = feitas.entry(chave).or_insert_with(|| juntar(&conteudo.trechos));
        let cabem = linhas.iter().take_while(|linha| {
            letras += linha.len();
            letras <= MAX_LETRAS
        });
        paginas.push(cabem.cloned().collect());
    }
    (paginas, leitor.cortado)
}

/// Junta os trechos vizinhos numa linha.
pub(super) fn juntar<'a>(trechos: impl IntoIterator<Item = &'a Trecho>) -> Vec<String> {
    let mut linhas = Vec::new();
    let mut atual = String::new();
    let mut anterior: Option<&Trecho> = None;
    for trecho in trechos {
        if let Some(a) = anterior {
            let altura = a.tamanho.max(trecho.tamanho).max(1.0);
            let vao = trecho.x - (a.x + a.largura);
            if (trecho.y - a.y).abs() > altura * 0.5 || vao < -altura * 2.0 {
                linhas.push(std::mem::take(&mut atual));
            } else if vao > altura * 0.2 && !atual.ends_with(' ') && !trecho.texto.starts_with(' ') {
                atual.push(' ');
            }
        }
        atual.push_str(&trecho.texto);
        anterior = Some(trecho);
    }
    linhas.push(atual);
    linhas.retain_mut(|l| {
        *l = l.trim().to_owned();
        !l.is_empty()
    });
    linhas
}
