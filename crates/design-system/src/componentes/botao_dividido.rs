use cui_sys as sys;

use crate::Ui;
use crate::tokens::Icone;

/// Uma ação principal e, atrás da seta, as variações dela.
#[must_use = "chame .mostrar(ui)"]
pub struct BotaoDividido<'a> {
    rotulo: &'a str,
    icone: Icone,
    outras: &'a [(&'a str, Icone)],
    secundario: bool,
}

impl<'a> BotaoDividido<'a> {
    pub fn novo(rotulo: &'a str, icone: Icone, outras: &'a [(&'a str, Icone)]) -> Self {
        Self { rotulo, icone, outras, secundario: false }
    }

    /// Sem o destaque, quando a tela já tem outra ação principal.
    pub fn secundario(mut self, sim: bool) -> Self {
        self.secundario = sim;
        self
    }

    /// 0 para a ação principal, `1 + i` para a variação `i`.
    pub fn mostrar(self, ui: &mut Ui) -> Option<usize> {
        let rotulos: Vec<&str> = self.outras.iter().map(|(rotulo, _)| *rotulo).collect();
        let (itens, total) = ui.c_lista(&rotulos);
        let icones: Vec<_> = self.outras.iter().map(|(_, icone)| icone.ptr()).collect();
        let opcoes = sys::cui_split_button_opts {
            // Zero, para o CUI, é "não escolhido" e vira o principal: o secundário é o de borda.
            variant: if self.secundario { sys::CUI_BUTTON_OUTLINE } else { sys::CUI_BUTTON_PRIMARY },
            icon: self.icone.ptr(),
            item_icons: icones.as_ptr(),
            ..Default::default()
        };
        // SAFETY: ctx, textos e opções válidos; `icones` tem um por item e só é lido na chamada.
        let r = unsafe { sys::cui_split_button_ex(ui.ctx(), ui.c(self.rotulo), itens, total, &opcoes) };
        usize::try_from(r).ok()
    }
}
