//! A entrada e a saída padrão, vistas linha a linha em volta da biblioteca: uma mensagem
//! grande demais é descartada sem ser acumulada, e um `tools/call` que a biblioteca recusa
//! sozinha também é registrado.

use std::sync::Arc;

use rmcp::model::{ClientJsonRpcMessage, ClientRequest, JsonRpcMessage};
use serde::Deserialize;
use serde_json::value::RawValue;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader, DuplexStream};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

/// O maior pedido legítimo tem 20 caminhos; isto sobra.
pub(crate) const LINHA: usize = 1024 * 1024;
/// Quanto de um pedido recusado vai para o registro.
const TRECHO: usize = 2000;
const GRANDE: &[u8] = b"{\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{\"code\":-32600,\"message\":\"mensagem grande demais\"}}\n";

/// O que aconteceu com um pedido que não vai ser atendido como chamada.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Recusado {
    Malformado(String),
    GrandeDemais,
}

type Saida<S> = Arc<Mutex<S>>;

/// O que a biblioteca escreve sai por `saida`, uma linha inteira por vez.
pub(crate) fn escrever<S: AsyncWrite + Unpin + Send + 'static>(saida: Saida<S>) -> (DuplexStream, JoinHandle<()>) {
    let (biblioteca, leitura) = tokio::io::duplex(64 * 1024);
    let tarefa = tokio::spawn(async move {
        let mut leitura = BufReader::new(leitura);
        let mut linha = Vec::new();
        while matches!(leitura.read_until(b'\n', &mut linha).await, Ok(n) if n > 0) {
            if enviar(&saida, &linha).await.is_err() {
                break;
            }
            linha.clear();
        }
    });
    (biblioteca, tarefa)
}

async fn enviar<S: AsyncWrite + Unpin>(saida: &Saida<S>, linha: &[u8]) -> std::io::Result<()> {
    let mut saida = saida.lock().await;
    saida.write_all(linha).await?;
    saida.flush().await
}

/// Passa à biblioteca as linhas de até [`LINHA`] bytes e avisa do que ficou pelo caminho.
pub(crate) fn ler<S, F, T>(origem: impl AsyncRead + Unpin + Send + 'static, saida: Saida<S>, anotar: F) -> DuplexStream
where
    S: AsyncWrite + Unpin + Send + 'static,
    F: Fn(Recusado) -> T + Send + 'static,
    T: Future<Output = ()> + Send,
{
    let (mut destino, leitura) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let mut origem = BufReader::new(origem);
        let mut linha = Vec::new();
        let mut descartando = false;
        let mut iniciado = false;
        // Erro de leitura encerra como o fim da entrada.
        while let Ok(pedaco) = origem.fill_buf().await {
            if pedaco.is_empty() {
                break;
            }
            let fim = pedaco.iter().position(|&b| b == b'\n');
            let usados = fim.map_or(pedaco.len(), |i| i + 1);
            if !descartando && linha.len() + usados > LINHA {
                descartando = true;
                linha = Vec::new();
            } else if !descartando {
                linha.extend_from_slice(&pedaco[..usados]);
            }
            origem.consume(usados);
            if fim.is_none() {
                continue;
            }
            if std::mem::take(&mut descartando) {
                anotar(Recusado::GrandeDemais).await;
                if enviar(&saida, GRANDE).await.is_err() {
                    break;
                }
                continue;
            }
            if let Some(pedido) = malformada(&linha, &mut iniciado) {
                anotar(Recusado::Malformado(pedido)).await;
            }
            if destino.write_all(&linha).await.is_err() {
                break;
            }
            linha.clear();
        }
        // Uma última linha sem quebra ainda é entregue.
        if !linha.is_empty() {
            let _ = destino.write_all(&linha).await;
        }
    });
    leitura
}

#[derive(Deserialize)]
struct Cabeca<'a> {
    method: Option<String>,
    #[serde(borrow)]
    params: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct Parametros<'a> {
    #[serde(borrow, rename = "_meta")]
    meta: Option<&'a RawValue>,
}

/// O começo do que foi pedido, se a linha é um `tools/call` que a biblioteca não vai
/// entregar ao servidor. `iniciado` passa a valer depois do `initialize`.
fn malformada(linha: &[u8], iniciado: &mut bool) -> Option<String> {
    let trecho = || String::from_utf8_lossy(&linha[..linha.len().min(TRECHO)]).trim().to_owned();
    let cita = || linha.windows(10).any(|t| t == b"tools/call");
    let Ok(cabeca) = serde_json::from_slice::<Cabeca>(linha) else { return cita().then(trecho) };
    match cabeca.method.as_deref() {
        Some("initialize") => {
            *iniciado = true;
            None
        }
        Some("tools/call") => {
            // O mesmo leitor da biblioteca: o que ele não entende como chamada, ela recusa.
            let entendida = serde_json::from_slice::<ClientJsonRpcMessage>(linha)
                .is_ok_and(|m| matches!(m, JsonRpcMessage::Request(r) if matches!(r.request, ClientRequest::CallToolRequest(_))));
            // Sem `initialize`, cada pedido precisa trazer a versão do protocolo.
            let com_versao = *iniciado
                || cabeca.params.is_some_and(|p| {
                    serde_json::from_str::<Parametros>(p.get())
                        .is_ok_and(|p| p.meta.is_some_and(|m| m.get().contains("io.modelcontextprotocol/protocolVersion")))
                });
            (!entendida || !com_versao).then(trecho)
        }
        _ => None,
    }
}

#[cfg(test)]
mod testes {
    use super::malformada;

    #[test]
    fn so_a_chamada_que_nao_vai_ser_atendida() {
        let julgar = |linha: &str, mut iniciado: bool| malformada(linha.as_bytes(), &mut iniciado).is_some();
        let boa = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"x","arguments":{}}}"#;
        assert!(!julgar(boa, true));
        assert!(julgar(boa, false), "antes do initialize");
        assert!(!julgar(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#, false));
        assert!(!julgar("lixo qualquer", true));
        for ruim in [
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call"}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"arguments":{}}}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":5}}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"x","arguments":"C:\\y"}}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"x","_meta":5}}"#,
            r#"{"jsonrpc":"2.0","id":18446744073709551615,"method":"tools/call","params":{"name":"x"}}"#,
            r#"{"jsonrpc":"2.0","id":{},"method":"tools/call","params":{"name":"x"}}"#,
            r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"x"}}"#,
            r#"{"method":"tools/call" cortado"#,
        ] {
            assert!(julgar(ruim, true), "{ruim}");
        }
    }
}
