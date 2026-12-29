use cui_sys as sys;

use crate::Ui;
use crate::tokens::{Espaco, Medida};
use crate::ui::Fecho;

/// Superfície com borda para um grupo que precisa de limite real.
/// Nunca coloque um cartão dentro de outro.
#[must_use = "chame .mostrar(ui, ...)"]
#[derive(Default)]
pub struct Cartao {
    espaco: Espaco,
}

impl Cartao {
    pub fn novo() -> Self {
        Self { espaco: Espaco::M }
    }

    pub fn espaco(mut self, espaco: Espaco) -> Self {
        self.espaco = espaco;
        self
    }

    pub fn mostrar<R>(self, ui: &mut Ui, conteudo: impl FnOnce(&mut Ui) -> R) -> R {
        let opcoes = sys::cui_card_opts { width: Medida::Preencher.bruta(), gap: self.espaco.pontos(), ..Default::default() };
        // SAFETY: ctx e opções válidos; o Fecho encerra o cartão.
        unsafe { sys::cui_card_begin(ui.ctx(), &opcoes) };
        let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_card_end };
        conteudo(ui)
    }
}
