//! HTTPS pelo WinHTTP do próprio Windows: certificados, proxy e TLS são os do sistema. Só
//! leitura, só do GitHub, e um redirecionamento para HTTP é recusado.

use std::ffi::c_void;

use windows::Win32::Networking::WinHttp::{
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY,
    WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle,
    WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetOption, WinHttpSetTimeouts,
};
use windows::core::{PCWSTR, w};

const SERVIDOR: PCWSTR = w!("github.com");
const PORTA_HTTPS: u16 = 443;
/// Milissegundos sem resposta, em cada etapa.
const ESPERA: i32 = 30_000;

pub enum Falha {
    /// Sem internet, ou o GitHub não respondeu.
    SemConexao,
    /// O endereço respondeu com outra coisa.
    Resposta(u32),
    /// Quem recebe os bytes mandou parar.
    Interrompido(&'static str),
}

struct Alca(*mut c_void);

impl Drop for Alca {
    fn drop(&mut self) {
        // SAFETY: a alça veio do WinHTTP e só é fechada aqui.
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

impl Alca {
    fn nova(alca: *mut c_void) -> Result<Self, Falha> {
        if alca.is_null() { Err(Falha::SemConexao) } else { Ok(Self(alca)) }
    }
}

/// Baixa `https://github.com/<caminho>` e entrega os pedaços a `receber`, na ordem.
pub fn baixar(caminho: &str, mut receber: impl FnMut(&[u8]) -> Result<(), &'static str>) -> Result<(), Falha> {
    let caminho: Vec<u16> = caminho.encode_utf16().chain([0]).collect();
    let programa: Vec<u16> = format!("Vestigio/{}", crate::VERSAO).encode_utf16().chain([0]).collect();
    let sem = |_| Falha::SemConexao;
    // SAFETY: todos os textos terminam em zero e vivem durante as chamadas; cada alça é
    // conferida e fechada pela `Alca`, na ordem inversa; os tamanhos são os dos buffers.
    unsafe {
        let sessao = Alca::nova(WinHttpOpen(PCWSTR(programa.as_ptr()), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        WinHttpSetTimeouts(sessao.0, ESPERA, ESPERA, ESPERA, ESPERA).map_err(sem)?;
        let conexao = Alca::nova(WinHttpConnect(sessao.0, SERVIDOR, PORTA_HTTPS, 0))?;
        let pedido = Alca::nova(WinHttpOpenRequest(
            conexao.0,
            w!("GET"),
            PCWSTR(caminho.as_ptr()),
            None,
            None,
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let politica = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP.to_ne_bytes();
        WinHttpSetOption(Some(pedido.0), WINHTTP_OPTION_REDIRECT_POLICY, Some(&politica)).map_err(sem)?;
        WinHttpSendRequest(pedido.0, None, None, 0, 0, 0).map_err(sem)?;
        WinHttpReceiveResponse(pedido.0, std::ptr::null_mut()).map_err(sem)?;

        let (mut codigo, mut tamanho) = (0u32, 4u32);
        let consulta = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
        let destino = (&raw mut codigo).cast::<c_void>();
        WinHttpQueryHeaders(pedido.0, consulta, None, Some(destino), &raw mut tamanho, std::ptr::null_mut()).map_err(sem)?;
        if codigo != 200 {
            return Err(Falha::Resposta(codigo));
        }
        let mut pedaco = vec![0u8; 64 * 1024];
        loop {
            let mut lidos = 0u32;
            WinHttpReadData(pedido.0, pedaco.as_mut_ptr().cast(), pedaco.len() as u32, &raw mut lidos).map_err(sem)?;
            if lidos == 0 {
                return Ok(());
            }
            receber(&pedaco[..lidos as usize]).map_err(Falha::Interrompido)?;
        }
    }
}

/// Um arquivo pequeno, inteiro na memória.
pub fn ler(caminho: &str, maximo: usize) -> Result<Vec<u8>, Falha> {
    let mut tudo = Vec::new();
    baixar(caminho, |pedaco| {
        if tudo.len() + pedaco.len() > maximo {
            return Err("a resposta é grande demais");
        }
        tudo.extend_from_slice(pedaco);
        Ok(())
    })?;
    Ok(tudo)
}
