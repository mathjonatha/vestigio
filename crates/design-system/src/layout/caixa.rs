use cui_sys as sys;

use crate::Ui;
use crate::tokens::{Cor, Espaco, Medida};
use crate::ui::Fecho;

/// Alinhamento no eixo transversal.
#[derive(Clone, Copy, Debug)]
pub enum Alinhar {
    Inicio,
    Centro,
    Fim,
    Esticar,
}

/// Distribuição no eixo principal.
#[derive(Clone, Copy, Debug)]
pub enum Distribuir {
    Inicio,
    Centro,
    Fim,
    Entre,
}

/// Contêiner em coluna, linha ou grade.
#[must_use = "chame .mostrar(ui, ...)"]
#[derive(Clone, Copy)]
pub struct Caixa<'a>(sys::cui_box, Option<&'a str>);

impl<'a> Caixa<'a> {
    fn nova(dir: sys::cui_dir) -> Self {
        Self(sys::cui_box { dir, ..Default::default() }, None)
    }

    /// Filhos de cima para baixo, esticados na largura.
    pub fn coluna() -> Self {
        Self::nova(sys::CUI_COLUMN)
    }

    /// Filhos da esquerda para a direita, centrados na altura.
    pub fn linha() -> Self {
        Self::nova(sys::CUI_ROW)
    }

    /// Colunas iguais; o número delas diminui para respeitar `largura_minima`.
    pub fn grade(colunas: i32, largura_minima: f32) -> Self {
        let mut caixa = Self::nova(sys::CUI_GRID);
        caixa.0.columns = colunas;
        caixa.0.min_column_width = largura_minima;
        caixa
    }

    pub fn espaco(mut self, espaco: Espaco) -> Self {
        self.0.gap = espaco.pontos();
        self
    }

    pub fn margem(mut self, espaco: Espaco) -> Self {
        self.0.pad = espaco.pontos();
        self
    }

    /// Só em cima e embaixo; vale mais que [`Caixa::margem`].
    pub fn margem_vertical(mut self, espaco: Espaco) -> Self {
        self.0.pad_y = espaco.pontos();
        self
    }

    pub fn largura(mut self, medida: Medida) -> Self {
        self.0.width = medida.bruta();
        self
    }

    pub fn altura(mut self, medida: Medida) -> Self {
        self.0.height = medida.bruta();
        self
    }

    /// Também limita o mínimo que o conteúdo exige. Numa coluna ao lado de um painel fixo,
    /// passe o que sobra da janela: sem isso um texto sem espaços alarga a coluna para fora.
    pub fn largura_maxima(mut self, pontos: f32) -> Self {
        self.0.max_width = pontos;
        self
    }

    /// Ocupa toda a largura e a altura disponíveis.
    pub fn preencher(self) -> Self {
        self.largura(Medida::Preencher).altura(Medida::Preencher)
    }

    /// Em linhas: o que não couber passa para a linha de baixo.
    pub fn quebrar(mut self) -> Self {
        self.0.wrap = true;
        self
    }

    pub fn alinhar(mut self, alinhar: Alinhar) -> Self {
        self.0.align = match alinhar {
            Alinhar::Inicio => sys::CUI_ALIGN_START,
            Alinhar::Centro => sys::CUI_ALIGN_CENTER,
            Alinhar::Fim => sys::CUI_ALIGN_END,
            Alinhar::Esticar => sys::CUI_ALIGN_STRETCH,
        };
        self
    }

    pub fn distribuir(mut self, distribuir: Distribuir) -> Self {
        self.0.justify = match distribuir {
            Distribuir::Inicio => sys::CUI_JUSTIFY_START,
            Distribuir::Centro => sys::CUI_JUSTIFY_CENTER,
            Distribuir::Fim => sys::CUI_JUSTIFY_END,
            Distribuir::Entre => sys::CUI_JUSTIFY_BETWEEN,
        };
        self
    }

    pub fn fundo(mut self, cor: Cor) -> Self {
        self.0.bg = cor.bruta();
        self
    }

    /// Dá um nome à caixa para uma [`crate::layout::Rolagem`] poder rolar até ela.
    pub fn ancora(mut self, nome: &'a str) -> Self {
        self.1 = Some(nome);
        self
    }

    pub fn mostrar<R>(mut self, ui: &mut Ui, conteudo: impl FnOnce(&mut Ui) -> R) -> R {
        if let Some(nome) = self.1 {
            self.0.id = ui.c(nome);
        }
        // SAFETY: ctx é válido, `self.0` vive durante a chamada e o Fecho encerra a caixa.
        let id = unsafe { sys::cui_box_begin(ui.ctx(), &self.0) };
        if self.1.is_some() && self.1 == ui.procurada.as_deref() {
            ui.achada = Some(id);
        }
        let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_box_end };
        conteudo(ui)
    }
}
