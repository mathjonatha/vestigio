use cui_sys as sys;

use crate::Ui;

/// Escolha única entre 2 a 5 opções curtas, todas visíveis.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Segmentado<'a> {
    id: &'a str,
    itens: &'a [&'a str],
}

impl<'a> Segmentado<'a> {
    pub fn novo(id: &'a str, itens: &'a [&'a str]) -> Self {
        Self { id, itens }
    }

    /// Atualiza `atual` e devolve `true` quando a escolha muda.
    pub fn mostrar(self, ui: &mut Ui, atual: &mut usize) -> bool {
        let (itens, total) = ui.c_lista(self.itens);
        let mut indice = *atual as i32;
        // SAFETY: a lista tem `total` textos e vive até o fim do quadro.
        let mudou = unsafe { sys::cui_segmented_ex(ui.ctx(), ui.c(self.id), itens, total, &mut indice, core::ptr::null()) };
        *atual = usize::try_from(indice).unwrap_or(0);
        mudou
    }
}
