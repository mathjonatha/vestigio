use cui_sys as sys;

use crate::Ui;

/// Lista das seções de uma página longa: acompanha a leitura e leva à seção clicada.
#[must_use = "chame .mostrar(ui)"]
pub struct Sumario<'a> {
    rolagem: &'a str,
    itens: &'a [(String, String)],
}

impl<'a> Sumario<'a> {
    /// `itens` são título e marco. Mostre no mesmo escopo da [`crate::layout::Rolagem`] de
    /// nome `rolagem`. No máximo 64.
    pub fn novo(rolagem: &'a str, itens: &'a [(String, String)]) -> Self {
        Self { rolagem, itens }
    }

    pub fn mostrar(self, ui: &mut Ui) {
        let itens: Vec<_> = self
            .itens
            .iter()
            .take(64)
            .map(|(titulo, marco)| sys::cui_toc_item { title: ui.lido(titulo), anchor: ui.c(marco), level: 0 })
            .collect();
        // SAFETY: ctx e textos válidos; o CUI lê `itens` só durante a chamada.
        unsafe { sys::cui_toc(ui.ctx(), ui.c(self.rolagem), itens.as_ptr(), itens.len() as i32) };
    }
}

/// O ponto a que um item do [`Sumario`] leva. Ponha logo antes do título da seção; o nome
/// precisa ser único na janela.
pub fn marco_do_sumario(ui: &mut Ui, nome: &str) {
    // SAFETY: ctx e texto válidos.
    unsafe { sys::cui_toc_anchor(ui.ctx(), ui.c(nome)) }
}
