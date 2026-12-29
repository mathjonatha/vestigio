use std::borrow::Cow;

use cui_sys as sys;

use crate::Ui;
use crate::ui::de_direcao;

/// Árvore JSON que abre e fecha.
#[must_use = "chame .mostrar(ui)"]
pub struct VisorJson<'a> {
    id: &'a str,
    json: &'a str,
}

impl<'a> VisorJson<'a> {
    pub fn novo(id: &'a str, json: &'a str) -> Self {
        Self { id, json }
    }

    pub fn mostrar(self, ui: &mut Ui) {
        let opcoes = sys::cui_json_opts { expand_depth: 3, ..Default::default() };
        // SAFETY: ctx, textos e opções válidos.
        unsafe { sys::cui_json_view_ex(ui.ctx(), ui.c(self.id), ui.c(&escapar_direcao(self.json)), &opcoes) };
    }
}

/// `\u202e` diz o mesmo que o caractere cru, sem inverter o que se lê.
fn escapar_direcao(json: &str) -> Cow<'_, str> {
    if !json.contains(de_direcao) {
        return Cow::Borrowed(json);
    }
    Cow::Owned(json.chars().map(|c| if de_direcao(c) { format!("\\u{:04x}", u32::from(c)) } else { c.to_string() }).collect())
}
