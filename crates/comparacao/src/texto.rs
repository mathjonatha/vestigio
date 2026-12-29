//! Palavras e sequências de palavras: a base para medir e mostrar o que é comum.

use std::collections::HashSet;

/// Palavras de cada sequência comparada.
pub(crate) const PALAVRAS: usize = 3;

/// Palavras em minúsculas, só com letras e algarismos: pontuação, quebra de linha e
/// espaçamento não são conteúdo.
pub(crate) fn palavras(texto: &str) -> Vec<String> {
    texto.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).map(str::to_lowercase).collect()
}

/// Cada sequência de [`PALAVRAS`] palavras. Um texto mais curto vale como uma sequência só.
pub(crate) fn sequencias(palavras: &[String]) -> HashSet<String> {
    if palavras.len() < PALAVRAS {
        return (!palavras.is_empty()).then(|| palavras.join(" ")).into_iter().collect();
    }
    palavras.windows(PALAVRAS).map(|j| j.join(" ")).collect()
}

/// Junta em trechos as palavras cobertas pelas sequências escolhidas.
pub(crate) fn trechos(palavras: &[String], escolhida: impl Fn(&str) -> bool, maximo: usize) -> Vec<String> {
    let mut coberta = vec![false; palavras.len()];
    for (i, janela) in palavras.windows(PALAVRAS).enumerate() {
        if escolhida(&janela.join(" ")) {
            coberta[i..i + PALAVRAS].fill(true);
        }
    }
    let mut saida = Vec::new();
    let mut atual: Vec<&str> = Vec::new();
    for (palavra, coberta) in palavras.iter().zip(coberta) {
        if coberta {
            atual.push(palavra);
        } else if !atual.is_empty() {
            saida.push(std::mem::take(&mut atual).join(" "));
        }
    }
    if !atual.is_empty() {
        saida.push(atual.join(" "));
    }
    saida.truncate(maximo);
    saida
}
