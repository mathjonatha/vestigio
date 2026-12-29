use crate::Ui;
use crate::componentes::Texto;
use crate::layout::Caixa;
use crate::tokens::{Espaco, Medida};

/// Topo de uma tela: título, apoio e as ações à direita.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Cabecalho<'a> {
    titulo: &'a str,
    apoio: &'a str,
}

impl<'a> Cabecalho<'a> {
    pub fn novo(titulo: &'a str, apoio: &'a str) -> Self {
        Self { titulo, apoio }
    }

    pub fn mostrar(self, ui: &mut Ui, acoes: impl FnOnce(&mut Ui)) {
        Caixa::linha().largura(Medida::Preencher).espaco(Espaco::M).mostrar(ui, |ui| {
            self.textos(ui);
            acoes(ui);
        });
    }

    /// Sem ações o texto não divide a linha com ninguém e acompanha a largura do pai,
    /// quebrando até no meio de um caminho sem espaços. Use este com nome de arquivo.
    pub fn sem_acoes(self, ui: &mut Ui) {
        self.textos(ui);
    }

    fn textos(&self, ui: &mut Ui) {
        Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
            Texto::titulo(self.titulo).mostrar(ui);
            Texto::secundario(self.apoio).mostrar(ui);
        });
    }
}
