use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use isolamento::{Cancelamento, MAXIMO_SIMULTANEAS, simultaneas_agora};
use nucleo::Laudo;

pub struct Resultado {
    pub laudo: Laudo,
    pub json: String,
    /// Quando o laudo veio de um caso guardado, a data dele.
    pub salvo_em: Option<String>,
}

/// Um arquivo a analisar.
pub struct Pedido {
    /// Devolvido com o resultado: diz a qual pedido ele responde.
    pub numero: u64,
    pub caminho: PathBuf,
    pub cancelamento: Cancelamento,
}

type Mensagem = (u64, Result<Resultado, String>);

/// Análises ao mesmo tempo nos testes; o app decide pela memória livre.
#[cfg(test)]
const SIMULTANEAS: usize = 2;
/// De quanto em quanto tempo quem espera a vez olha a memória outra vez.
const NOVA_OLHADA: Duration = Duration::from_millis(250);

/// Quantas podem rodar agora.
type Limite = Box<dyn Fn() -> usize + Send + Sync>;

/// Deixa passar só quantas análises o momento aguenta.
struct Portao {
    em_uso: Mutex<usize>,
    saiu: Condvar,
    limite: Limite,
}

impl Portao {
    fn entrar(&self, cancelamento: &Cancelamento) {
        let mut em_uso = self.em_uso.lock().unwrap_or_else(PoisonError::into_inner);
        // A primeira sempre passa; a cancelada não vai gastar nada.
        while *em_uso > 0 && *em_uso >= (self.limite)() && !cancelamento.cancelado() {
            em_uso = self.saiu.wait_timeout(em_uso, NOVA_OLHADA).unwrap_or_else(PoisonError::into_inner).0;
        }
        *em_uso += 1;
    }

    fn sair(&self) {
        *self.em_uso.lock().unwrap_or_else(PoisonError::into_inner) -= 1;
        self.saiu.notify_one();
    }
}

/// Fila única de análises em segundo plano.
pub struct Analise {
    fila: Sender<Pedido>,
    chegada: Receiver<Mensagem>,
}

impl Analise {
    /// `avisar` é chamado quando há um resultado para [`Analise::proximo`].
    pub fn nova(avisar: impl Fn() + Send + Sync + 'static) -> Self {
        Self::montar(MAXIMO_SIMULTANEAS, Box::new(simultaneas_agora), avisar, processar)
    }

    /// Com outro trabalho no lugar da análise, para os testes controlarem quando ela termina.
    #[cfg(test)]
    pub fn com(
        avisar: impl Fn() + Send + Sync + 'static,
        processar: impl Fn(&Path, &Cancelamento) -> Result<Resultado, String> + Send + Sync + 'static,
    ) -> Self {
        Self::montar(SIMULTANEAS, Box::new(|| SIMULTANEAS), avisar, processar)
    }

    fn montar(
        threads: usize,
        limite: Limite,
        avisar: impl Fn() + Send + Sync + 'static,
        processar: impl Fn(&Path, &Cancelamento) -> Result<Resultado, String> + Send + Sync + 'static,
    ) -> Self {
        let portao = Arc::new(Portao { em_uso: Mutex::new(0), saiu: Condvar::new(), limite });
        let (fila, pedidos) = channel::<Pedido>();
        let (envio, chegada) = channel();
        let pedidos = Arc::new(Mutex::new(pedidos));
        let trabalho = Arc::new((avisar, processar));
        for _ in 0..threads {
            let (pedidos, envio, trabalho) = (Arc::clone(&pedidos), envio.clone(), Arc::clone(&trabalho));
            let portao = Arc::clone(&portao);
            std::thread::spawn(move || {
                let (avisar, processar) = &*trabalho;
                while let Some(pedido) = retirar(&pedidos) {
                    portao.entrar(&pedido.cancelamento);
                    let resultado = processar(&pedido.caminho, &pedido.cancelamento);
                    portao.sair();
                    if envio.send((pedido.numero, resultado)).is_err() {
                        return; // a janela fechou
                    }
                    avisar();
                }
            });
        }
        Self { fila, chegada }
    }

    /// Põe os arquivos no fim da fila.
    pub fn iniciar(&self, pedidos: Vec<Pedido>) {
        for pedido in pedidos {
            // Só falha se as duas threads tiverem caído, e não há outra que atenda.
            let _ = self.fila.send(pedido);
        }
    }

    pub fn proximo(&self) -> Option<Mensagem> {
        self.chegada.try_recv().ok()
    }
}

/// O próximo pedido, esperando se não houver. `None` quando a fila foi fechada.
fn retirar(pedidos: &Mutex<Receiver<Pedido>>) -> Option<Pedido> {
    pedidos.lock().ok()?.recv().ok()
}

fn processar(caminho: &Path, cancelamento: &Cancelamento) -> Result<Resultado, String> {
    let json = isolamento::analisar(caminho, cancelamento).map_err(|e| e.to_string())?;
    let laudo = Laudo::de_json(&json).map_err(|e| e.to_string())?;
    Ok(Resultado { laudo, json, salvo_em: None })
}

#[cfg(test)]
mod testes {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    /// O limite é revisto durante a execução: com 1 passa uma de cada vez, com 3, três.
    #[test]
    fn o_limite_vale_durante_a_execucao() {
        let limite = Arc::new(AtomicUsize::new(1));
        let (rodando, maximo) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let lido = Arc::clone(&limite);
        let (dentro, pico) = (Arc::clone(&rodando), Arc::clone(&maximo));
        let analise = Analise::montar(
            4,
            Box::new(move || lido.load(Ordering::SeqCst)),
            || {},
            move |_, _| {
                pico.fetch_max(dentro.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(40));
                dentro.fetch_sub(1, Ordering::SeqCst);
                Err("x".into())
            },
        );
        let rodada = |quantos: u64| {
            let pedido = |n| Pedido { numero: n, caminho: "a".into(), cancelamento: Cancelamento::default() };
            analise.iniciar((0..quantos).map(pedido).collect());
            for _ in 0..quantos {
                let (_, resultado) = analise.chegada.recv_timeout(Duration::from_secs(20)).unwrap();
                assert!(resultado.is_err());
            }
            maximo.swap(0, Ordering::SeqCst)
        };
        assert_eq!(rodada(6), 1);
        limite.store(3, Ordering::SeqCst);
        assert_eq!(rodada(9), 3);
    }
}
