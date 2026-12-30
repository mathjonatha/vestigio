//! O que se faz com um arquivo da lista, igual no alto do laudo e no botão direito da lista.

use design_system::dialogos::mostrar_na_pasta;
use design_system::prelude::*;

use crate::estado::{Estado, Item, Situacao};

#[derive(Clone, Copy)]
pub enum Acao {
    Comparar,
    Exportar,
    Cancelar,
    AnalisarDeNovo,
    AbrirPasta,
    Remover,
}

/// As ações secundárias, dentro de um menu.
pub fn itens(menu: &mut ItensDoMenu, item: &Item, ha_caso: bool) -> Option<Acao> {
    let mut acao = None;
    if matches!(item.situacao, Situacao::Analisando) {
        if menu.item("Cancelar análise", Icone::FECHAR) {
            acao = Some(Acao::Cancelar);
        }
    } else if menu.item("Analisar de novo", Icone::ATUALIZAR) {
        acao = Some(Acao::AnalisarDeNovo);
    }
    if menu.item("Abrir pasta do arquivo", Icone::PASTA_ABERTA) {
        acao = Some(Acao::AbrirPasta);
    }
    menu.separador();
    // Só tira da lista: o arquivo continua no disco.
    let no_caso = ha_caso && matches!(item.situacao, Situacao::Pronto(_));
    if menu.perigo(if no_caso { "Tirar do caso" } else { "Remover da lista" }, Icone::REMOVER) {
        acao = Some(Acao::Remover);
    }
    acao
}

/// Faz o que foi pedido sobre o arquivo `indice`, depois de desenhar a tela.
pub fn aplicar(estado: &mut Estado, indice: usize, acao: Acao) {
    match acao {
        Acao::Cancelar => estado.cancelar(indice),
        Acao::AnalisarDeNovo => estado.analisar_de_novo(indice),
        Acao::Remover => estado.pedir_remocao(indice),
        Acao::Comparar => {
            estado.selecionado = Some(indice);
            estado.abrir_comparacao();
        }
        Acao::Exportar => {
            estado.selecionado = Some(indice);
            estado.abrir_exportacao();
        }
        Acao::AbrirPasta => {
            let Some(caminho) = estado.itens.get(indice).map(|i| i.caminho.clone()) else { return };
            let abriu = mostrar_na_pasta(&caminho);
            estado.vista.sem_pasta = (!abriu).then(|| caminho.display().to_string());
            if !abriu {
                estado.selecionar(indice);
            }
        }
    }
}
