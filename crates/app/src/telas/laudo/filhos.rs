//! Os arquivos que o analisado carrega, cada um com os dados dele.

use design_system::prelude::*;
use nucleo::Laudo;
use relatorio::leitura::{self, Ramo};

use crate::partes::tabela_dados;
use crate::vista_laudo::VistaLaudo;

/// Arquivos com dados mostrados antes de pedir o resto.
const FECHADOS: usize = 20;

pub fn mostrar(ui: &mut Ui, laudo: &Laudo, prefixo: &str, vista: &mut VistaLaudo) {
    if laudo.filhos.is_empty() {
        return;
    }
    let ramos = leitura::filhos(laudo);
    let chave = format!("{prefixo}#filhos");
    let aberto = vista.abertos.contains(&chave);
    let visiveis: Vec<&Ramo> = match aberto {
        true => ramos.iter().collect(),
        false => ramos.iter().filter(|r| r.com_dados).take(FECHADOS).collect(),
    };
    Secao::nova(&format!("Arquivos de dentro: {}", ramos.len()), Icone::PASTA_ABERTA).mostrar(ui, |ui| {
        Texto::secundario(leitura::SOBRE_OS_FILHOS).mostrar(ui);
        for ramo in &visiveis {
            ui.escopo(&ramo.posicao.to_string(), |ui| um(ui, laudo, ramo, prefixo, vista));
        }
        let recolhidos = ramos.len() - visiveis.len();
        if aberto || recolhidos > 0 {
            let rotulo = if aberto { "Mostrar menos".to_owned() } else { format!("Mostrar os outros {recolhidos}") };
            let clicado = ui.escopo(&chave, |ui| {
                let mut clicado = false;
                Caixa::linha().mostrar(ui, |ui| clicado = Botao::discreto(&rotulo).tamanho(Tamanho::Pequeno).mostrar(ui));
                clicado
            });
            if clicado {
                vista.alternar(&chave);
            }
        }
    });
}

fn um(ui: &mut Ui, laudo: &Laudo, ramo: &Ramo, prefixo: &str, vista: &mut VistaLaudo) {
    let filho = ramo.filho;
    let maximo = ((ui.area().0 - 480.0) / 8.0).clamp(28.0, 90.0) as usize;
    Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
        // O recuo da árvore vai no texto: a tabela abaixo usa a largura toda.
        let recuo = "› ".repeat(ramo.nivel.min(4));
        Texto::rotulo(&quebrar_palavras(&format!("{recuo}{}", leitura::titulo_do_filho(filho)), maximo)).mostrar(ui);
        Texto::legenda(&quebrar_palavras(&leitura::sobre_o_filho(laudo, filho), maximo)).mostrar(ui);
        Caixa::linha().espaco(Espaco::Xs).mostrar(ui, |ui| {
            let curto: String = filho.sha256.chars().take(16).collect();
            Texto::legenda(&format!("SHA-256 {curto}…")).mostrar(ui);
            botao_copiar(ui, "sha", &filho.sha256);
        });
        if !filho.dados.is_empty() {
            let dados = leitura::juntar(&filho.dados);
            tabela_dados(ui, "dados", &dados, &format!("{prefixo}#f{}", ramo.posicao), vista);
        }
    });
}
