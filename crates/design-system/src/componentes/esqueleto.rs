use cui_sys as sys;

use crate::Ui;
use crate::ui::Fecho;

/// O lugar do conteúdo que está carregando. Monte dentro dele, com [`linha_do_esqueleto`],
/// a forma que o conteúdo vai ter: um brilho só passa por todas as linhas.
pub fn esqueleto(ui: &mut Ui, conteudo: impl FnOnce(&mut Ui)) {
    // SAFETY: ctx válido; o Fecho encerra o grupo.
    unsafe { sys::cui_skeleton_group_begin_ex(ui.ctx(), &sys::cui_skeleton_group_opts { gap: 12.0, ..Default::default() }) };
    let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_skeleton_group_end };
    conteudo(ui);
}

/// Uma linha de texto que ainda não chegou. `parte` é quanto da largura ela ocupa, de 0 a 1.
pub fn linha_do_esqueleto(ui: &mut Ui, parte: f32) {
    let largura = sys::cui_size { kind: sys::CUI_SIZE_PERCENT, value: parte * 100.0 };
    // SAFETY: ctx válido.
    unsafe { sys::cui_skeleton(ui.ctx(), largura, 12.0) }
}
