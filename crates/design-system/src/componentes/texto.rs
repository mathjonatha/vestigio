use cui_sys as sys;

use crate::Ui;
use crate::tokens::{Cor, Medida};

#[derive(Clone, Copy)]
enum Papel {
    Titulo(i32),
    Rotulo,
    Corpo,
    Legenda,
    Mono,
}

/// Texto em um dos papéis da escala tipográfica.
#[must_use = "chame .mostrar(ui)"]
pub struct Texto<'a> {
    texto: &'a str,
    papel: Papel,
    cor: Cor,
    uma_linha: bool,
    selecionavel: bool,
    centrado: bool,
}

impl<'a> Texto<'a> {
    fn novo(texto: &'a str, papel: Papel, cor: Cor) -> Self {
        Self { texto, papel, cor, uma_linha: false, selecionavel: false, centrado: false }
    }

    /// Título da página (22 pt). Um por tela.
    pub fn titulo(texto: &'a str) -> Self {
        Self::novo(texto, Papel::Titulo(3), Cor::Texto)
    }

    /// Título de seção (17 pt).
    pub fn subtitulo(texto: &'a str) -> Self {
        Self::novo(texto, Papel::Titulo(4), Cor::Texto)
    }

    /// Nome de campo ou de item, em peso médio.
    pub fn rotulo(texto: &'a str) -> Self {
        Self::novo(texto, Papel::Rotulo, Cor::Texto)
    }

    pub fn corpo(texto: &'a str) -> Self {
        Self::novo(texto, Papel::Corpo, Cor::Texto)
    }

    /// Corpo em cor mais fraca: explicação e apoio.
    pub fn secundario(texto: &'a str) -> Self {
        Self::novo(texto, Papel::Corpo, Cor::TextoSecundario)
    }

    /// Texto pequeno (12 pt): origem, unidade, observação.
    pub fn legenda(texto: &'a str) -> Self {
        Self::novo(texto, Papel::Legenda, Cor::TextoSecundario)
    }

    /// Fonte monoespaçada: hash, caminho, bytes. Pode ser selecionado.
    pub fn mono(texto: &'a str) -> Self {
        Self { selecionavel: true, ..Self::novo(texto, Papel::Mono, Cor::Texto) }
    }

    /// Não tem efeito em títulos.
    pub fn cor(mut self, cor: Cor) -> Self {
        self.cor = cor;
        self
    }

    /// Não quebra; o que não couber vira reticências. Não tem efeito em títulos.
    pub fn uma_linha(mut self) -> Self {
        self.uma_linha = true;
        self
    }

    /// Permite selecionar e copiar com o mouse. Não tem efeito em títulos.
    pub fn selecionavel(mut self) -> Self {
        self.selecionavel = true;
        self
    }

    /// Linhas no meio da largura: só para o texto que está sozinho na tela, como no
    /// instalador. Não tem efeito em títulos.
    pub fn centrado(mut self) -> Self {
        self.centrado = true;
        self
    }

    pub fn mostrar(self, ui: &mut Ui) {
        let texto = ui.lido(self.texto);
        let (font, size) = match self.papel {
            Papel::Titulo(nivel) => {
                // SAFETY: ctx e texto válidos.
                unsafe { sys::cui_heading(ui.ctx(), texto, nivel) };
                return;
            }
            Papel::Rotulo => (sys::CUI_FONT_MEDIUM, 13.0),
            Papel::Corpo => (sys::CUI_FONT_BODY, 13.0),
            Papel::Legenda => (sys::CUI_FONT_BODY, 12.0),
            Papel::Mono => (sys::CUI_FONT_MONO, 12.0),
        };
        let opcoes = sys::cui_text_opts {
            font,
            size,
            color: self.cor.bruta(),
            nowrap: self.uma_linha,
            selectable: self.selecionavel,
            align: if self.centrado { sys::CUI_TEXT_CENTER } else { sys::CUI_TEXT_START },
            width: if self.uma_linha { Medida::Conteudo } else { Medida::Preencher }.bruta(),
            ..Default::default()
        };
        // SAFETY: ctx, texto e opções válidos.
        unsafe { sys::cui_text_ex(ui.ctx(), texto, &opcoes) }
    }
}
