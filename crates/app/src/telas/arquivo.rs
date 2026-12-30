//! O arquivo selecionado: o alto da tela, que não rola, e o laudo ou o que o impede.

use design_system::prelude::*;

use super::acoes::{self, Acao};
use super::{lateral, laudo, situacao};
use crate::estado::{Estado, Item, Situacao};

/// Largura do conteúdo a partir da qual o sumário do laudo cabe ao lado.
const COM_SUMARIO: f32 = 900.0;

/// O que ocupam lado a lado "Comparar", "Exportar" e "Mais ações", e o que "Ir para" soma.
const BOTOES: f32 = 280.0;
const IR_PARA: f32 = 125.0;

pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    let Some(indice) = estado.selecionado.filter(|&i| i < estado.itens.len()) else { return };
    let lateral = if lateral::fixa(ui, estado) { lateral::LARGURA } else { 0.0 };
    let largura = ui.area().0 - lateral;
    let com_sumario = largura >= COM_SUMARIO;
    let mut aba = estado.aba;
    let mut vista = std::mem::take(&mut estado.vista);
    vista.largura = if com_sumario && aba == 0 { largura - laudo::SUMARIO } else { largura };
    let item = &estado.itens[indice];
    vista.aviso.clone_from(&item.aviso);
    vista.procurando = estado.procurando.contains(&item.id());
    let ha_caso = estado.casos.atual.is_some();
    let mut acao = None;
    let caminho = item.caminho.to_string_lossy();
    // A rolagem de cada arquivo é própria.
    ui.escopo(&caminho, |ui| {
        Caixa::coluna().largura(Medida::Preencher).margem(Espaco::L).margem_vertical(Espaco::M).espaco(Espaco::S).mostrar(ui, |ui| {
            let estreita = ui.estreita();
            let com_ir_para = aba == 0 && !com_sumario;
            let para_os_botoes = match item.situacao {
                Situacao::Pronto(_) if com_ir_para => BOTOES + IR_PARA,
                Situacao::Pronto(_) => BOTOES,
                _ => 40.0,
            };
            // Sem um teto, um nome comprido sem espaços empurraria os botões para fora.
            let para_o_nome = if estreita { largura - 48.0 } else { largura - 60.0 - para_os_botoes };
            let linha = if estreita { Caixa::coluna() } else { Caixa::linha().alinhar(Alinhar::Inicio) };
            linha.largura(Medida::Preencher).espaco(Espaco::S).mostrar(ui, |ui| {
                Caixa::coluna().largura(Medida::Preencher).largura_maxima(para_o_nome).mostrar(ui, |ui| {
                    Cabecalho::novo(&item.nome(), &caminho).sem_acoes(ui);
                });
                let botoes_da_tela = match estreita {
                    true => Caixa::linha(),
                    false => Caixa::linha().largura(Medida::Pontos(para_os_botoes)).distribuir(Distribuir::Fim),
                };
                botoes_da_tela.espaco(Espaco::Xs).mostrar(ui, |ui| {
                    if let Situacao::Pronto(r) = &item.situacao
                        && com_ir_para
                    {
                        laudo::ir_para(ui, &r.laudo, &mut vista);
                    }
                    acao = botoes(ui, item, ha_caso);
                });
            });
            if vista.sem_pasta.as_deref() == Some(&*caminho) {
                Alerta::novo("A pasta não foi aberta", Tom::Atencao)
                    .descricao("O arquivo não está mais nesse lugar, ou é de rede.")
                    .mostrar(ui);
            }
            if matches!(item.situacao, Situacao::Pronto(_)) {
                laudo::abas(ui, &mut aba);
            }
        });
        match &item.situacao {
            Situacao::Pronto(resultado) => laudo::mostrar(ui, resultado, &mut aba, &mut vista, com_sumario),
            _ => acao = acao.or(situacao::mostrar(ui, item)),
        }
    });
    estado.aba = aba;
    estado.vista = vista;
    if std::mem::take(&mut estado.vista.quer_refazer) {
        acao = Some(Acao::AnalisarDeNovo);
    }
    if let Some(busca) = estado.vista.quer_procurar.take() {
        estado.pedir_historico(busca);
    }
    if let Some(acao) = acao {
        acoes::aplicar(estado, indice, acao);
    }
}

fn botoes(ui: &mut Ui, item: &Item, ha_caso: bool) -> Option<Acao> {
    let mut acao = None;
    if matches!(item.situacao, Situacao::Pronto(_)) {
        if Botao::novo("Comparar").icone(Icone::COMPARAR).dica("Comparar com outro arquivo (Ctrl+D)").mostrar(ui) {
            acao = Some(Acao::Comparar);
        }
        if Botao::novo("Exportar").icone(Icone::EXPORTAR).dica("Exportar o laudo em PDF ou planilha (Ctrl+E)").mostrar(ui) {
            acao = Some(Acao::Exportar);
        }
    }
    Menu::so_icone(Icone::MAIS, "Mais ações").mostrar(ui, |menu| {
        if let Some(a) = acoes::itens(menu, item, ha_caso) {
            acao = Some(a);
        }
    });
    acao
}
