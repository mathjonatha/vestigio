//! No processo filho, memória negada encerra o processo na hora.
//!
//! Sem isto o Rust abortaria com `__fastfail`, que passa por cima do modo de erro e do Job
//! Object e chama o relatório de erros do Windows, com a memória do processo, onde há
//! trechos do documento.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};

static NO_FILHO: AtomicBool = AtomicBool::new(false);
/// Código de saída que não se confunde com o erro que o filho relata (1).
const SEM_MEMORIA: u32 = 0xE000_0001;

pub(crate) fn ligar() {
    NO_FILHO.store(true, Ordering::Relaxed);
}

/// O alocador do programa: `#[global_allocator]` no executável que também é o filho.
pub struct Alocador;

fn conferir(ponteiro: *mut u8) -> *mut u8 {
    if ponteiro.is_null() && NO_FILHO.load(Ordering::Relaxed) {
        // SAFETY: encerra o próprio processo sem alocar nada. Quem chamou o filho reconhece a
        // falta de memória pelo aviso do Job Object.
        let _ = unsafe { TerminateProcess(GetCurrentProcess(), SEM_MEMORIA) };
    }
    ponteiro
}

// SAFETY: tudo é repassado ao alocador do sistema, com os mesmos argumentos.
unsafe impl GlobalAlloc for Alocador {
    unsafe fn alloc(&self, forma: Layout) -> *mut u8 {
        // SAFETY: quem chama cumpre o contrato de `alloc`.
        conferir(unsafe { System.alloc(forma) })
    }

    unsafe fn alloc_zeroed(&self, forma: Layout) -> *mut u8 {
        // SAFETY: como em `alloc`.
        conferir(unsafe { System.alloc_zeroed(forma) })
    }

    unsafe fn dealloc(&self, ponteiro: *mut u8, forma: Layout) {
        // SAFETY: o ponteiro veio do mesmo alocador do sistema.
        unsafe { System.dealloc(ponteiro, forma) }
    }

    unsafe fn realloc(&self, ponteiro: *mut u8, forma: Layout, novo: usize) -> *mut u8 {
        // SAFETY: como em `dealloc`, e quem chama cumpre o contrato de `realloc`.
        conferir(unsafe { System.realloc(ponteiro, forma, novo) })
    }
}
