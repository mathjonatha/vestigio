use std::io;
use std::process::ExitStatus;
use std::time::Duration;

/// Por que a análise não terminou. A mensagem já é a que o usuário lê.
#[derive(Debug, thiserror::Error)]
pub enum Erro {
    #[error("a análise passou do tempo limite de {} e foi interrompida", duracao(*.0))]
    Tempo(Duration),
    #[error("a análise precisou de mais memória que o limite de {} e foi interrompida", tamanho(*.0))]
    Memoria(usize),
    #[error("a análise gerou uma resposta maior que o limite de {} e foi interrompida", tamanho(*.0))]
    SaidaExcessiva(usize),
    #[error("a análise foi cancelada")]
    Cancelado,
    #[error("a análise parou de forma inesperada ({0})")]
    Inesperado(ExitStatus),
    /// O filho terminou com erro e explicou o motivo.
    #[error("{0}")]
    DoFilho(String),
    #[error("a análise não pôde ser iniciada: {0}")]
    Inicio(io::Error),
    /// Sem os limites do Windows o arquivo não é lido.
    #[error("a análise não pôde ser isolada e não foi feita: {0}")]
    Isolamento(io::Error),
}

fn duracao(tempo: Duration) -> String {
    match tempo.as_secs() {
        s if s >= 60 => format!("{} min", s / 60),
        s if s > 0 => format!("{s} s"),
        _ => format!("{} ms", tempo.as_millis()),
    }
}

fn tamanho(bytes: usize) -> String {
    const MIB: usize = 1024 * 1024;
    match bytes {
        b if b >= 1024 * MIB => format!("{} GB", b / (1024 * MIB)),
        b if b >= MIB => format!("{} MB", b / MIB),
        b => format!("{} KB", b / 1024),
    }
}
