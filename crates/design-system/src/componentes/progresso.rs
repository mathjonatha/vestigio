use cui_sys as sys;

use crate::Ui;
use crate::tokens::Medida;

/// Barra de progresso, de 0 a 1.
#[must_use = "chame .mostrar(ui)"]
pub struct Progresso<'a> {
    valor: Option<f32>,
    rotulo: Option<&'a str>,
    sem_numero: bool,
}

impl<'a> Progresso<'a> {
    pub fn novo(valor: f32) -> Self {
        Self { valor: Some(valor), rotulo: None, sem_numero: false }
    }

    /// Quando não dá para saber quanto falta.
    pub fn indeterminado() -> Self {
        Self { valor: None, rotulo: None, sem_numero: false }
    }

    pub fn rotulo(mut self, rotulo: &'a str) -> Self {
        self.rotulo = Some(rotulo);
        self
    }

    /// Sem a porcentagem escrita.
    pub fn so_a_barra(mut self) -> Self {
        self.sem_numero = true;
        self
    }

    pub fn mostrar(self, ui: &mut Ui) {
        let opcoes = sys::cui_progress_opts {
            indeterminate: self.valor.is_none(),
            show_value: self.valor.is_some() && !self.sem_numero,
            label: ui.c_opt(self.rotulo),
            width: Medida::Preencher.bruta(),
            ..Default::default()
        };
        // SAFETY: ctx e opções válidos.
        unsafe { sys::cui_progress_ex(ui.ctx(), self.valor.unwrap_or(0.0), &opcoes) }
    }
}

/// Indicador de espera de 16 pontos. Ponha um texto ao lado dizendo o que está em andamento.
pub fn giro(ui: &mut Ui) {
    // SAFETY: ctx válido; nulo usa as opções padrão.
    unsafe { sys::cui_spinner_ex(ui.ctx(), 16.0, core::ptr::null()) }
}
