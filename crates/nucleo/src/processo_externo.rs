//! Roda um programa externo com teto de saída e de tempo, sem janela de console.

use std::io::{self, Read, Write};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const SEM_CONSOLE: u32 = 0x0800_0000; // CREATE_NO_WINDOW
/// Da saída de erros só interessa a primeira parte.
const MAX_ERROS: usize = 64 * 1024;

pub(crate) struct Saida {
    pub status: ExitStatus,
    pub saida: Vec<u8>,
}

/// `entrada` é escrita na entrada padrão do programa, que é fechada em seguida.
pub(crate) fn rodar(mut comando: Command, entrada: &[u8], max_saida: usize, limite: Duration) -> Result<Saida, &'static str> {
    let mut filho = comando
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(SEM_CONSOLE)
        .spawn()
        .map_err(|_| "o programa não pôde ser iniciado")?;

    // As saídas são lidas em paralelo: cheias, elas travariam o filho.
    let excedeu = Arc::new(AtomicBool::new(false));
    let saida = ler(filho.stdout.take(), max_saida, Arc::clone(&excedeu));
    // A saída de erros é lida só para o programa não travar com ela cheia.
    let erros = ler(filho.stderr.take(), MAX_ERROS, Arc::default());
    if let Some(mut destino) = filho.stdin.take()
        && destino.write_all(entrada).is_err()
    {
        encerrar(&mut filho);
        return Err("o programa não recebeu a entrada");
    }

    let inicio = Instant::now();
    let status = loop {
        match filho.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if excedeu.load(Ordering::Relaxed) => {
                encerrar(&mut filho);
                return Err("a resposta do programa passou do tamanho máximo");
            }
            Ok(None) if inicio.elapsed() < limite => std::thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                encerrar(&mut filho);
                return Err("o programa passou do tempo limite e foi interrompido. Se o computador estava ocupado, analisar de novo \
                            pode resolver");
            }
            Err(_) => {
                encerrar(&mut filho);
                return Err("não foi possível acompanhar o programa");
            }
        }
    };
    let saida = saida.join().unwrap_or_default();
    if excedeu.load(Ordering::Relaxed) {
        return Err("a resposta do programa passou do tamanho máximo");
    }
    let _ = erros.join();
    Ok(Saida { status, saida })
}

fn encerrar(filho: &mut Child) {
    // Se já terminou, não há o que encerrar.
    let _ = filho.kill();
    let _ = filho.wait();
}

/// Guarda até `max` bytes; o que passar é descartado e marcado em `excedeu`.
fn ler(fonte: Option<impl Read + Send + 'static>, max: usize, excedeu: Arc<AtomicBool>) -> JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut fonte) = fonte {
            // Uma leitura interrompida deixa a resposta incompleta, que o chamador recusa.
            let _ = fonte.by_ref().take(max as u64).read_to_end(&mut bytes);
            if io::copy(&mut fonte, &mut io::sink()).is_ok_and(|sobra| sobra > 0) {
                excedeu.store(true, Ordering::Relaxed);
            }
        }
        bytes
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn cmd(linha: &str) -> Command {
        let mut comando = Command::new("cmd");
        comando.args(["/C", linha]);
        comando
    }

    #[test]
    fn respeita_os_tetos() {
        let longo = Duration::from_secs(20);
        assert_eq!(rodar(cmd("echo ok"), b"", 100, longo).unwrap().saida, b"ok\r\n");
        assert!(rodar(cmd("echo 123456789"), b"", 4, longo).err().unwrap().contains("tamanho máximo"));
        let travado = rodar(cmd("ping -n 20 127.0.0.1 >nul"), b"", 100, Duration::from_millis(200));
        assert!(travado.err().unwrap().contains("tempo limite"));
    }
}
