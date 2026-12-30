use cui_sys as sys;

use crate::Ui;

/// Liga e desliga algo que vale na hora.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Alternador<'a> {
    rotulo: &'a str,
    descricao: Option<&'a str>,
}

impl<'a> Alternador<'a> {
    pub fn novo(rotulo: &'a str) -> Self {
        Self { rotulo, descricao: None }
    }

    pub fn descricao(mut self, descricao: &'a str) -> Self {
        self.descricao = Some(descricao);
        self
    }

    /// Atualiza `ligado` e devolve `true` quando ele muda.
    pub fn mostrar(self, ui: &mut Ui, ligado: &mut bool) -> bool {
        let opcoes = sys::cui_check_opts { description: ui.c_opt(self.descricao), ..Default::default() };
        // SAFETY: ctx, textos, valor e opções válidos.
        unsafe { sys::cui_switch_ex(ui.ctx(), ui.c(self.rotulo), ligado, &opcoes) }
    }
}

/// Marca um item de uma lista para uma ação que vem depois. Para o que vale na hora, use
/// [`Alternador`].
#[must_use = "chame .mostrar(ui, ...)"]
pub struct CaixaMarcar<'a> {
    rotulo: &'a str,
    parcial: bool,
}

impl<'a> CaixaMarcar<'a> {
    pub fn nova(rotulo: &'a str) -> Self {
        Self { rotulo, parcial: false }
    }

    /// Para a caixa que marca todos, quando só alguns estão marcados.
    pub fn parcial(mut self, sim: bool) -> Self {
        self.parcial = sim;
        self
    }

    /// `true` quando o valor muda.
    pub fn mostrar(self, ui: &mut Ui, marcada: &mut bool) -> bool {
        let opcoes = sys::cui_check_opts { indeterminate: self.parcial, ..Default::default() };
        // O CUI desenha o traço por cima da caixa marcada: sem isso ele não aparece.
        let mut valor = *marcada || self.parcial;
        // SAFETY: ctx, texto, valor e opções válidos durante a chamada.
        let mudou = unsafe { sys::cui_checkbox_ex(ui.ctx(), ui.c(self.rotulo), &mut valor, &opcoes) };
        if mudou {
            // Com alguns marcados, o clique marca todos.
            *marcada = valor || self.parcial;
        }
        mudou
    }
}
