use design_system::prelude::*;

use super::Acao;
use crate::estado::{Item, Situacao};

/// O arquivo selecionado enquanto não há laudo: em análise, com falha ou cancelado.
pub fn mostrar(ui: &mut Ui, item: &Item) -> Option<Acao> {
    let (icone, titulo, descricao) = match &item.situacao {
        Situacao::Analisando => (Icone::ARQUIVO, "Analisando o arquivo", "Arquivos grandes podem demorar."),
        Situacao::Falhou(motivo) => (Icone::ERRO, "O arquivo não pôde ser analisado", motivo.as_str()),
        Situacao::Cancelado => (Icone::CANCELADO, "Análise cancelada", "Nenhum laudo foi gerado para este arquivo."),
        Situacao::Pronto(_) => return None,
    };
    // A frase começa com maiúscula, e um caminho sem espaços não sai do quadro.
    let descricao = quebrar_palavras(&maiuscula(descricao), 30).into_owned();
    let mut acao = None;
    Caixa::coluna().preencher().margem(Espaco::L).espaco(Espaco::L).mostrar(ui, |ui| {
        Cabecalho::novo(&item.nome(), &item.caminho.to_string_lossy()).sem_acoes(ui);
        Caixa::coluna().preencher().alinhar(Alinhar::Centro).distribuir(Distribuir::Centro).mostrar(ui, |ui| {
            EstadoVazio::novo(icone, titulo, &descricao).mostrar(ui);
            // O botão fica fora do `EstadoVazio`: o dele é sempre principal e com o ícone de adicionar.
            if matches!(item.situacao, Situacao::Analisando) {
                if Botao::novo("Cancelar análise").icone(Icone::FECHAR).mostrar(ui) {
                    acao = Some(Acao::Cancelar);
                }
            } else if Botao::novo("Analisar de novo").icone(Icone::ATUALIZAR).mostrar(ui) {
                acao = Some(Acao::AnalisarDeNovo);
            }
        });
    });
    acao
}

fn maiuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map(|primeira| primeira.to_uppercase().chain(letras).collect()).unwrap_or_default()
}
