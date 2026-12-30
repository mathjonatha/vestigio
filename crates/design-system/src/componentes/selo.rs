use cui_sys as sys;

use crate::Ui;
use crate::tokens::icone::ptr_opt;
use crate::tokens::{Icone, Tamanho, Tom};

/// Etiqueta curta de estado, ao lado do que ela descreve.
#[must_use = "chame .mostrar(ui)"]
pub struct Selo<'a> {
    texto: &'a str,
    tom: Tom,
    icone: Option<Icone>,
}

impl<'a> Selo<'a> {
    pub fn novo(texto: &'a str, tom: Tom) -> Self {
        Self { texto, tom, icone: None }
    }

    pub fn icone(mut self, icone: Icone) -> Self {
        self.icone = Some(icone);
        self
    }

    pub fn mostrar(self, ui: &mut Ui) {
        let opcoes =
            sys::cui_badge_opts { tone: self.tom.bruto(), icon: ptr_opt(self.icone), size: Tamanho::Medio.bruto(), ..Default::default() };
        // SAFETY: ctx, texto e opções válidos.
        unsafe { sys::cui_badge_ex(ui.ctx(), ui.lido(self.texto), &opcoes) }
    }
}

/// As teclas de um atalho, cada uma na sua caixa. Separe com espaço: "Ctrl O".
pub fn teclas(ui: &mut Ui, atalho: &str) {
    // SAFETY: ctx e texto válidos.
    unsafe { sys::cui_kbd(ui.ctx(), ui.c(atalho)) }
}
