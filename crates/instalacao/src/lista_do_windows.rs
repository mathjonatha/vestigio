//! A linha do app em "Aplicativos instalados", no registro do usuário atual.

use std::ffi::c_void;
use std::io;
use std::path::Path;

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_DWORD, REG_SZ, REG_VALUE_TYPE, RRF_RT_REG_SZ, RegDeleteTreeW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::HSTRING;

use crate::{PEDIDO, SILENCIOSO};

pub(crate) const CHAVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Vestigio";

fn conferir(codigo: WIN32_ERROR) -> io::Result<()> {
    if codigo == ERROR_SUCCESS { Ok(()) } else { Err(io::Error::from_raw_os_error(codigo.0 as i32)) }
}

fn por(chave: &str, nome: &str, tipo: REG_VALUE_TYPE, dados: &[u8]) -> io::Result<()> {
    let (chave, nome) = (HSTRING::from(chave), HSTRING::from(nome));
    // SAFETY: os textos e os dados vivem durante a chamada, e o tamanho é o da fatia.
    let codigo = unsafe {
        let dados_c = Some(dados.as_ptr().cast::<c_void>());
        RegSetKeyValueW(HKEY_CURRENT_USER, &chave, &nome, tipo.0, dados_c, dados.len() as u32)
    };
    conferir(codigo)
}

pub(crate) fn gravar(chave: &str, programa: &Path) -> io::Result<()> {
    let exe = programa.display().to_string();
    let pasta = programa.parent().unwrap_or(programa).display().to_string();
    let textos = [
        ("DisplayName", "Vestígio".to_owned()),
        ("DisplayVersion", atualizacao::VERSAO.to_owned()),
        ("Publisher", "Vestígio".to_owned()),
        ("DisplayIcon", format!("{exe},0")),
        ("InstallLocation", pasta),
        ("UninstallString", format!("\"{exe}\" {PEDIDO}")),
        ("QuietUninstallString", format!("\"{exe}\" {PEDIDO} {SILENCIOSO}")),
        ("URLInfoAbout", atualizacao::PAGINA.to_owned()),
    ];
    for (nome, valor) in textos {
        let com_zero: Vec<u8> = valor.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
        por(chave, nome, REG_SZ, &com_zero)?;
    }
    let quilobytes = programa.metadata().map_or(0, |m| m.len() / 1024) as u32;
    for (nome, valor) in [("NoModify", 1u32), ("NoRepair", 1), ("EstimatedSize", quilobytes)] {
        por(chave, nome, REG_DWORD, &valor.to_le_bytes())?;
    }
    Ok(())
}

pub(crate) fn versao(chave: &str) -> Option<String> {
    let (chave, nome) = (HSTRING::from(chave), HSTRING::from("DisplayVersion"));
    let mut texto = [0u16; 64];
    let mut tamanho = size_of_val(&texto) as u32;
    // SAFETY: o destino tem `tamanho` bytes, e o Windows garante o zero final.
    let codigo = unsafe {
        let destino = Some(texto.as_mut_ptr().cast::<c_void>());
        RegGetValueW(HKEY_CURRENT_USER, &chave, &nome, RRF_RT_REG_SZ, None, destino, Some(&mut tamanho))
    };
    let fim = texto.iter().position(|&c| c == 0)?;
    (codigo == ERROR_SUCCESS && fim > 0).then(|| String::from_utf16_lossy(&texto[..fim]))
}

pub(crate) fn apagar(chave: &str) -> io::Result<()> {
    // SAFETY: o texto vive durante a chamada.
    match unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(chave)) } {
        ERROR_FILE_NOT_FOUND => Ok(()),
        codigo => conferir(codigo),
    }
}
