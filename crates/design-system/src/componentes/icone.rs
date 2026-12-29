use cui_sys as sys;

use crate::Ui;
use crate::tokens::{Cor, Icone};

/// Ícone de 16 pontos ao lado de um texto.
pub fn icone(ui: &mut Ui, icone: Icone, cor: Cor) {
    // SAFETY: ctx válido; o nome do ícone é estático.
    unsafe { sys::cui_icon(ui.ctx(), icone.ptr(), 16.0, cor.bruta()) }
}
