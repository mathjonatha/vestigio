use cui_sys as sys;

use crate::Ui;
use crate::tokens::{Icone, Tom};
use crate::ui::Fecho;

/// Barra fina no pé da janela, para estado e contagens.
pub struct BarraEstado<'u, 'q> {
    ui: &'u mut Ui<'q>,
}

impl BarraEstado<'_, '_> {
    pub fn mostrar(ui: &mut Ui, conteudo: impl FnOnce(&mut BarraEstado)) {
        // SAFETY: ctx válido; o Fecho encerra a barra.
        unsafe { sys::cui_status_bar_begin(ui.ctx(), c"barra-estado".as_ptr(), core::ptr::null()) };
        let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_status_bar_end };
        conteudo(&mut BarraEstado { ui });
    }

    pub fn texto(&mut self, texto: &str, icone: Icone, tom: Tom) {
        let opcoes = sys::cui_status_item_opts { icon: icone.ptr(), tone: tom.bruto(), ..Default::default() };
        // SAFETY: ctx, texto e opções válidos.
        unsafe { sys::cui_status_bar_text_ex(self.ui.ctx(), self.ui.c(texto), &opcoes) }
    }

    /// O que vier depois fica à direita.
    pub fn espacador(&mut self) {
        // SAFETY: ctx válido.
        unsafe { sys::cui_status_bar_spacer(self.ui.ctx()) }
    }
}
