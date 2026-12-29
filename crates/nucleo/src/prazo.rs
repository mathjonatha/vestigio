//! O tempo que uma análise pode gastar. Os laços que um arquivo montado para isso faz
//! crescer consultam o prazo, param, entregam o que têm e dizem o que ficou de fora. O
//! que identifica o arquivo (hashes, tipo, datas) não passa por eles.

use std::cell::Cell;
use std::time::{Duration, Instant};

/// Sem otimização tudo é dezenas de vezes mais lento: o mesmo limite cortaria, nos testes,
/// o que a versão entregue faz com folga.
const BASE: u64 = if cfg!(debug_assertions) { 40 } else { 8 };
const POR_100_MB: u64 = 10;

thread_local! {
    /// Cada arquivo é analisado numa linha de execução só.
    static ATE: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub(crate) fn iniciar(tamanho: u64) {
    let segundos = BASE + tamanho / (100 * 1024 * 1024) * POR_100_MB;
    ATE.set(Some(Instant::now() + Duration::from_secs(segundos)));
}

pub(crate) fn esgotado() -> bool {
    ATE.get().is_some_and(|ate| Instant::now() >= ate)
}

/// Sem prazo iniciado, não há limite.
pub(crate) fn restante() -> Duration {
    ATE.get().map_or(Duration::MAX, |ate| ate.saturating_duration_since(Instant::now()))
}

/// Deixa só este tempo, para o teste não esperar o prazo passar.
#[cfg(test)]
pub(crate) fn deixar(resta: Duration) {
    ATE.set(Some(Instant::now() + resta));
}
