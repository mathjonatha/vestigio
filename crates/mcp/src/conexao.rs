//! Teste de verdade: abre o servidor como o programa de IA abriria e faz o handshake.

use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::config::VARIAVEL_PASTA;
use crate::servidor::{ANALISAR, LISTAR, argumentos};

const PRAZO: Duration = Duration::from_secs(20);
const SEM_CONSOLE: u32 = 0x0800_0000; // CREATE_NO_WINDOW

pub(crate) fn testar(executavel: &Path, cliente: &str, pasta_de_config: &Path) -> Result<(), String> {
    let mut filho = Command::new(executavel)
        .args(argumentos(cliente))
        .env(VARIAVEL_PASTA, pasta_de_config)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(SEM_CONSOLE)
        .spawn()
        .map_err(|e| format!("o servidor não abriu: {e}"))?;
    let resultado = conversar(&mut filho);
    // Se já saiu sozinho, não há o que encerrar.
    let _ = filho.kill();
    let _ = filho.wait();
    resultado
}

fn conversar(filho: &mut Child) -> Result<(), String> {
    let (Some(mut entrada), Some(saida)) = (filho.stdin.take(), filho.stdout.take()) else {
        return Err("o servidor abriu sem entrada ou saída".into());
    };
    let (envio, linhas) = channel();
    std::thread::spawn(move || {
        for linha in BufReader::new(saida).lines().map_while(Result::ok) {
            if envio.send(linha).is_err() {
                break;
            }
        }
    });
    let mut enviar = |mensagem: Value| writeln!(entrada, "{mensagem}").map_err(|e| format!("o servidor fechou a entrada: {e}"));
    enviar(json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "teste do app", "version": "0"}
    }}))?;
    esperar(&linhas, 1)?;
    enviar(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))?;
    enviar(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}))?;
    let resposta = esperar(&linhas, 2)?;
    let nomes: Vec<&str> = resposta["result"]["tools"].as_array().into_iter().flatten().filter_map(|f| f["name"].as_str()).collect();
    if nomes.contains(&ANALISAR) && nomes.contains(&LISTAR) { Ok(()) } else { Err("o servidor não ofereceu as ferramentas".into()) }
}

fn esperar(linhas: &Receiver<String>, id: u64) -> Result<Value, String> {
    let fim = Instant::now() + PRAZO;
    loop {
        let linha =
            linhas.recv_timeout(fim.saturating_duration_since(Instant::now())).map_err(|_| "o servidor não respondeu".to_owned())?;
        let mensagem: Value = serde_json::from_str(&linha).map_err(|_| "o servidor escreveu algo fora do protocolo".to_owned())?;
        if mensagem["id"] == id {
            return Ok(mensagem);
        }
    }
}
