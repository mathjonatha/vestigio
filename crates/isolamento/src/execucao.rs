//! Roda um processo dentro dos limites e recolhe a saída dele.

use std::io::{self, Read};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use crate::job::{self, Job};
use crate::{Cancelamento, Erro, Limites};

const PASSO: Duration = Duration::from_millis(15);
/// Depois de encerrado o job, os pipes fecham na hora. Isto só impede a espera eterna caso
/// algum processo de fora tenha herdado um deles.
const ESPERA_DOS_PIPES: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Canal {
    Saida,
    Erros,
}

/// O que uma thread leitora entrega: o texto inteiro, ou `None` se passou do limite.
type Leitura = (Canal, Option<Vec<u8>>);

/// Roda `comando` isolado e devolve a saída padrão dele. Entrada e saídas são definidas aqui.
///
/// O processo e tudo o que ele abrir morrem juntos: ao terminar, ao passar de um limite,
/// ao ser cancelado ou se o programa que chamou cair.
pub fn executar(comando: Command, limites: &Limites, cancelamento: &Cancelamento) -> Result<String, Erro> {
    if cancelamento.cancelado() {
        return Err(Erro::Cancelado);
    }
    let job = Job::novo(limites.memoria).map_err(Erro::Isolamento)?;
    let mut filho = iniciar(comando, &job)?;

    let (envio, chegada) = channel();
    ler(filho.stdout.take(), Canal::Saida, limites.saida, envio.clone());
    ler(filho.stderr.take(), Canal::Erros, limites.erros, envio);
    let mut lidos = Lidos::default();

    let fim = esperar(&mut filho, limites, cancelamento, &chegada, &mut lidos);
    // Mesmo no sucesso: um neto ainda vivo seguraria o pipe aberto.
    job.encerrar();
    // Se já terminou, não há o que encerrar.
    let _ = filho.wait();
    let status = fim?;
    lidos.completar(&chegada, limites)?;
    lidos.resultado(status, &job, limites)
}

/// Cria o filho parado, põe no job e só então o deixa rodar: não há instante sem limite.
fn iniciar(mut comando: Command, job: &Job) -> Result<Child, Erro> {
    comando.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    job::criar_parado(&mut comando);
    let mut filho = comando.spawn().map_err(Erro::Inicio)?;
    if let Err(erro) = job.conter(&filho).and_then(|()| job::retomar(&filho)) {
        let _ = filho.kill();
        let _ = filho.wait();
        return Err(Erro::Isolamento(erro));
    }
    Ok(filho)
}

fn esperar(
    filho: &mut Child,
    limites: &Limites,
    cancelamento: &Cancelamento,
    chegada: &Receiver<Leitura>,
    lidos: &mut Lidos,
) -> Result<ExitStatus, Erro> {
    let inicio = Instant::now();
    loop {
        while let Ok(leitura) = chegada.try_recv() {
            lidos.guardar(leitura, limites)?;
        }
        if let Some(status) = filho.try_wait().map_err(Erro::Isolamento)? {
            return Ok(status);
        }
        if cancelamento.cancelado() {
            return Err(Erro::Cancelado);
        }
        if inicio.elapsed() >= limites.tempo {
            return Err(Erro::Tempo(limites.tempo));
        }
        std::thread::sleep(PASSO);
    }
}

/// Lê em outra thread: com o pipe cheio o filho travaria.
fn ler(fonte: Option<impl Read + Send + 'static>, canal: Canal, limite: usize, envio: Sender<Leitura>) {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(fonte) = fonte {
            // Uma leitura interrompida deixa um JSON incompleto, que o laudo recusa.
            let _ = fonte.take(limite as u64 + 1).read_to_end(&mut bytes);
        }
        // O receptor some quando a análise já foi dada por encerrada.
        let _ = envio.send((canal, (bytes.len() <= limite).then_some(bytes)));
    });
}

#[derive(Default)]
struct Lidos {
    saida: Option<Vec<u8>>,
    erros: Option<Vec<u8>>,
}

impl Lidos {
    fn guardar(&mut self, (canal, bytes): Leitura, limites: &Limites) -> Result<(), Erro> {
        let (destino, limite) = match canal {
            Canal::Saida => (&mut self.saida, limites.saida),
            Canal::Erros => (&mut self.erros, limites.erros),
        };
        *destino = Some(bytes.ok_or(Erro::SaidaExcessiva(limite))?);
        Ok(())
    }

    /// Espera o que ainda não chegou das duas saídas.
    fn completar(&mut self, chegada: &Receiver<Leitura>, limites: &Limites) -> Result<(), Erro> {
        while self.saida.is_none() || self.erros.is_none() {
            let leitura = chegada
                .recv_timeout(ESPERA_DOS_PIPES)
                .map_err(|_| Erro::Isolamento(io::Error::other("a saída do processo não foi fechada")))?;
            self.guardar(leitura, limites)?;
        }
        Ok(())
    }

    fn resultado(self, status: ExitStatus, job: &Job, limites: &Limites) -> Result<String, Erro> {
        let texto = |bytes: Option<Vec<u8>>| String::from_utf8_lossy(&bytes.unwrap_or_default()).into_owned();
        if status.success() {
            return Ok(texto(self.saida));
        }
        if job.faltou_memoria() {
            return Err(Erro::Memoria(limites.memoria));
        }
        // Só a saída com erro que o próprio filho escolheu (1) tem uma mensagem dele. Quem
        // morre quebrado, como num estouro de pilha, também escreve no erro padrão, e esse
        // texto não vale nem é repassado.
        match texto(self.erros).trim() {
            motivo if status.code() == Some(1) && !motivo.is_empty() => Err(Erro::DoFilho(motivo.to_owned())),
            _ => Err(Erro::Inesperado(status)),
        }
    }
}
