use core::ffi::{CStr, c_char};

use cui_sys as sys;

/// Ícone com significado fixo no app: um conceito, um ícone.
/// Para um conceito novo, escolha em `docs/design-system/icones.md` e acrescente aqui.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Icone(&'static CStr);

macro_rules! icones {
    ($($(#[$doc:meta])* $nome:ident = $cui:ident),+ $(,)?) => {
        impl Icone {
            $($(#[$doc])* pub const $nome: Self = Self(sys::$cui);)+
        }
    };
}

icones! {
    ADICIONAR = CUI_ICON_PLUS,
    REMOVER = CUI_ICON_TRASH_2,
    FECHAR = CUI_ICON_X,
    CANCELADO = CUI_ICON_CIRCLE_X,
    /// Ligar o app a um programa de IA.
    CONECTAR = CUI_ICON_LINK,
    VOLTAR = CUI_ICON_ARROW_LEFT,
    ENVIAR_ARQUIVO = CUI_ICON_UPLOAD,
    EXPORTAR = CUI_ICON_DOWNLOAD,
    ATUALIZAR = CUI_ICON_REFRESH_CW,
    BUSCA = CUI_ICON_SEARCH,
    ARQUIVO = CUI_ICON_FILE,
    DOCUMENTO = CUI_ICON_FILE_TEXT,
    IMAGEM = CUI_ICON_IMAGE,
    /// A câmera, os ajustes dela e o lugar da foto.
    CAMERA = CUI_ICON_CAMERA,
    /// Um lugar no mapa.
    LUGAR = CUI_ICON_MAP_PIN,
    VIDEO = CUI_ICON_VIDEO,
    AUDIO = CUI_ICON_MUSIC,
    COMPACTADO = CUI_ICON_ARCHIVE,
    PASTA = CUI_ICON_FOLDER,
    PASTA_ABERTA = CUI_ICON_FOLDER_OPEN,
    /// Hash e identidade do arquivo.
    IMPRESSAO_DIGITAL = CUI_ICON_FINGERPRINT,
    DATA = CUI_ICON_CLOCK,
    /// De onde o arquivo veio.
    ORIGEM = CUI_ICON_GLOBE,
    /// Mostrar ou esconder a navegação lateral.
    PAINEL_LATERAL = CUI_ICON_PANEL_LEFT,
    BYTES = CUI_ICON_SQUARE_TERMINAL,
    CODIGO = CUI_ICON_CODE,
    FATO = CUI_ICON_CIRCLE_CHECK,
    INDICIO = CUI_ICON_CIRCLE_HELP,
    ATENCAO = CUI_ICON_TRIANGLE_ALERT,
    ERRO = CUI_ICON_CIRCLE_ALERT,
    /// O que fica neste computador.
    LOCAL = CUI_ICON_SHIELD,
    AJUSTES = CUI_ICON_SETTINGS,
    HISTORICO = CUI_ICON_HISTORY,
    /// Dois arquivos lado a lado.
    COMPARAR = CUI_ICON_LAYERS,
    /// Os casos salvos.
    CASO = CUI_ICON_BRIEFCASE,
    /// As outras ações de um item.
    MAIS = CUI_ICON_ELLIPSIS,
    FILTRAR = CUI_ICON_SLIDERS_HORIZONTAL,
    /// Ir para uma parte da página.
    IR = CUI_ICON_ARROW_DOWN,
    /// Trocar um lado pelo outro.
    TROCAR = CUI_ICON_REPEAT,
    TECLADO = CUI_ICON_KEYBOARD,
    APARENCIA = CUI_ICON_PALETTE,
}

impl Icone {
    pub(crate) fn ptr(self) -> *const c_char {
        self.0.as_ptr()
    }
}

pub(crate) fn ptr_opt(icone: Option<Icone>) -> *const c_char {
    icone.map_or(core::ptr::null(), Icone::ptr)
}
