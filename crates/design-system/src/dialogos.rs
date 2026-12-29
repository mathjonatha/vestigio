//! Diálogos de arquivo do Windows.

use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use cui_sys as sys;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_ALLOWMULTISELECT, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OPENFILENAMEW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows::Win32::UI::Shell::{
    FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
};
use windows::core::{HSTRING, PCWSTR, PWSTR};

use crate::Ui;

/// Pede um ou mais arquivos ao usuário. Bloqueia até a escolha; vazio se cancelar.
///
/// O diálogo do CUI aceita um só, por isso este fala direto com o Windows.
pub fn escolher_arquivos(ui: &mut Ui, titulo: &str) -> Vec<String> {
    let titulo: Vec<u16> = titulo.encode_utf16().chain([0]).collect();
    let filtro: Vec<u16> = "Todos os arquivos\0*.*\0\0".encode_utf16().collect();
    // Cabem milhares de nomes; o padrão do Windows é um único caminho de 260.
    let mut destino = vec![0u16; 1 << 20];
    let mut pedido = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: PCWSTR(filtro.as_ptr()),
        lpstrFile: PWSTR(destino.as_mut_ptr()),
        nMaxFile: destino.len() as u32,
        lpstrTitle: PCWSTR(titulo.as_ptr()),
        Flags: OFN_EXPLORER | OFN_ALLOWMULTISELECT | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    // SAFETY: sem argumentos além dos da thread; os textos e o destino vivem até o diálogo
    // fechar, e o tamanho do destino é o informado.
    let escolheu = unsafe {
        pedido.hwndOwner = GetActiveWindow();
        GetOpenFileNameW(&mut pedido).as_bool()
    };
    recuperar_entrada(ui);
    if escolheu { separar(&destino) } else { Vec::new() }
}

/// O Windows devolve o caminho inteiro, se for um só, ou a pasta e depois os nomes, cada
/// um terminado em zero e a lista em mais um zero.
fn separar(destino: &[u16]) -> Vec<String> {
    let partes: Vec<String> = destino.split(|&c| c == 0).take_while(|p| !p.is_empty()).map(String::from_utf16_lossy).collect();
    match partes.as_slice() {
        [] => Vec::new(),
        [unico] => vec![unico.clone()],
        [pasta, nomes @ ..] => {
            let pasta = pasta.trim_end_matches('\\');
            nomes.iter().map(|nome| format!("{pasta}\\{nome}")).collect()
        }
    }
}

/// Abre um arquivo que o app gerou, no programa padrão do Windows. Nunca use com o
/// arquivo analisado: abrir um executável é rodá-lo.
pub fn abrir_documento(caminho: &str) -> bool {
    let Ok(caminho) = std::ffi::CString::new(caminho) else { return false };
    // SAFETY: texto válido com zero final.
    unsafe { sys::cui_app_open_url(caminho.as_ptr()) }
}

/// Abre a pasta de `caminho` no Explorer, com o arquivo selecionado. Nada é executado.
/// `false` se o arquivo não está mais lá ou é de rede.
pub fn mostrar_na_pasta(caminho: &Path) -> bool {
    let Some(argumento) = selecionar_no_explorer(caminho) else { return false };
    let Some(raiz) = std::env::var_os("SystemRoot") else { return false };
    // Pelo caminho completo: um `explorer.exe` plantado ao lado do app não é chamado.
    Command::new(Path::new(&raiz).join("explorer.exe")).raw_arg(argumento).spawn().is_ok()
}

/// O argumento do Explorer. Um nome de arquivo do Windows não tem aspas, e o que tiver não
/// passa: elas mudariam o que o Explorer entende.
fn selecionar_no_explorer(caminho: &Path) -> Option<String> {
    let texto = caminho.to_str()?;
    (!texto.contains('"') && !texto.starts_with(r"\\") && caminho.is_file()).then(|| format!("/select,\"{texto}\""))
}

