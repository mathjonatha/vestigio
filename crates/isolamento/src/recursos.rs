//! Quantas análises cabem agora. Cada uma é um processo (e, em muitos arquivos, o ExifTool
//! junto), então quem manda é a memória livre; os núcleos dão o teto.

use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

const MIB: u64 = 1024 * 1024;
/// Nunca mais que isto, por mais núcleos e memória que haja.
pub const MAXIMO_SIMULTANEAS: usize = 8;
/// Fica para o sistema e para o resto do que o usuário tem aberto.
const RESERVA: u64 = 512 * MIB;
/// O que se conta por análise comum. Arquivos pesados usam mais, até o teto do Job Object;
/// por isso a conta é refeita antes de cada uma.
const POR_ANALISE: u64 = 256 * MIB;

fn memoria_livre() -> Option<u64> {
    let mut estado = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: a struct tem o tamanho informado em `dwLength`.
    unsafe { GlobalMemoryStatusEx(&mut estado) }.ok().map(|()| estado.ullAvailPhys)
}

/// Quantas análises podem rodar ao mesmo tempo agora; nunca menos que uma.
pub fn simultaneas_agora() -> usize {
    let nucleos = std::thread::available_parallelism().map_or(2, std::num::NonZero::get);
    calcular(nucleos, memoria_livre().unwrap_or(0))
}

fn calcular(nucleos: usize, livre: u64) -> usize {
    // Dois núcleos ficam para a janela e o sistema.
    let pelos_nucleos = nucleos.saturating_sub(2).clamp(1, MAXIMO_SIMULTANEAS);
    let pela_memoria = usize::try_from(livre.saturating_sub(RESERVA) / POR_ANALISE).unwrap_or(usize::MAX);
    pelos_nucleos.min(pela_memoria).max(1)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_memoria_livre_manda_e_os_nucleos_dao_o_teto() {
        assert_eq!(calcular(12, 512 * MIB), 1);
        assert_eq!(calcular(12, 0), 1);
        assert_eq!(calcular(12, 1536 * MIB), 4);
        assert_eq!(calcular(12, 16 * 1024 * MIB), MAXIMO_SIMULTANEAS);
        assert_eq!(calcular(4, 16 * 1024 * MIB), 2);
        assert_eq!(calcular(1, 16 * 1024 * MIB), 1);
        assert!(simultaneas_agora() >= 1);
    }
}
