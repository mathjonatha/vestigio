use cui_sys as sys;

use crate::Ui;
use crate::componentes::Texto;
use crate::layout::Caixa;
use crate::tokens::{Espaco, Tom};

/// Uma palavra maior que isto, como um caminho, alargaria o alerta para fora da janela.
const PALAVRA_LONGA: usize = 30;

/// Mensagem fixa dentro da página, sobre o conteúdo que vem junto.
#[must_use = "chame .mostrar(ui)"]
pub struct Alerta<'a> {
    titulo: &'a str,
    tom: Tom,
    descricao: Option<&'a str>,
}

impl<'a> Alerta<'a> {
    pub fn novo(titulo: &'a str, tom: Tom) -> Self {
        Self { titulo, tom, descricao: None }
    }

    /// O que aconteceu e o que fazer.
    pub fn descricao(mut self, descricao: &'a str) -> Self {
        self.descricao = Some(descricao);
        self
    }

    /// Com um caminho ou outra palavra muito longa, a descrição vai abaixo do quadro:
    /// dentro dele o CUI não deixa quebrar no meio da palavra.
    pub fn mostrar(self, ui: &mut Ui) {
        match self.descricao {
            Some(descricao) if descricao.split_whitespace().any(|p| p.chars().count() > PALAVRA_LONGA) => {
                Caixa::coluna().espaco(Espaco::Xs).mostrar(ui, |ui| {
                    self.quadro(ui, None);
                    Texto::secundario(descricao).selecionavel().mostrar(ui);
                });
            }
            descricao => self.quadro(ui, descricao),
        }
    }

    fn quadro(&self, ui: &mut Ui, descricao: Option<&str>) {
        let opcoes = sys::cui_alert_opts {
            description: descricao.map_or(core::ptr::null(), |d| ui.lido(d)),
            tone: self.tom.bruto(),
            ..Default::default()
        };
        // SAFETY: ctx, textos e opções válidos.
        unsafe { sys::cui_alert_ex(ui.ctx(), ui.lido(self.titulo), &opcoes) };
    }
}
