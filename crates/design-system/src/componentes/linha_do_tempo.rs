use cui_sys as sys;

use crate::Ui;
use crate::tokens::icone::ptr_opt;
use crate::tokens::{Icone, Tom};

/// Um acontecimento numa lista em ordem. O título quebra em várias linhas.
#[must_use = "chame .mostrar(ui)"]
pub struct ItemLinhaDoTempo<'a> {
    titulo: &'a str,
    descricao: Option<&'a str>,
    icone: Option<Icone>,
    tom: Tom,
    ultimo: bool,
}

impl<'a> ItemLinhaDoTempo<'a> {
    pub fn novo(titulo: &'a str) -> Self {
        Self { titulo, descricao: None, icone: None, tom: Tom::Neutro, ultimo: false }
    }

    pub fn descricao(mut self, descricao: &'a str) -> Self {
        self.descricao = Some(descricao);
        self
    }

    pub fn icone(mut self, icone: Icone) -> Self {
        self.icone = Some(icone);
        self
    }

    pub fn tom(mut self, tom: Tom) -> Self {
        self.tom = tom;
        self
    }

    /// O último não desenha a linha até o próximo.
    pub fn ultimo(mut self, ultimo: bool) -> Self {
        self.ultimo = ultimo;
        self
    }

    pub fn mostrar(self, ui: &mut Ui) {
        let opcoes = sys::cui_timeline_opts {
            description: self.descricao.map_or(core::ptr::null(), |d| ui.lido(d)),
            icon: ptr_opt(self.icone),
            tone: self.tom.bruto(),
            last: self.ultimo,
            ..Default::default()
        };
        // SAFETY: ctx, textos e opções válidos.
        unsafe { sys::cui_timeline_item_ex(ui.ctx(), ui.lido(self.titulo), &opcoes) }
    }
}
