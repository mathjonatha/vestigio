use cui_sys as sys;

use crate::Ui;
use crate::layout::Revelar;
use crate::tokens::{Espaco, Medida};
use crate::ui::Fecho;

/// Área que rola na vertical. Ocupa a altura que sobrar no pai.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Rolagem<'a> {
    id: &'a str,
    margem: Espaco,
    espaco: Espaco,
    revelar: Option<&'a mut Revelar>,
}

impl<'a> Rolagem<'a> {
    pub fn nova(id: &'a str) -> Self {
        Self { id, margem: Espaco::Zero, espaco: Espaco::Zero, revelar: None }
    }

    pub fn margem(mut self, espaco: Espaco) -> Self {
        self.margem = espaco;
        self
    }

    pub fn espaco(mut self, espaco: Espaco) -> Self {
        self.espaco = espaco;
        self
    }

    /// Rola até a âncora pedida em `revelar`.
    pub fn revelar(mut self, revelar: &'a mut Revelar) -> Self {
        self.revelar = Some(revelar);
        self
    }

    pub fn mostrar<R>(self, ui: &mut Ui, conteudo: impl FnOnce(&mut Ui) -> R) -> R {
        let opcoes = sys::cui_scroll_opts {
            id: ui.c(self.id),
            width: Medida::Preencher.bruta(),
            pad: self.margem.pontos(),
            gap: self.espaco.pontos(),
            fade_edges: true,
            ..Default::default()
        };
        // SAFETY: ctx e opções válidos; o Fecho encerra a área.
        unsafe { sys::cui_scroll_begin(ui.ctx(), &opcoes) };
        let fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_scroll_end };
        let Some(revelar) = self.revelar else { return conteudo(ui) };
        ui.procurada = revelar.alvo().map(str::to_owned);
        ui.achada = None;
        let resultado = conteudo(ui);
        ui.procurada = None;
        // Revela-se depois de fechar a área, no mesmo escopo em que ela foi nomeada.
        drop(fecho);
        if let Some(caixa) = ui.achada.take() {
            // SAFETY: ctx e texto válidos; o id é de uma caixa deste quadro.
            unsafe { sys::cui_scroll_reveal(ui.ctx(), ui.c(self.id), caixa) };
        }
        if revelar.passar() {
            // SAFETY: ctx válido.
            unsafe { sys::cui_request_redraw(ui.ctx()) };
        }
        resultado
    }
}
