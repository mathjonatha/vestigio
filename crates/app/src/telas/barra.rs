//! A barra do topo. Com a lateral aberta ela tem dois trechos, e a marca fica no da lateral.

use design_system::prelude::*;

use super::{Acao, procurar_arquivo};
use crate::NOME;
use crate::estado::{Estado, Situacao};

/// Feita por `ferramentas/gerar_icone.py`.
static MARCA: IconeDoApp = IconeDoApp { lado: 74, rgba: include_bytes!("../../recursos/marca-74.rgba") };

/// Tela inicial: a marca, "Conectar IA" e os botões da janela.
pub fn sem_lateral(ui: &mut Ui, estado: &mut Estado) {
    BarraTitulo::principal().marca_do_app(&MARCA, NOME).mostrar(ui, |ui| {
        espacador(ui);
        botoes_de_painel(ui, estado);
    });
}

pub fn sobre_lateral(ui: &mut Ui, estado: &mut Estado) {
    BarraTitulo::lateral().marca_do_app(&MARCA, NOME).mostrar(ui, |ui| {
        espacador(ui);
        botao_lateral(ui, estado);
    });
}

/// Traz as ações sobre o arquivo selecionado.
pub fn sobre_conteudo(ui: &mut Ui, estado: &mut Estado) -> Option<Acao> {
    let mut barra = BarraTitulo::principal();
    let sem_lateral = !estado.lateral_aberta || estado.itens.is_empty();
    if sem_lateral {
        barra = barra.marca_do_app(&MARCA, NOME);
    }
    barra.mostrar(ui, |ui| {
        if sem_lateral && !estado.itens.is_empty() {
            botao_lateral(ui, estado);
            if Botao::so_icone(Icone::ADICIONAR, "Adicionar arquivo").tamanho(Tamanho::Pequeno).mostrar(ui) {
                procurar_arquivo(ui, estado);
            }
        }
        espacador(ui);
        let painel = painel_aberto(estado);
        let acao = if painel { None } else { acoes_do_arquivo(ui, estado) };
        botoes_de_painel(ui, estado);
        acao
    })
}

pub fn painel_aberto(estado: &Estado) -> bool {
    estado.ia.aberto || estado.exportacao.aberto || estado.casos.aberto || estado.comparar.aberto || estado.ajustes.aberto
}

/// Entra em "Casos", "Exportar laudo" e "Conectar IA", e volta deles.
fn botoes_de_painel(ui: &mut Ui, estado: &mut Estado) {
    if painel_aberto(estado) {
        if botao(ui, Icone::VOLTAR, "Voltar") {
            estado.fechar_paineis();
        }
        return;
    }
    if estado.atualizacao.pronta().is_some() && Botao::primario("Atualizar").icone(Icone::ATUALIZAR).tamanho(Tamanho::Pequeno).mostrar(ui) {
        estado.pedir_reinicio();
    }
    if estado.prontos().next().is_some() && botao(ui, Icone::EXPORTAR, "Exportar laudo") {
        estado.abrir_exportacao();
    }
    if botao(ui, Icone::PASTA, "Casos") {
        estado.abrir_painel_casos();
    }
    // Na janela estreita não cabe: fica dentro de "Configurações".
    if !ui.estreita() && botao(ui, Icone::CONECTAR, "Conectar IA") {
        estado.abrir_ia();
    }
    if Botao::so_icone(Icone::AJUSTES, "Configurações").tamanho(Tamanho::Pequeno).mostrar(ui) {
        estado.abrir_ajustes();
    }
}

fn acoes_do_arquivo(ui: &mut Ui, estado: &Estado) -> Option<Acao> {
    let item = estado.item_atual()?;
    let mut acao = None;
    // Um laudo de arquivo que mudou no meio da análise precisa ser refeito.
    // O guardado num caso pode ser de antes de o arquivo mudar.
    if matches!(&item.situacao, Situacao::Pronto(r) if !r.laudo.inalterado || r.salvo_em.is_some())
        && botao_a_partir_de(ui, 1300.0, Icone::ATUALIZAR, "Analisar de novo")
    {
        acao = Some(Acao::AnalisarDeNovo);
    }
    // Só tira da lista: o arquivo continua no disco.
    let no_caso = estado.casos.atual.is_some() && matches!(item.situacao, Situacao::Pronto(_));
    if botao(ui, Icone::REMOVER, if no_caso { "Tirar do caso" } else { "Remover da lista" }) {
        acao = Some(Acao::Remover);
    }
    acao
}

/// Com pouco espaço, só o ícone. A barra divide a largura com a lista.
fn botao(ui: &mut Ui, icone: Icone, rotulo: &str) -> bool {
    botao_a_partir_de(ui, 1080.0, icone, rotulo)
}

fn botao_a_partir_de(ui: &mut Ui, largura: f32, icone: Icone, rotulo: &str) -> bool {
    let botao = if ui.area().0 < largura { Botao::so_icone(icone, rotulo) } else { Botao::discreto(rotulo).icone(icone) };
    botao.tamanho(Tamanho::Pequeno).mostrar(ui)
}

fn botao_lateral(ui: &mut Ui, estado: &mut Estado) {
    let dica = if estado.lateral_aberta { "Esconder lista" } else { "Mostrar lista" };
    if Botao::so_icone(Icone::PAINEL_LATERAL, dica).tamanho(Tamanho::Pequeno).mostrar(ui) {
        estado.lateral_aberta = !estado.lateral_aberta;
    }
}
