use cui_sys as sys;

/// Altura dos controles: 30, 36 ou 44 pontos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tamanho {
    Pequeno,
    #[default]
    Medio,
    Grande,
}

impl Tamanho {
    pub(crate) fn bruto(self) -> sys::cui_control_size {
        match self {
            Self::Pequeno => sys::CUI_SIZE_SM,
            Self::Medio => sys::CUI_SIZE_MD,
            Self::Grande => sys::CUI_SIZE_LG,
        }
    }
}

/// Largura ou altura de um contêiner ou de uma coluna.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Medida {
    /// Do tamanho do conteúdo.
    #[default]
    Conteudo,
    /// Ocupa o espaço que sobrar.
    Preencher,
    /// Uma parte do espaço que sobrar.
    Parte(f32),
    /// Largura fixa em pontos: só para painel lateral e coluna de tabela.
    Pontos(f32),
}

impl Medida {
    pub(crate) fn bruta(self) -> sys::cui_size {
        let (kind, value) = match self {
            Self::Conteudo => (sys::CUI_SIZE_FIT, 0.0),
            Self::Preencher => (sys::CUI_SIZE_GROW, 1.0),
            Self::Parte(p) => (sys::CUI_SIZE_GROW, p),
            Self::Pontos(p) => (sys::CUI_SIZE_FIXED, p),
        };
        sys::cui_size { kind, value }
    }
}
