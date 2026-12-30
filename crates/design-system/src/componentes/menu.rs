use core::cell::Cell;

use cui_sys as sys;

use crate::Ui;
use crate::tokens::Icone;
use crate::tokens::icone::ptr_opt;
use crate::ui::Fecho;

thread_local! {
    /// Quadros em que um menu ainda conta como aberto. Cada janela tem a sua thread.
    static ABERTO: Cell<u8> = const { Cell::new(0) };
}

/// Chamado a cada quadro.
pub(crate) fn passar_quadro() {
    ABERTO.set(ABERTO.get().saturating_sub(1));
}

/// Com um menu aberto, as setas do teclado são dele.
pub(crate) fn ha_menu_aberto() -> bool {
    ABERTO.get() > 0
}

/// Botão que abre uma lista de ações: as secundárias de um item, ou opções de uma lista.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Menu<'a> {
    rotulo: &'a str,
    icone: Option<Icone>,
    discreto: bool,
    so_icone: bool,
}

impl<'a> Menu<'a> {
    pub fn novo(rotulo: &'a str) -> Self {
        Self { rotulo, icone: None, discreto: false, so_icone: false }
    }

    /// Só o ícone; a dica é o nome do menu.
    pub fn so_icone(icone: Icone, dica: &'a str) -> Self {
        Self { rotulo: dica, icone: Some(icone), discreto: true, so_icone: true }
    }

    pub fn icone(mut self, icone: Icone) -> Self {
        self.icone = Some(icone);
        self
    }

    /// Sem fundo: só dentro de uma barra ou ao lado de um campo.
    pub fn discreto(mut self) -> Self {
        self.discreto = true;
        self
    }

    pub fn mostrar(self, ui: &mut Ui, itens: impl FnOnce(&mut ItensDoMenu)) {
        let opcoes = sys::cui_menu_opts {
            icon: ptr_opt(self.icone),
            variant: if self.discreto { sys::CUI_BUTTON_GHOST } else { sys::CUI_BUTTON_DEFAULT },
            icon_only: self.so_icone,
            ..Default::default()
        };
        // SAFETY: ctx, texto e opções válidos. O fim só é chamado quando o começo devolve true.
        if !unsafe { sys::cui_menu_begin(ui.ctx(), ui.c(self.rotulo), &opcoes) } {
            return;
        }
        let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_menu_end };
        ABERTO.set(2);
        itens(&mut ItensDoMenu { ui });
    }
}

/// Menu do botão direito sobre o componente mostrado logo antes. É um atalho: o que está
/// nele também existe num lugar visível.
pub fn menu_de_contexto(ui: &mut Ui, id: &str, itens: impl FnOnce(&mut ItensDoMenu)) {
    // SAFETY: ctx e texto válidos. O fim só é chamado quando o começo devolve true.
    if !unsafe { sys::cui_context_menu_begin(ui.ctx(), ui.c(id)) } {
        return;
    }
    let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_context_menu_end };
    ABERTO.set(2);
    itens(&mut ItensDoMenu { ui });
}

pub struct ItensDoMenu<'u, 'q> {
    ui: &'u mut Ui<'q>,
}

impl ItensDoMenu<'_, '_> {
    fn com(&mut self, rotulo: &str, opcoes: sys::cui_menu_item_opts) -> bool {
        // SAFETY: ctx, texto e opções válidos.
        unsafe { sys::cui_menu_item_ex(self.ui.ctx(), self.ui.c(rotulo), &opcoes) }
    }

    /// `true` no quadro em que foi escolhido.
    pub fn item(&mut self, rotulo: &str, icone: Icone) -> bool {
        self.com(rotulo, sys::cui_menu_item_opts { icon: icone.ptr(), ..Default::default() })
    }

    /// Ação que tira ou apaga algo: em vermelho, por último e depois de um separador.
    pub fn perigo(&mut self, rotulo: &str, icone: Icone) -> bool {
        self.com(rotulo, sys::cui_menu_item_opts { icon: icone.ptr(), danger: true, ..Default::default() })
    }

    /// Uma opção entre várias; a atual leva a marca.
    pub fn opcao(&mut self, rotulo: &str, marcada: bool) -> bool {
        self.com(rotulo, sys::cui_menu_item_opts { checked: marcada, ..Default::default() })
    }

    /// Título de um grupo de itens.
    pub fn titulo(&mut self, texto: &str) {
        // SAFETY: ctx e texto válidos.
        unsafe { sys::cui_menu_label(self.ui.ctx(), self.ui.c(texto)) }
    }

    pub fn separador(&mut self) {
        // SAFETY: ctx válido.
        unsafe { sys::cui_menu_separator(self.ui.ctx()) }
    }
}
