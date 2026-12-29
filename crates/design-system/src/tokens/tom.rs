use cui_sys as sys;

/// O que uma cor de status quer dizer. Sempre acompanhado de texto ou ícone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tom {
    #[default]
    Neutro,
    Informacao,
    Sucesso,
    Atencao,
    Perigo,
}

impl Tom {
    pub(crate) fn bruto(self) -> sys::cui_tone {
        match self {
            Self::Neutro => sys::CUI_TONE_NEUTRAL,
            Self::Informacao => sys::CUI_TONE_INFO,
            Self::Sucesso => sys::CUI_TONE_SUCCESS,
            Self::Atencao => sys::CUI_TONE_WARNING,
            Self::Perigo => sys::CUI_TONE_DANGER,
        }
    }
}
