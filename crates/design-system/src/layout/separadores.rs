use cui_sys as sys;

use crate::Ui;

/// Linha fina: horizontal em colunas, vertical em linhas.
pub fn separador(ui: &mut Ui) {
    // SAFETY: ctx é válido.
    unsafe { sys::cui_separator(ui.ctx()) }
}

/// Espaço flexível: empurra os próximos itens para o fim.
pub fn espacador(ui: &mut Ui) {
    // SAFETY: ctx é válido.
    unsafe { sys::cui_spacer(ui.ctx()) }
}
