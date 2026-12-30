use crate::Ui;
use crate::componentes::{Botao, Texto};
use crate::layout::{Caixa, separador};
use crate::tokens::{Espaco, Icone, Medida, Tamanho};

/// O alto de uma tela, que não rola com o conteúdo: "Voltar" à esquerda, título, apoio e as
/// ações da tela. Ponha a [`crate::layout::Rolagem`] logo depois, na mesma coluna.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Topo<'a> {
    titulo: &'a str,
    apoio: &'a str,
}

impl<'a> Topo<'a> {
    pub fn novo(titulo: &'a str, apoio: &'a str) -> Self {
        Self { titulo, apoio }
    }

    /// `true` no quadro em que o usuário pediu para voltar.
    pub fn mostrar(self, ui: &mut Ui, acoes: impl FnOnce(&mut Ui)) -> bool {
        let mut voltou = false;
        let estreita = ui.estreita();
        Caixa::coluna().largura(Medida::Preencher).margem(Espaco::L).margem_vertical(Espaco::M).espaco(Espaco::S).mostrar(ui, |ui| {
            Caixa::linha().mostrar(ui, |ui| {
                voltou = Botao::novo("Voltar").icone(Icone::VOLTAR).tamanho(Tamanho::Pequeno).mostrar(ui);
            });
            let linha = if estreita { Caixa::coluna() } else { Caixa::linha() };
            linha.largura(Medida::Preencher).espaco(Espaco::S).mostrar(ui, |ui| {
                Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
                    Texto::titulo(self.titulo).mostrar(ui);
                    Texto::secundario(self.apoio).mostrar(ui);
                });
                acoes(ui);
            });
        });
        separador(ui);
        voltou
    }
}

/// O pé de uma tela de tarefa, que não rola: diz o que falta ou o que vai acontecer e traz a
/// ação principal, sempre à vista.
pub fn rodape(ui: &mut Ui, situacao: &str, acao: impl FnOnce(&mut Ui)) {
    separador(ui);
    let linha = if ui.estreita() { Caixa::coluna() } else { Caixa::linha() };
    linha.largura(Medida::Preencher).margem(Espaco::L).margem_vertical(Espaco::S).espaco(Espaco::S).mostrar(ui, |ui| {
        Texto::secundario(situacao).mostrar(ui);
        Caixa::linha().mostrar(ui, acao);
    });
}
