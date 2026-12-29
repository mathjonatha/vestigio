//! Onde procurar. O app usa os deste computador; os testes criam os seus.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use windows::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
use windows::core::PCWSTR;

use crate::rastreio::Rastreio;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub enum Impressao {
    #[default]
    Nenhuma,
    Sistema,
    /// Eventos num arquivo, para os testes.
    Arquivo {
        ligado: bool,
        xml: PathBuf,
    },
}

/// Sem nada aqui, nada é lido.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Locais {
    /// A pasta "Recentes", com `AutomaticDestinations` dentro.
    pub recentes: Option<PathBuf>,
    /// As pastas `$Recycle.Bin`.
    pub lixeiras: Vec<PathBuf>,
    pub impressao: Impressao,
    pub rastreio: Rastreio,
}

impl Locais {
    pub fn deste_computador() -> Self {
        let appdata = std::env::var_os("APPDATA").map(PathBuf::from).filter(|p| p.is_absolute());
        Self {
            recentes: appdata.map(|a| a.join(Path::new(r"Microsoft\Windows\Recent"))),
            lixeiras: unidades_locais().into_iter().map(|u| u.join("$Recycle.Bin")).collect(),
            impressao: Impressao::Sistema,
            rastreio: Rastreio::DesteComputador,
        }
    }
}

/// Só discos fixos e removíveis: olhar uma letra de rede abriria conexão.
fn unidades_locais() -> Vec<PathBuf> {
    const REMOVIVEL: u32 = 2;
    const FIXO: u32 = 3;
    // SAFETY: sem argumentos.
    let letras = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| letras & (1 << i) != 0)
        .filter_map(|i| {
            let raiz = format!("{}:\\", char::from(b'A' + i));
            let largo: Vec<u16> = raiz.encode_utf16().chain([0]).collect();
            // SAFETY: texto com zero final, vivo durante a chamada.
            let tipo = unsafe { GetDriveTypeW(PCWSTR(largo.as_ptr())) };
            matches!(tipo, REMOVIVEL | FIXO).then(|| PathBuf::from(raiz))
        })
        .collect()
}
