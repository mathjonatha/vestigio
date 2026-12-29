use cui_sys as sys;

use crate::Ui;
use crate::layout::Caixa;
use crate::tokens::Medida;
use crate::ui::Fecho;

/// Uma lista longa com linhas de mesma altura: só as que aparecem são montadas.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct ListaVirtual<'a> {
    id: &'a str,
    total: usize,
    altura_da_linha: f32,
}

impl<'a> ListaVirtual<'a> {
    pub fn nova(id: &'a str, total: usize, altura_da_linha: f32) -> Self {
        Self { id, total, altura_da_linha }
    }

    /// `linha` desenha a de número dado; cada uma ganha a altura fixa da lista.
    pub fn mostrar(self, ui: &mut Ui, mut linha: impl FnMut(&mut Ui, usize)) {
        let (mut primeira, mut fim) = (0, 0);
        let total = i32::try_from(self.total).unwrap_or(i32::MAX);
        // SAFETY: ctx e texto válidos; o Fecho encerra a lista mesmo em panic.
        unsafe {
            let altura = Medida::Preencher.bruta();
            sys::cui_virtual_list_begin(ui.ctx(), ui.c(self.id), total, self.altura_da_linha, altura, &mut primeira, &mut fim);
        }
        let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_virtual_list_end };
        for indice in primeira.max(0)..fim.min(total) {
            let indice = indice as usize;
            Caixa::coluna().largura(Medida::Preencher).altura(Medida::Pontos(self.altura_da_linha)).mostrar(ui, |ui| linha(ui, indice));
        }
    }

    /// Rola para a linha `indice` ficar no alto da lista `id`.
    pub fn ir_para(ui: &mut Ui, id: &str, indice: usize, altura_da_linha: f32) {
        // SAFETY: ctx e texto válidos.
        unsafe { sys::cui_scroll_to(ui.ctx(), ui.c(id), indice as f32 * altura_da_linha) }
    }
}
