use crate::Ui;
use crate::componentes::Texto;
use crate::layout::Caixa;
use crate::tokens::{Espaco, Medida};

/// Uma linha de configuração: o que é, à esquerda, e o controle, à direita. Na janela
/// estreita o controle vai para baixo. Várias vão num [`crate::componentes::Cartao`].
#[must_use = "chame .mostrar(ui, ...)"]
pub struct LinhaAjuste<'a> {
    nome: &'a str,
    apoio: &'a str,
}

impl<'a> LinhaAjuste<'a> {
    pub fn nova(nome: &'a str, apoio: &'a str) -> Self {
        Self { nome, apoio }
    }

    pub fn mostrar(self, ui: &mut Ui, controle: impl FnOnce(&mut Ui)) {
        let linha = if ui.estreita() { Caixa::coluna() } else { Caixa::linha() };
        linha.largura(Medida::Preencher).espaco(Espaco::M).mostrar(ui, |ui| {
            Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
                Texto::rotulo(self.nome).mostrar(ui);
                if !self.apoio.is_empty() {
                    Texto::secundario(self.apoio).mostrar(ui);
                }
            });
            Caixa::linha().espaco(Espaco::Xs).mostrar(ui, controle);
        });
    }
}
