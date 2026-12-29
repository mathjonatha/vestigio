//! Se o Windows está anotando os itens recentes. Desligado, "nenhuma correspondência" não
//! diz nada sobre o arquivo ter sido aberto. Só leitura do registro.

use serde::{Deserialize, Serialize};
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::PCWSTR;

const AVANCADO: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const POLITICAS: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer";

/// Como o Windows está tratando os itens recentes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rastreio {
    /// Ler do registro deste computador.
    DesteComputador,
    #[default]
    Ligado,
    Desligado,
    /// Anota, mas apaga tudo ao sair.
    ApagadoAoSair,
}

impl Rastreio {
    pub(crate) fn ler(self) -> Self {
        if self != Self::DesteComputador {
            return self;
        }
        decidir(valor)
    }
}

/// `valor(raiz, chave, nome)` devolve o número guardado, se houver.
fn decidir(valor: impl Fn(HKEY, &str, &str) -> Option<u32>) -> Rastreio {
    let politica = |nome| [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().any(|r| valor(r, POLITICAS, nome) == Some(1));
    if valor(HKEY_CURRENT_USER, AVANCADO, "Start_TrackDocs") == Some(0) || politica("NoRecentDocsHistory") {
        Rastreio::Desligado
    } else if politica("ClearRecentDocsOnExit") {
        Rastreio::ApagadoAoSair
    } else {
        Rastreio::Ligado
    }
}

fn valor(raiz: HKEY, chave: &str, nome: &str) -> Option<u32> {
    let largo = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (chave, nome) = (largo(chave), largo(nome));
    let (mut lido, mut tamanho) = (0u32, size_of::<u32>() as u32);
    // SAFETY: os textos terminam em zero e vivem durante a chamada; o destino tem o
    // tamanho informado, e só um REG_DWORD é aceito.
    let resposta = unsafe {
        RegGetValueW(
            raiz,
            PCWSTR(chave.as_ptr()),
            PCWSTR(nome.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(std::ptr::from_mut(&mut lido).cast()),
            Some(&mut tamanho),
        )
    };
    resposta.is_ok().then_some(lido)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_que_o_registro_diz() {
        let com = |nome_ligado: &'static str, n: u32| move |_: HKEY, _: &str, nome: &str| (nome == nome_ligado).then_some(n);
        assert_eq!(decidir(|_, _, _| None), Rastreio::Ligado);
        assert_eq!(decidir(com("Start_TrackDocs", 0)), Rastreio::Desligado);
        assert_eq!(decidir(com("Start_TrackDocs", 1)), Rastreio::Ligado);
        assert_eq!(decidir(com("NoRecentDocsHistory", 1)), Rastreio::Desligado);
        assert_eq!(decidir(com("ClearRecentDocsOnExit", 1)), Rastreio::ApagadoAoSair);
        // A leitura de verdade não falha: só lê.
        assert_ne!(Rastreio::DesteComputador.ler(), Rastreio::DesteComputador);
    }
}
