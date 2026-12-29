use cui_sys as sys;

use crate::Ui;
use crate::componentes::Textura;
use crate::tokens::Medida;

/// Duas imagens de mesma proporção, uma sobre a outra, com um divisor que se arrasta.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct ComparadorImagens<'a> {
    id: &'a str,
    antes: (&'a Textura, &'a str),
    depois: (&'a Textura, &'a str),
}

impl<'a> ComparadorImagens<'a> {
    pub fn novo(id: &'a str, antes: (&'a Textura, &'a str), depois: (&'a Textura, &'a str)) -> Self {
        Self { id, antes, depois }
    }

    /// `posicao` é a do divisor, de 0 a 1. A imagem é cortada para encher o quadro, por
    /// isso só use com duas da mesma proporção.
    pub fn mostrar(self, ui: &mut Ui, largura: f32, posicao: &mut f32) {
        let proporcao = self.antes.0.proporcao();
        let opcoes = sys::cui_compare_opts {
            width: Medida::Pontos(largura).bruta(),
            height: largura / proporcao,
            before_label: ui.c(self.antes.1),
            after_label: ui.c(self.depois.1),
            aspect: proporcao,
            ..Default::default()
        };
        // SAFETY: ctx, textos e `posicao` válidos; as texturas são desta janela.
        unsafe {
            sys::cui_image_compare_ex(ui.ctx(), ui.c(self.id), self.antes.0.id(), self.depois.0.id(), posicao, &opcoes);
        }
    }
}
