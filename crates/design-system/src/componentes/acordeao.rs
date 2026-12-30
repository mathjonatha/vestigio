use cui_sys as sys;

use crate::Ui;
use crate::ui::Fecho;

/// Seção que abre e fecha no próprio título, para o que só interessa a parte dos leitores.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Acordeao<'a> {
    titulo: &'a str,
}

impl<'a> Acordeao<'a> {
    pub fn novo(titulo: &'a str) -> Self {
        Self { titulo }
    }

    pub fn mostrar(self, ui: &mut Ui, aberto: &mut bool, conteudo: impl FnOnce(&mut Ui)) {
        // SAFETY: ctx, texto e `aberto` válidos. O fim só é chamado quando o começo devolve true.
        if !unsafe { sys::cui_accordion_begin(ui.ctx(), ui.c(self.titulo), aberto) } {
            return;
        }
        let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_accordion_end };
        conteudo(ui);
    }
}
