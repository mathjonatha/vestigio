use cui_sys as sys;

use crate::Ui;

/// As diferenças entre dois textos, linha a linha; lado a lado se couber. A altura
/// acompanha as linhas, até um teto.
#[must_use = "chame .mostrar(ui)"]
pub struct ComparadorTexto<'a> {
    id: &'a str,
    antes: (&'a str, &'a str),
    depois: (&'a str, &'a str),
}

impl<'a> ComparadorTexto<'a> {
    /// Cada lado é o título e o texto.
    pub fn novo(id: &'a str, antes: (&'a str, &'a str), depois: (&'a str, &'a str)) -> Self {
        Self { id, antes, depois }
    }

    pub fn mostrar(self, ui: &mut Ui) {
        let opcoes = sys::cui_diff_opts {
            old_title: ui.lido(self.antes.0),
            new_title: ui.lido(self.depois.0),
            ignore_eol: true,
            ..Default::default()
        };
        // SAFETY: os textos vivem até o fim do quadro, e o CUI os copia.
        unsafe {
            sys::cui_diff_view_ex(ui.ctx(), ui.c(self.id), ui.lido(self.antes.1), ui.lido(self.depois.1), &opcoes);
        }
    }
}
