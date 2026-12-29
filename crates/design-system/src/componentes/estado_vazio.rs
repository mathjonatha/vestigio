use cui_sys as sys;

use crate::Ui;
use crate::tokens::Icone;

/// O que mostrar onde ainda não há nada: ícone, título, ajuda e ação.
#[must_use = "chame .mostrar(ui)"]
pub struct EstadoVazio<'a> {
    icone: Icone,
    titulo: &'a str,
    descricao: &'a str,
    acao: Option<&'a str>,
}

impl<'a> EstadoVazio<'a> {
    pub fn novo(icone: Icone, titulo: &'a str, descricao: &'a str) -> Self {
        Self { icone, titulo, descricao, acao: None }
    }

    pub fn acao(mut self, rotulo: &'a str) -> Self {
        self.acao = Some(rotulo);
        self
    }

    /// `true` no quadro em que a ação foi acionada.
    pub fn mostrar(self, ui: &mut Ui) -> bool {
        let opcoes = sys::cui_empty_opts {
            icon: self.icone.ptr(),
            description: ui.lido(self.descricao),
            action: ui.c_opt(self.acao),
            ..Default::default()
        };
        // SAFETY: ctx, textos e opções válidos.
        unsafe { sys::cui_empty_state_ex(ui.ctx(), ui.c(self.titulo), &opcoes) }
    }
}
