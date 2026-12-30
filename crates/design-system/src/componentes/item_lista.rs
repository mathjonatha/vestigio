use cui_sys as sys;

use crate::Ui;
use crate::tokens::Icone;

/// Linha clicável de uma lista: ícone, título e uma linha de apoio. O clique na linha
/// inteira é a ação: não ponha nela um botão "Abrir" ou "Escolher".
#[must_use = "chame .mostrar(ui)"]
pub struct ItemLista<'a> {
    titulo: &'a str,
    apoio: &'a str,
    icone: Icone,
    fim: Option<&'a str>,
    selecionado: bool,
}

impl<'a> ItemLista<'a> {
    pub fn novo(titulo: &'a str, apoio: &'a str, icone: Icone) -> Self {
        Self { titulo, apoio, icone, fim: None, selecionado: false }
    }

    /// Texto curto no fim da linha.
    pub fn fim(mut self, texto: Option<&'a str>) -> Self {
        self.fim = texto;
        self
    }

    pub fn selecionado(mut self, sim: bool) -> Self {
        self.selecionado = sim;
        self
    }

    /// `true` no quadro em que a linha foi clicada.
    pub fn mostrar(self, ui: &mut Ui) -> bool {
        let opcoes = sys::cui_list_item_opts {
            icon: self.icone.ptr(),
            subtitle: ui.lido(self.apoio),
            trailing: ui.c_opt(self.fim),
            selected: self.selecionado,
            ..Default::default()
        };
        // SAFETY: ctx, textos e opções válidos.
        unsafe { sys::cui_list_item_ex(ui.ctx(), ui.lido(self.titulo), &opcoes) }
    }
}
