use cui_sys as sys;

use crate::Ui;

/// Troca entre vistas do mesmo conteúdo.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Abas<'a> {
    id: &'a str,
    itens: &'a [&'a str],
}

impl<'a> Abas<'a> {
    pub fn novas(id: &'a str, itens: &'a [&'a str]) -> Self {
        Self { id, itens }
    }

    /// Atualiza `atual` e devolve `true` quando a aba muda.
    pub fn mostrar(self, ui: &mut Ui, atual: &mut usize) -> bool {
        let (itens, total) = ui.c_lista(self.itens);
        let mut indice = *atual as i32;
        // SAFETY: a lista tem `total` textos e vive até o fim do quadro.
        let mudou = unsafe { sys::cui_tabs_ex(ui.ctx(), ui.c(self.id), itens, total, &mut indice, core::ptr::null()) };
        *atual = usize::try_from(indice).unwrap_or(0);
        mudou
    }
}
