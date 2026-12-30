use cui_sys as sys;

use crate::Ui;
use crate::tokens::icone::ptr_opt;
use crate::tokens::{Icone, Tamanho};

enum Conteudo<'a> {
    Texto(&'a str),
    Icone(Icone),
}

/// Botão. O rótulo é um verbo com objeto: "Adicionar arquivo".
#[must_use = "chame .mostrar(ui)"]
pub struct Botao<'a> {
    conteudo: Conteudo<'a>,
    variante: sys::cui_button_variant,
    tamanho: Tamanho,
    icone: Option<Icone>,
    dica: Option<&'a str>,
    desabilitado: bool,
    carregando: bool,
    largura_total: bool,
    selecionado: bool,
}

impl<'a> Botao<'a> {
    fn com(conteudo: Conteudo<'a>, variante: sys::cui_button_variant) -> Self {
        Self {
            conteudo,
            variante,
            tamanho: Tamanho::default(),
            icone: None,
            dica: None,
            desabilitado: false,
            carregando: false,
            largura_total: false,
            selecionado: false,
        }
    }

    pub fn novo(rotulo: &'a str) -> Self {
        Self::com(Conteudo::Texto(rotulo), sys::CUI_BUTTON_DEFAULT)
    }

    /// A ação principal: no máximo uma por tela ou diálogo.
    pub fn primario(rotulo: &'a str) -> Self {
        Self::com(Conteudo::Texto(rotulo), sys::CUI_BUTTON_PRIMARY)
    }

    /// Sem fundo, parece texto: só em barra, em rodapé de diálogo ou ao lado de um botão com
    /// fundo. Sozinho no conteúdo, use [`Botao::novo`].
    pub fn discreto(rotulo: &'a str) -> Self {
        Self::com(Conteudo::Texto(rotulo), sys::CUI_BUTTON_GHOST)
    }

    /// Sublinhado, para "mostrar mais" e "mostrar menos" junto do texto que se abre.
    pub fn ligacao(rotulo: &'a str) -> Self {
        Self::com(Conteudo::Texto(rotulo), sys::CUI_BUTTON_LINK)
    }

    /// Ação que apaga algo. Pede confirmação em um [`super::Dialogo`].
    pub fn perigo(rotulo: &'a str) -> Self {
        Self::com(Conteudo::Texto(rotulo), sys::CUI_BUTTON_DANGER)
    }

    /// Só o ícone. A dica é obrigatória porque é o nome do botão.
    pub fn so_icone(icone: Icone, dica: &'a str) -> Self {
        Self { dica: Some(dica), ..Self::com(Conteudo::Icone(icone), sys::CUI_BUTTON_GHOST) }
    }

    pub fn icone(mut self, icone: Icone) -> Self {
        self.icone = Some(icone);
        self
    }

    pub fn tamanho(mut self, tamanho: Tamanho) -> Self {
        self.tamanho = tamanho;
        self
    }

    pub fn dica(mut self, dica: &'a str) -> Self {
        self.dica = Some(dica);
        self
    }

    pub fn desabilitado(mut self, sim: bool) -> Self {
        self.desabilitado = sim;
        self
    }

    pub fn carregando(mut self, sim: bool) -> Self {
        self.carregando = sim;
        self
    }

    pub fn largura_total(mut self) -> Self {
        self.largura_total = true;
        self
    }

    /// Marca o botão da tela que está aberta.
    pub fn selecionado(mut self, sim: bool) -> Self {
        self.selecionado = sim;
        self
    }

    /// `true` no quadro em que foi acionado.
    pub fn mostrar(self, ui: &mut Ui) -> bool {
        let opcoes = sys::cui_button_opts {
            variant: self.variante,
            size: self.tamanho.bruto(),
            icon: ptr_opt(self.icone),
            tooltip: ui.c_opt(self.dica),
            disabled: self.desabilitado,
            loading: self.carregando,
            full_width: self.largura_total,
            selected: self.selecionado,
            ..Default::default()
        };
        // SAFETY: ctx, textos e opções válidos.
        unsafe {
            match self.conteudo {
                Conteudo::Texto(rotulo) => sys::cui_button_ex(ui.ctx(), ui.c(rotulo), &opcoes),
                Conteudo::Icone(icone) => sys::cui_icon_button_ex(ui.ctx(), icone.ptr(), &opcoes),
            }
        }
    }
}
