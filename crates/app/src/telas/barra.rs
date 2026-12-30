//! A barra do topo: a marca e o que é do app inteiro. As ações sobre um arquivo ficam no
//! conteúdo, junto dele.

use design_system::prelude::*;

use super::lateral;
use crate::NOME;
use crate::estado::{Estado, Tela};

/// Feita por `ferramentas/gerar_icone.py`.
static MARCA: IconeDoApp = IconeDoApp { lado: 74, rgba: include_bytes!("../../recursos/marca-74.rgba") };

/// O botão da navegação fica sempre na ponta esquerda, com ela aberta ou escondida.
pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    let atualizar = estado.atualizacao.pronta().is_some();
    let reserva = if atualizar { 150.0 } else { 30.0 };
    BarraTitulo::principal().marca_do_app(&MARCA, NOME).reservar_a_direita(reserva).mostrar_centrada(ui, |ui, lado| {
        if lado == Lado::Esquerda {
            botao_lateral(ui, estado);
            return;
        }
        if atualizar && Botao::novo("Atualizar").icone(Icone::ATUALIZAR).tamanho(Tamanho::Pequeno).mostrar(ui) {
            estado.pedir_reinicio();
        }
        let nos_ajustes = estado.tela() == Tela::Ajustes;
        if Botao::so_icone(Icone::AJUSTES, "Configurações").tamanho(Tamanho::Pequeno).selecionado(nos_ajustes).mostrar(ui) {
            estado.ir_para(if nos_ajustes { Tela::Arquivos } else { Tela::Ajustes });
        }
    });
}

fn botao_lateral(ui: &mut Ui, estado: &mut Estado) {
    let dica = if lateral::fixa(ui, estado) { "Esconder navegação" } else { "Mostrar navegação" };
    if Botao::so_icone(Icone::PAINEL_LATERAL, dica).tamanho(Tamanho::Pequeno).mostrar(ui) {
        if ui.estreita() {
            estado.gaveta = !estado.gaveta;
        } else {
            estado.lateral_aberta = !estado.lateral_aberta;
        }
    }
}
