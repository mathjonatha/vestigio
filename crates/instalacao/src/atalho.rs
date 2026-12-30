//! Atalhos do Windows e as pastas onde eles ficam.

use std::io;
use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
};
use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellLink};
use windows::core::{GUID, HSTRING, Interface};

/// A área de trabalho pode estar dentro do OneDrive: só o Windows sabe onde ela fica.
pub(crate) fn area_de_trabalho() -> io::Result<PathBuf> {
    pasta_conhecida(&FOLDERID_Desktop)
}

pub(crate) fn menu_iniciar() -> io::Result<PathBuf> {
    pasta_conhecida(&FOLDERID_Programs)
}

fn pasta_conhecida(qual: &GUID) -> io::Result<PathBuf> {
    // SAFETY: o texto devolvido é copiado e liberado aqui, uma vez.
    unsafe {
        let nome = SHGetKnownFolderPath(qual, KF_FLAG_DEFAULT, None)?;
        let texto = String::from_utf16_lossy(nome.as_wide());
        CoTaskMemFree(Some(nome.0.cast()));
        Ok(texto.into())
    }
}

/// Roda `faz` com o COM iniciado nesta thread.
fn com_com<R>(faz: impl FnOnce() -> windows::core::Result<R>) -> io::Result<R> {
    // SAFETY: cada início que deu certo tem o seu fim, na mesma thread, depois de os objetos
    // criados em `faz` terem morrido.
    unsafe {
        let iniciou = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let feito = faz();
        if iniciou {
            CoUninitialize();
        }
        Ok(feito?)
    }
}

pub(crate) fn criar(onde: &Path, programa: &Path) -> io::Result<()> {
    com_com(|| {
        // SAFETY: o COM está iniciado e os textos vivem durante as chamadas.
        unsafe {
            let atalho: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            atalho.SetPath(&HSTRING::from(programa))?;
            atalho.SetDescription(&HSTRING::from("Mostra o que um arquivo esconde"))?;
            if let Some(pasta) = programa.parent() {
                atalho.SetWorkingDirectory(&HSTRING::from(pasta))?;
            }
            atalho.cast::<IPersistFile>()?.Save(&HSTRING::from(onde), true)
        }
    })
}

/// Para onde o atalho leva.
#[cfg(test)]
pub(crate) fn destino(atalho: &Path) -> io::Result<PathBuf> {
    use windows::Win32::System::Com::STGM_READ;
    com_com(|| {
        // SAFETY: o COM está iniciado, e o destino tem o tamanho da fatia.
        unsafe {
            let lido: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            lido.cast::<IPersistFile>()?.Load(&HSTRING::from(atalho), STGM_READ)?;
            let mut nome = [0u16; 1024];
            lido.GetPath(&mut nome, std::ptr::null_mut(), 0)?;
            let fim = nome.iter().position(|&c| c == 0).unwrap_or(nome.len());
            Ok(String::from_utf16_lossy(&nome[..fim]).into())
        }
    })
}
