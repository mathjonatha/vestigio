use design_system::prelude::*;

use super::acoes::Acao;
use crate::estado::{Item, Situacao};

/// O arquivo selecionado enquanto não há laudo: em análise, com falha ou cancelado.
pub fn mostrar(ui: &mut Ui, item: &Item) -> Option<Acao> {
    let (icone, titulo, descricao) = match &item.situacao {
        Situacao::Analisando => return analisando(ui),
        Situacao::Falhou(motivo) => (Icone::ERRO, "O arquivo não pôde ser analisado", motivo.as_str()),
        Situacao::Cancelado => (Icone::CANCELADO, "Análise cancelada", "Nenhum laudo foi gerado para este arquivo."),
        Situacao::Pronto(_) => return None,
    };
    // A frase começa com maiúscula, e um caminho sem espaços não sai do quadro.
    let descricao = quebrar_palavras(&maiuscula(descricao), 30).into_owned();
    let mut acao = None;
    Caixa::coluna().preencher().margem(Espaco::L).alinhar(Alinhar::Centro).distribuir(Distribuir::Centro).mostrar(ui, |ui| {
        EstadoVazio::novo(icone, titulo, &descricao).mostrar(ui);
        // O botão fica fora do `EstadoVazio`: o dele é sempre principal e com o ícone de adicionar.
        if Botao::novo("Analisar de novo").icone(Icone::ATUALIZAR).mostrar(ui) {
            acao = Some(Acao::AnalisarDeNovo);
        }
    });
    acao
}

/// O lugar do laudo que está sendo feito, na forma que ele vai ter.
fn analisando(ui: &mut Ui) -> Option<Acao> {
    let mut acao = None;
    Caixa::coluna().preencher().margem(Espaco::L).espaco(Espaco::L).mostrar(ui, |ui| {
        Caixa::linha().espaco(Espaco::S).quebrar().mostrar(ui, |ui| {
            giro(ui);
            Texto::corpo("Analisando o arquivo. Os grandes podem demorar.").uma_linha().mostrar(ui);
            if Botao::novo("Cancelar análise").tamanho(Tamanho::Pequeno).mostrar(ui) {
                acao = Some(Acao::Cancelar);
            }
        });
        for larguras in [[0.25, 0.9, 0.7], [0.3, 0.6, 0.8], [0.2, 0.75, 0.5]] {
            esqueleto(ui, |ui| {
                for parte in larguras {
                    linha_do_esqueleto(ui, parte);
                }
            });
        }
    });
    acao
}

fn maiuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map(|primeira| primeira.to_uppercase().chain(letras).collect()).unwrap_or_default()
}
