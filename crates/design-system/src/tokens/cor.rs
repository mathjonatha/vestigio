use cui_sys as sys;

/// Cor semântica: acompanha sozinha o tema claro, o escuro e o destaque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cor {
    Fundo,
    Superficie,
    SuperficieElevada,
    SuperficieSuave,
    Texto,
    TextoSecundario,
    TextoApagado,
    Borda,
    BordaSutil,
    Destaque,
    Sucesso,
    Atencao,
    Perigo,
    Informacao,
}

impl Cor {
    pub(crate) fn bruta(self) -> sys::cui_color {
        let token = match self {
            Self::Fundo => sys::CUI_TOKEN_BACKGROUND,
            Self::Superficie => sys::CUI_TOKEN_SURFACE,
            Self::SuperficieElevada => sys::CUI_TOKEN_SURFACE_RAISED,
            Self::SuperficieSuave => sys::CUI_TOKEN_SURFACE_MUTED,
            Self::Texto => sys::CUI_TOKEN_FOREGROUND,
            Self::TextoSecundario => sys::CUI_TOKEN_TEXT_SECONDARY,
            Self::TextoApagado => sys::CUI_TOKEN_TEXT_MUTED,
            Self::Borda => sys::CUI_TOKEN_BORDER,
            Self::BordaSutil => sys::CUI_TOKEN_BORDER_SUBTLE,
            Self::Destaque => sys::CUI_TOKEN_ACCENT,
            Self::Sucesso => sys::CUI_TOKEN_SUCCESS,
            Self::Atencao => sys::CUI_TOKEN_WARNING,
            Self::Perigo => sys::CUI_TOKEN_DANGER,
            Self::Informacao => sys::CUI_TOKEN_INFO,
        };
        // Mesmo formato da macro CUI_TOKEN_COLOR: o número do token e uma marca.
        sys::cui_color { r: token as u8, g: 0xC5, b: 0x1D, a: 0 }
    }
}
