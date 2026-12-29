use cui_sys as sys;

use crate::Ui;
use crate::ui::Fecho;

/// Janela modal para uma decisão. Confirme aqui o que não pode ser desfeito.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Dialogo<'a> {
    titulo: &'a str,
    descricao: &'a str,
}

impl<'a> Dialogo<'a> {
    pub fn novo(titulo: &'a str, descricao: &'a str) -> Self {
        Self { titulo, descricao }
    }

    /// Mostra enquanto `aberto`. `acoes` desenha os botões do rodapé, cancelar primeiro,
    /// e devolve `true` para fechar.
    pub fn mostrar(self, ui: &mut Ui, aberto: &mut bool, acoes: impl FnOnce(&mut Ui) -> bool) {
        let opcoes = sys::cui_dialog_opts { description: ui.c(self.descricao), ..Default::default() };
        // SAFETY: ctx, textos, opções e `aberto` válidos. O fim só é chamado quando o começo devolve true.
        let fechar = unsafe {
            if !sys::cui_dialog_begin(ui.ctx(), ui.c(self.titulo), aberto, &opcoes) {
                return;
            }
            let _dialogo = Fecho { ctx: ui.ctx(), fechar: sys::cui_dialog_end };
            sys::cui_dialog_footer_begin(ui.ctx());
            let _rodape = Fecho { ctx: ui.ctx(), fechar: sys::cui_dialog_footer_end };
            acoes(ui)
        };
        if fechar {
            *aberto = false;
        }
    }
}
