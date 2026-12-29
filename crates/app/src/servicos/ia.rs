//! O trabalho de "Conectar IA" numa thread própria: a tela nunca espera o disco.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

use design_system::prelude::Tom;
use mcp::clientes::Cliente;
use mcp::{Central, Quadro, Resultado};

pub enum Pedido {
    /// Só reler a situação.
    Atualizar,
    Conectar(Cliente),
    Desconectar(Cliente),
    Testar(Cliente),
    /// Tira o bloqueio por excesso de pedidos.
    Liberar(Cliente),
    AdicionarPasta(PathBuf),
    RemoverPasta(PathBuf),
    /// `None`: a IA não grava mais laudos.
    PastaDeLaudos(Option<PathBuf>),
}

/// O que dizer ao usuário sobre o último pedido.
#[derive(Clone, Debug)]
pub struct Aviso {
    pub tom: Tom,
    pub titulo: String,
    pub descricao: String,
    /// Texto para colar à mão na configuração do programa.
    pub trecho: Option<String>,
}

impl Aviso {
    fn novo(tom: Tom, titulo: impl Into<String>, descricao: impl Into<String>) -> Self {
        Self { tom, titulo: titulo.into(), descricao: descricao.into(), trecho: None }
    }
}

pub struct Resposta {
    pub quadro: Quadro,
    pub aviso: Option<Aviso>,
}

/// Os pedidos são atendidos um por vez, na ordem.
pub struct Ia {
    pedidos: Sender<Pedido>,
    respostas: Receiver<Resposta>,
}

impl Ia {
    /// `avisar` é chamado quando há uma resposta para [`Ia::proxima`].
    pub fn nova(central: Central, avisar: impl Fn() + Send + 'static) -> Self {
        let (pedidos, chegada) = channel();
        let (envio, respostas) = channel();
        std::thread::spawn(move || {
            for pedido in chegada {
                let aviso = atender(&central, pedido);
                if envio.send(Resposta { quadro: central.quadro(), aviso }).is_err() {
                    return; // a janela fechou
                }
                avisar();
            }
        });
        Self { pedidos, respostas }
    }

    pub fn pedir(&self, pedido: Pedido) {
        // Só falha se a thread tiver caído, e aí não há quem atenda.
        let _ = self.pedidos.send(pedido);
    }

    pub fn proxima(&self) -> Option<Resposta> {
        self.respostas.try_recv().ok()
    }
}

fn atender(central: &Central, pedido: Pedido) -> Option<Aviso> {
    let falha = |titulo: &str, motivo: String| Some(Aviso::novo(Tom::Perigo, titulo, motivo));
    match pedido {
        Pedido::Atualizar => None,
        Pedido::Conectar(cliente) => match central.conectar(cliente) {
            Ok(resultado) => Some(conectado(central, cliente, resultado)),
            Err(motivo) => falha("Não foi possível conectar", motivo),
        },
        Pedido::Desconectar(cliente) => match central.desconectar(cliente) {
            Ok(()) => Some(Aviso::novo(
                Tom::Sucesso,
                format!("{} desconectado", cliente.nome()),
                format!("A permissão já não vale. Reinicie o {} para ele esquecer o servidor.", cliente.nome()),
            )),
            Err(motivo) => falha("A desconexão ficou incompleta", motivo),
        },
        Pedido::Liberar(cliente) => match central.liberar(cliente) {
            Ok(()) => Some(Aviso::novo(Tom::Sucesso, format!("{} liberado", cliente.nome()), "Os pedidos dele voltam a ser atendidos.")),
            Err(motivo) => falha("Não foi possível liberar", motivo),
        },
        Pedido::Testar(cliente) => match central.testar(cliente) {
            Ok(()) => Some(Aviso::novo(Tom::Sucesso, "O servidor respondeu", "Ele abre e oferece as ferramentas.")),
            Err(motivo) => falha("O teste falhou", motivo),
        },
        Pedido::AdicionarPasta(pasta) => central.adicionar_pasta(&pasta).err().and_then(|m| falha("A pasta não foi adicionada", m)),
        Pedido::RemoverPasta(pasta) => central.remover_pasta(&pasta).err().and_then(|m| falha("A pasta não foi removida", m)),
        Pedido::PastaDeLaudos(pasta) => {
            central.definir_pasta_de_laudos(pasta.as_deref()).err().and_then(|m| falha("A pasta de laudos não mudou", m))
        }
    }
}

/// Depois de gravar, o servidor é testado de verdade antes de se dizer que deu certo.
fn conectado(central: &Central, cliente: Cliente, resultado: Resultado) -> Aviso {
    let nome = cliente.nome();
    let nuvem = if cliente.local() {
        ""
    } else {
        " O que ele receber vai para o provedor do modelo: nome e pasta do arquivo, autor, programa, datas e o resto do laudo, nunca o título, o assunto ou o conteúdo."
    };
    let teste = central.testar(cliente);
    match (resultado, teste) {
        (_, Err(motivo)) => Aviso::novo(Tom::Perigo, "A entrada foi gravada, mas o teste falhou", motivo),
        (Resultado::Feito, Ok(())) => Aviso::novo(
            Tom::Sucesso,
            format!("{nome} conectado"),
            format!("O servidor respondeu ao teste. Reinicie o {nome} para ele ver o servidor.{nuvem}"),
        ),
        (Resultado::ColarTrecho { motivo, trecho }, Ok(())) => Aviso {
            trecho: Some(trecho),
            ..Aviso::novo(
                Tom::Atencao,
                "Falta colar o trecho",
                format!("O arquivo não foi alterado porque {motivo}. Cole o trecho abaixo nele e reinicie o {nome}.{nuvem}"),
            )
        },
    }
}
