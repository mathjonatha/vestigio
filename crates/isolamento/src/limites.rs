use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const MIB: usize = 1024 * 1024;

/// O que o processo filho pode gastar antes de ser encerrado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limites {
    pub tempo: Duration,
    /// Memória reservada por processo, em bytes. Vale também para os netos.
    pub memoria: usize,
    /// Bytes aceitos na saída padrão, onde vem o laudo.
    pub saida: usize,
    /// Bytes aceitos na saída de erros.
    pub erros: usize,
}

impl Default for Limites {
    fn default() -> Self {
        Self { tempo: Duration::from_secs(10 * 60), memoria: 1024 * MIB, saida: 64 * MIB, erros: MIB }
    }
}

/// Pede o fim de uma análise. Os clones cancelam a mesma.
#[derive(Clone, Debug, Default)]
pub struct Cancelamento(Arc<AtomicBool>);

impl Cancelamento {
    pub fn cancelar(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn cancelado(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}
