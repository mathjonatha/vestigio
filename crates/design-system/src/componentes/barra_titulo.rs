use core::cell::RefCell;

use cui_sys as sys;

use super::texto::Texto;
use super::textura::Textura;
use crate::Ui;
use crate::tokens::Icone;
use crate::tokens::icone::ptr_opt;
use crate::ui::Fecho;

/// A barra do topo da janela, desenhada pelo app no lugar da barra do Windows.
///
/// O espaço vazio e o título movem a janela; dois cliques maximizam. Controles nela usam
/// `Tamanho::Pequeno`. Toda janela tem exatamente um trecho [`BarraTitulo::principal`],
/// que traz os botões de minimizar, maximizar e fechar.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct BarraTitulo<'a> {
    id: &'a str,
    marca: Option<(Icone, &'a str)>,
    imagem: Option<(&'static IconeDoApp, &'a str)>,
    lateral: bool,
}

impl<'a> BarraTitulo<'a> {
    /// Trecho sobre o conteúdo, com os botões da janela.
    pub fn principal() -> Self {
        Self { id: "barra-titulo", marca: None, imagem: None, lateral: false }
    }

    /// Trecho sobre a navegação lateral, sem os botões da janela.
    pub fn lateral() -> Self {
        Self { id: "barra-titulo-lateral", marca: None, imagem: None, lateral: true }
    }

    /// Ícone e nome do app. Aparece em um trecho só.
    pub fn marca(mut self, icone: Icone, nome: &'a str) -> Self {
        self.marca = Some((icone, nome));
        self
    }

    /// Como [`BarraTitulo::marca`], com o ícone do próprio app em cores.
    pub fn marca_do_app(mut self, marca: &'static IconeDoApp, nome: &'a str) -> Self {
        self.imagem = Some((marca, nome));
        self
    }

    pub fn mostrar<R>(self, ui: &mut Ui, conteudo: impl FnOnce(&mut Ui) -> R) -> R {
        let opcoes = sys::cui_title_bar_opts {
            icon: ptr_opt(self.marca.map(|m| m.0)),
            title: ui.c_opt(self.marca.map(|m| m.1)),
            no_border: self.lateral,
            no_window_buttons: self.lateral,
            ..Default::default()
        };
        // SAFETY: ctx, textos e opções válidos; o Fecho encerra a barra.
        unsafe { sys::cui_title_bar_begin(ui.ctx(), ui.c(self.id), &opcoes) };
        let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_title_bar_end };
        if let Some((marca, nome)) = self.imagem {
            marca.mostrar(ui);
            Texto::rotulo(nome).mostrar(ui);
        }
        conteudo(ui)
    }
}

/// O ícone do app em pontos (`lado * lado * 4` bytes, RGBA).
pub struct IconeDoApp {
    pub lado: u16,
    pub rgba: &'static [u8],
}

/// Tamanho na barra.
const LADO_NA_BARRA: f32 = 20.0;

thread_local! {
    /// Uma por janela, e cada janela tem a sua thread.
    static DESENHADA: RefCell<Option<Textura>> = const { RefCell::new(None) };
}

impl IconeDoApp {
    fn mostrar(&self, ui: &mut Ui) {
        DESENHADA.with_borrow_mut(|guardada| {
            if !guardada.as_ref().is_some_and(|t| t.serve(ui)) {
                *guardada = Textura::criar(ui, self.lado, self.lado, self.rgba);
            }
            if let Some(textura) = guardada {
                textura.mostrar(ui, LADO_NA_BARRA);
            }
        });
    }
}
