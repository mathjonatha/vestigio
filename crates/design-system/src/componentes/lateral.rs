use cui_sys as sys;

use crate::Ui;
use crate::tokens::Icone;

/// Item da navegação lateral.
#[must_use = "chame .mostrar(ui)"]
pub struct ItemLateral<'a> {
    rotulo: &'a str,
    icone: Icone,
    marca: Option<&'a str>,
    selecionado: bool,
    grupo: Option<&'a str>,
}

impl<'a> ItemLateral<'a> {
    pub fn novo(rotulo: &'a str, icone: Icone) -> Self {
        Self { rotulo, icone, marca: None, selecionado: false, grupo: None }
    }

    /// Texto curto no fim do item, como uma contagem.
    pub fn marca(mut self, marca: Option<&'a str>) -> Self {
        self.marca = marca;
        self
    }

    pub fn selecionado(mut self, sim: bool) -> Self {
        self.selecionado = sim;
        self
    }

    /// Cada lista da janela tem o seu grupo: o destaque desliza só dentro dele.
    pub fn grupo(mut self, grupo: &'a str) -> Self {
        self.grupo = Some(grupo);
        self
    }

    /// `true` no quadro em que foi escolhido. Quem guarda a seleção é a tela.
    pub fn mostrar(self, ui: &mut Ui) -> bool {
        let opcoes = sys::cui_nav_opts {
            icon: self.icone.ptr(),
            badge: ui.c_opt(self.marca),
            selected: self.selecionado,
            group: ui.c_opt(self.grupo),
            ..Default::default()
        };
        // SAFETY: ctx, textos e opções válidos.
        unsafe { sys::cui_nav_item_ex(ui.ctx(), ui.lido(self.rotulo), &opcoes) }
    }
}

/// Título de um grupo de itens laterais.
pub fn secao_lateral(ui: &mut Ui, titulo: &str) {
    // SAFETY: ctx e texto válidos.
    unsafe { sys::cui_nav_section(ui.ctx(), ui.c(titulo)) }
}
