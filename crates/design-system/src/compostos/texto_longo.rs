use std::borrow::Cow;

use crate::Ui;
use crate::componentes::{Botao, Texto, botao_copiar};
use crate::layout::Caixa;
use crate::tokens::{Espaco, Medida, Tamanho};

/// Caracteres mostrados com o texto fechado, e linhas.
const FECHADO: usize = 300;
const LINHAS: usize = 6;
/// Mais que isto deixa a tela lenta: o resto se vê copiando.
const ABERTO: usize = 20_000;

/// Um texto que pode ser enorme: quebra, expande e copia inteiro.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct TextoLongo<'a> {
    chave: &'a str,
    texto: &'a str,
    copiar: bool,
    letras: Option<usize>,
}

impl<'a> TextoLongo<'a> {
    /// `chave` separa os botões deste texto dos de outros.
    pub fn novo(chave: &'a str, texto: &'a str) -> Self {
        Self { chave, texto, copiar: true, letras: None }
    }

    /// Para quando já há um botão de copiar ao lado.
    pub fn sem_copiar(mut self) -> Self {
        self.copiar = false;
        self
    }

    /// Quantas letras cabem numa linha, quando o texto está numa coluna estreita.
    pub fn letras(mut self, letras: Option<usize>) -> Self {
        self.letras = letras;
        self
    }

    /// `true` quando o usuário pede para abrir ou fechar; quem guarda é a tela.
    pub fn mostrar(self, ui: &mut Ui, aberto: bool) -> bool {
        // O CUI só quebra em espaço: um endereço comprido alargaria a tela inteira.
        let maximo = self.letras.unwrap_or(((ui.area().0 - 480.0) / 8.0).clamp(28.0, 90.0) as usize);
        let Some(corte) = corte(self.texto, FECHADO, LINHAS) else {
            let inteiro = quebrar_palavras(self.texto, maximo);
            Texto::corpo(&inteiro).selecionavel().mostrar(ui);
            return false;
        };
        let mut trocou = false;
        ui.escopo(self.chave, |ui| {
            Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xs).mostrar(ui, |ui| {
                let visivel = if aberto { corte_em(self.texto, ABERTO) } else { &self.texto[..corte] };
                let fim = if visivel.len() < self.texto.len() { "…" } else { "" };
                Texto::corpo(&quebrar_palavras(&format!("{visivel}{fim}"), maximo)).selecionavel().mostrar(ui);
                Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
                    let rotulo =
                        if aberto { "Recolher".to_owned() } else { format!("Mostrar tudo ({} caracteres)", self.texto.chars().count()) };
                    trocou = Botao::ligacao(&rotulo).tamanho(Tamanho::Pequeno).mostrar(ui);
                    if self.copiar {
                        botao_copiar(ui, "copiar", self.texto);
                    }
                });
            });
        });
        trocou
    }
}

/// Só para mostrar: passa de linha nas palavras maiores que `maximo`. Quem copia deve
/// copiar o texto original.
pub fn quebrar_palavras(texto: &str, maximo: usize) -> Cow<'_, str> {
    if texto.split(char::is_whitespace).all(|p| p.chars().count() <= maximo) {
        return texto.into();
    }
    let mut saida = String::with_capacity(texto.len() + texto.len() / maximo);
    let mut seguidas = 0;
    for c in texto.chars() {
        seguidas = if c.is_whitespace() { 0 } else { seguidas + 1 };
        if seguidas > maximo {
            saida.push('\n');
            seguidas = 1;
        }
        saida.push(c);
    }
    saida.into()
}

/// Onde cortar o texto fechado, ou `None` se ele é curto.
fn corte(texto: &str, letras: usize, linhas: usize) -> Option<usize> {
    let por_letras = texto.char_indices().nth(letras).map(|(i, _)| i);
    let por_linhas = texto.match_indices('\n').nth(linhas - 1).map(|(i, _)| i);
    match (por_letras, por_linhas) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

fn corte_em(texto: &str, letras: usize) -> &str {
    texto.char_indices().nth(letras).map_or(texto, |(i, _)| &texto[..i])
}

#[cfg(test)]
mod testes {
    use super::{corte, quebrar_palavras};

    #[test]
    fn quebra_so_as_palavras_compridas() {
        assert_eq!(quebrar_palavras("um texto comum", 6), "um texto comum");
        assert_eq!(quebrar_palavras("ir abcdefgh já", 3), "ir abc\ndef\ngh já");
    }

    #[test]
    fn corta_por_letras_ou_por_linhas() {
        assert_eq!(corte("curto\nduas linhas", 300, 6), None);
        assert_eq!(corte(&"ç".repeat(301), 300, 6), Some(600));
        assert_eq!(corte("a\nb\nc\nd", 300, 3), Some(5));
    }
}
