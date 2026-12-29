use cui_sys as sys;

use crate::Ui;

/// Botão de ícone que copia `texto` e confirma no próprio lugar.
pub fn botao_copiar(ui: &mut Ui, id: &str, texto: &str) {
    // SAFETY: ctx e textos válidos.
    unsafe { sys::cui_copy_button(ui.ctx(), ui.c(id), ui.c(texto)) };
}