/// Pede uma pasta, no diálogo atual do Windows (dá para colar o caminho). Bloqueia até a
/// escolha; `None` se cancelar.
pub fn escolher_pasta(ui: &mut Ui, titulo: &str) -> Option<String> {
    let escolhida = pedir_pasta(titulo);
    recuperar_entrada(ui);
    escolhida
}

fn pedir_pasta(titulo: &str) -> Option<String> {
    // SAFETY: o COM é iniciado e encerrado nesta thread; os objetos morrem antes do fim.
    unsafe {
        // Se a thread já o iniciou de outro jeito, o que existe serve.
        let iniciou = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let escolhida = dialogo_de_pasta(titulo).and_then(|dialogo| {
            dialogo.Show(Some(GetActiveWindow()))?;
            let nome = dialogo.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let texto = String::from_utf16_lossy(nome.as_wide());
            CoTaskMemFree(Some(nome.0.cast()));
            Ok(texto)
        });
        if iniciou {
            CoUninitialize();
        }
        escolhida.ok()
    }
}

/// # Safety
/// O COM precisa estar iniciado na thread.
unsafe fn dialogo_de_pasta(titulo: &str) -> windows::core::Result<IFileOpenDialog> {
    // SAFETY: a condição da função; o título vive durante a chamada.
    unsafe {
        let dialogo: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialogo.SetOptions(dialogo.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR)?;
        dialogo.SetTitle(&HSTRING::from(titulo))?;
        Ok(dialogo)
    }
}

/// O diálogo roda o laço dele: teclas e botões que o CUI acha apertados já não estão.
fn recuperar_entrada(ui: &mut Ui) {
    // SAFETY: ctx é válido.
    unsafe {
        sys::cui_input_focus(ui.ctx(), false);
        sys::cui_input_focus(ui.ctx(), true);
        sys::cui_input_mouse_leave(ui.ctx());
        sys::cui_request_redraw(ui.ctx());
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O diálogo existe e aceita as opções; abrir a janela é coisa de usuário.
    #[test]
    fn cria_o_dialogo_de_pasta() {
        // SAFETY: o COM é iniciado antes e encerrado depois de o diálogo morrer.
        unsafe {
            let iniciou = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let opcoes = dialogo_de_pasta("Escolha").and_then(|d| d.GetOptions()).unwrap();
            assert!(opcoes & FOS_PICKFOLDERS == FOS_PICKFOLDERS);
            if iniciou {
                CoUninitialize();
            }
        }
    }

    #[test]
    fn separa_um_ou_varios_arquivos() {
        let ler = |texto: &str| separar(&texto.encode_utf16().collect::<Vec<_>>());
        assert_eq!(ler("C:\\p\\a.pdf\0\0lixo"), ["C:\\p\\a.pdf"]);
        assert_eq!(ler("C:\\p\0a.pdf\0ção 2.pdf\0\0"), ["C:\\p\\a.pdf", "C:\\p\\ção 2.pdf"]);
        assert_eq!(ler("C:\\\0a\0b\0\0"), ["C:\\a", "C:\\b"]);
        assert!(ler("\0\0").is_empty());
    }
}

#[cfg(test)]
mod testes_do_explorer {
    use super::*;

    #[test]
    fn so_aponta_arquivo_que_existe_e_nao_e_de_rede() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("com espaço, e vírgula.txt");
        std::fs::write(&arquivo, "x").unwrap();
        let argumento = selecionar_no_explorer(&arquivo).unwrap();
        assert!(argumento.starts_with("/select,\"") && argumento.ends_with("vírgula.txt\""), "{argumento}");
        for ruim in [pasta.path().join("nao-existe"), r"\\servidor\pasta\a.txt".into(), pasta.path().into()] {
            assert_eq!(selecionar_no_explorer(&ruim), None, "{}", ruim.display());
        }
    }
}
