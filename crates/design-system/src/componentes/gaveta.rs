use cui_sys as sys;

use crate::Ui;
use crate::ui::Fecho;

/// Painel que desliza da esquerda, sobre o conteúdo: a navegação na janela estreita.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Gaveta<'a> {
    titulo: &'a str,
    largura: f32,
}

impl<'a> Gaveta<'a> {
    pub fn nova(titulo: &'a str, largura: f32) -> Self {
        Self { titulo, largura }
    }

    /// Esc, o botão de fechar e um clique fora põem `aberta` em `false`.
    pub fn mostrar(self, ui: &mut Ui, aberta: &mut bool, conteudo: impl FnOnce(&mut Ui)) {
        let opcoes = sys::cui_sheet_opts { side: sys::CUI_SIDE_LEFT, size: self.largura, ..Default::default() };
        // SAFETY: ctx, texto, `aberta` e opções válidos. O fim só é chamado quando o começo devolve true.
        if !unsafe { sys::cui_sheet_begin(ui.ctx(), ui.c(self.titulo), aberta, &opcoes) } {
            return;
        }
        let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_sheet_end };
        conteudo(ui);
    }
}
