//! O estado da tela "Conectar IA". As mudanças são feitas pelo serviço, em outra thread.

use mcp::Quadro;

use crate::servicos::ia::{Aviso, Ia, Pedido};

#[derive(Default)]
pub struct PainelIa {
    pub aberto: bool,
    /// `None` até o serviço responder pela primeira vez.
    pub quadro: Option<Quadro>,
    pub aviso: Option<Aviso>,
    /// Pedidos ainda sem resposta.
    pub ocupado: usize,
    servico: Option<Ia>,
}

impl PainelIa {
    pub fn com(servico: Ia) -> Self {
        let mut painel = Self { servico: Some(servico), ..Self::default() };
        painel.pedir(Pedido::Atualizar);
        painel
    }

    pub fn abrir(&mut self) {
        self.aberto = true;
        self.aviso = None;
        self.pedir(Pedido::Atualizar);
    }

    pub fn pedir(&mut self, pedido: Pedido) {
        if let Some(servico) = &self.servico {
            self.ocupado += 1;
            servico.pedir(pedido);
        }
    }

    /// Recebe o que o serviço respondeu desde o último quadro.
    pub fn receber(&mut self) {
        while let Some(resposta) = self.servico.as_ref().and_then(Ia::proxima) {
            self.ocupado = self.ocupado.saturating_sub(1);
            self.quadro = Some(resposta.quadro);
            if resposta.aviso.is_some() {
                self.aviso = resposta.aviso;
            }
        }
    }
}
