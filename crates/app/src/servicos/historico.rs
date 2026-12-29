//! As procuras no computador (histórico dos navegadores e vestígios), fora da thread da
//! tela. Só acontecem quando o usuário pede e confirma.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use isolamento::{Cancelamento, Locais};
use nucleo::{Consulta, Falha, PastasDeNavegadores, consultar_navegadores};

/// O que se vai procurar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busca {
    Navegadores,
    /// Atalhos recentes, Lixeira e registro de impressão.
    EsteComputador,
}

type Vestigios = Arc<dyn Fn(&Path) -> Consulta + Send + Sync>;

pub struct Historico {
    pastas: PastasDeNavegadores,
    vestigios: Vestigios,
    envio: Sender<(u64, Consulta)>,
    chegada: Receiver<(u64, Consulta)>,
}

/// Sem pastas e sem lugares, nada é lido: o app informa os do usuário e os testes, os deles.
impl Default for Historico {
    fn default() -> Self {
        Self::em(PastasDeNavegadores::default(), Arc::new(|_| Consulta::default()))
    }
}

impl Historico {
    pub fn em(pastas: PastasDeNavegadores, vestigios: Vestigios) -> Self {
        let (envio, chegada) = channel();
        Self { pastas, vestigios, envio, chegada }
    }

    /// Com os navegadores do usuário e os vestígios deste computador, estes lidos no
    /// processo isolado.
    pub fn do_usuario() -> Self {
        let locais = Locais::deste_computador();
        let vestigios = move |arquivo: &Path| {
            isolamento::procurar_vestigios(&locais, arquivo, &Cancelamento::default()).unwrap_or_else(|e| {
                let falha = Falha::nova("vestígios deste computador", "a procura não terminou").com_detalhe(e.to_string());
                Consulta { dados: Vec::new(), falhas: vec![falha] }
            })
        };
        Self::em(PastasDeNavegadores::do_usuario(), Arc::new(vestigios))
    }

    /// `pedido` volta com a resposta, para ela ir ao item certo.
    pub fn procurar(&self, busca: Busca, pedido: u64, arquivo: PathBuf, avisar: Arc<dyn Fn() + Send + Sync>) {
        let (pastas, vestigios, envio) = (self.pastas.clone(), Arc::clone(&self.vestigios), self.envio.clone());
        std::thread::spawn(move || {
            let consulta = match busca {
                Busca::Navegadores => consultar_navegadores(&pastas, &arquivo),
                Busca::EsteComputador => vestigios(&arquivo),
            };
            if envio.send((pedido, consulta)).is_ok() {
                avisar();
            }
        });
    }

    pub fn proxima(&self) -> Option<(u64, Consulta)> {
        self.chegada.try_recv().ok()
    }
}
