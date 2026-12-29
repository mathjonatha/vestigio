use cui_sys as sys;

use crate::Ui;
use crate::tokens::Tom;

/// Mensagem que aparece num canto e some: para o que aconteceu em segundo plano.
/// Para o resultado de um botão, mude o próprio botão.
#[must_use = "chame .enviar(ui)"]
pub struct Aviso<'a> {
    titulo: &'a str,
    tom: Tom,
    descricao: Option<&'a str>,
}

impl<'a> Aviso<'a> {
    pub fn novo(titulo: &'a str, tom: Tom) -> Self {
        Self { titulo, tom, descricao: None }
    }

    pub fn descricao(mut self, descricao: &'a str) -> Self {
        self.descricao = Some(descricao);
        self
    }

    /// Chame uma vez, no quadro em que aconteceu.
    pub fn enviar(self, ui: &mut Ui) {
        let opcoes = sys::cui_toast_opts { description: ui.c_opt(self.descricao), tone: self.tom.bruto(), ..Default::default() };
        // SAFETY: ctx, textos e opções válidos; o CUI copia os textos.
        unsafe { sys::cui_toast_ex(ui.ctx(), ui.c(self.titulo), &opcoes) };
    }
}
