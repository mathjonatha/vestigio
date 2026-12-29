//! A atualização do app: procura sozinha, instala em segundo plano e avisa. A internet fica
//! em outro processo (crate `atualizacao`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use atualizacao::Novidade;

/// Depois de abrir, para não disputar com o começo do app.
const PRIMEIRA: Duration = Duration::from_secs(4);
const INTERVALO: Duration = Duration::from_secs(6 * 60 * 60);

#[derive(Default)]
pub struct PainelAtualizacao {
    pub situacao: Option<Novidade>,
    /// Há uma procura em andamento.
    pub andando: bool,
    /// O usuário pediu para reiniciar, e há laudos que se perderiam.
    pub confirmar: bool,
    desligada: Arc<AtomicBool>,
    pedidos: Option<Sender<()>>,
    novidades: Option<Receiver<Evento>>,
}

enum Evento {
    Comecou,
    Novidade(Novidade),
}

impl PainelAtualizacao {
    /// Começa a cuidar das atualizações. Nos testes, que apontam outra pasta de
    /// configuração, e na versão de desenvolvimento, só quando pedido.
    pub fn ligar(&mut self, desligada: bool, avisar: impl Fn() + Send + 'static) {
        if let Ok(exe) = std::env::current_exe() {
            atualizacao::limpar(&exe);
        }
        let sozinha = !cfg!(debug_assertions) && std::env::var_os(mcp::VARIAVEL_PASTA).is_none();
        self.desligada = Arc::new(AtomicBool::new(desligada));
        let chave = Arc::clone(&self.desligada);
        let (pedidos, chegada) = channel::<()>();
        let (envio, novidades) = channel();
        std::thread::spawn(move || {
            let mut espera = PRIMEIRA;
            loop {
                let pedida = match chegada.recv_timeout(espera) {
                    Ok(()) => true,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => false,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                };
                espera = INTERVALO;
                if !pedida && (!sozinha || chave.load(Ordering::Relaxed)) {
                    continue;
                }
                let mandar = |evento| {
                    let _ = envio.send(evento);
                    avisar();
                };
                mandar(Evento::Comecou);
                atualizacao::procurar(|n| {
                    // O que falha sem ninguém ter pedido não incomoda: tenta-se de novo depois.
                    let calar = !pedida && matches!(n, Novidade::Falhou(_));
                    mandar(Evento::Novidade(if calar { Novidade::EmDia } else { n }));
                });
            }
        });
        (self.pedidos, self.novidades) = (Some(pedidos), Some(novidades));
    }

    pub fn definir(&self, desligada: bool) {
        self.desligada.store(desligada, Ordering::Relaxed);
    }

    pub fn procurar_agora(&mut self) {
        if let Some(pedidos) = &self.pedidos {
            self.andando = pedidos.send(()).is_ok();
        }
    }

    pub fn receber(&mut self) {
        for evento in self.novidades.iter().flat_map(Receiver::try_iter) {
            match evento {
                Evento::Comecou => self.andando = true,
                Evento::Novidade(n) => {
                    self.andando = matches!(n, Novidade::Baixando { .. });
                    // Uma versão já no lugar continua pronta, mesmo que a próxima procura falhe.
                    if self.pronta().is_none() || matches!(n, Novidade::Pronta { .. }) {
                        self.situacao = Some(n);
                    }
                }
            }
        }
    }

    /// A versão que já está no lugar e vale na próxima abertura, com o que mudou.
    pub fn pronta(&self) -> Option<(&str, &[String])> {
        match &self.situacao {
            Some(Novidade::Pronta { versao, novidades }) => Some((versao, novidades)),
            _ => None,
        }
    }

    /// Para a barra de baixo: só quando há algo acontecendo.
    pub fn resumo(&self) -> Option<String> {
        match &self.situacao {
            Some(Novidade::Baixando { versao, porcento }) => Some(format!("Baixando a versão {versao}: {porcento}%")),
            Some(Novidade::Pronta { versao, .. }) => Some(format!("Versão {versao} pronta: vale na próxima abertura")),
            _ => None,
        }
    }

    /// Abre a versão nova e fecha esta.
    pub fn reiniciar(&self) {
        let abriu = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).spawn());
        if abriu.is_ok() {
            design_system::janela::pedir_fim();
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_versao_pronta_nao_some_com_uma_falha_depois() {
        let mut painel = PainelAtualizacao::default();
        let (envio, novidades) = channel();
        painel.novidades = Some(novidades);
        let mandar = |n| envio.send(Evento::Novidade(n)).unwrap();
        mandar(Novidade::Baixando { versao: "9.0.0".into(), porcento: 40 });
        painel.receber();
        assert!(painel.andando && painel.resumo().unwrap().contains("40%"));
        mandar(Novidade::Pronta { versao: "9.0.0".into(), novidades: vec!["Mais rápido".into()] });
        mandar(Novidade::Falhou("sem internet".into()));
        painel.receber();
        assert_eq!(painel.pronta().unwrap().0, "9.0.0");
        assert!(!painel.andando);
    }
}
