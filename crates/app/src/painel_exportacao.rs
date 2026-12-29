//! O estado de "Exportar laudo". A geração é do serviço, em outra thread.

use std::collections::HashSet;
use std::path::PathBuf;

use design_system::prelude::CampoTexto;
use nucleo::Laudo;
use relatorio::Formato;

use crate::servicos::exportacao::{Exportacao, Pedido, Resposta};

/// Na ordem das opções da tela.
pub const FORMATOS: [&str; 3] = ["PDF", "Planilha", "Os dois"];

pub struct PainelExportacao {
    pub aberto: bool,
    /// Os itens marcados, pelo `id` deles.
    pub marcados: HashSet<u64>,
    pub formato: usize,
    pub manifesto: bool,
    pub responsavel: CampoTexto,
    pub caso: CampoTexto,
    /// Escolhida pelo usuário; o app não presume nenhuma.
    pub pasta: Option<PathBuf>,
    pub ocupado: bool,
    pub resultado: Option<Resposta>,
    servico: Option<Exportacao>,
}

impl Default for PainelExportacao {
    fn default() -> Self {
        Self {
            aberto: false,
            marcados: HashSet::new(),
            formato: 0,
            manifesto: false,
            responsavel: CampoTexto::novo(200),
            caso: CampoTexto::novo(200),
            pasta: None,
            ocupado: false,
            resultado: None,
            servico: None,
        }
    }
}

impl PainelExportacao {
    pub fn com(servico: Exportacao) -> Self {
        Self { servico: Some(servico), ..Self::default() }
    }

    pub fn abrir(&mut self, marcados: HashSet<u64>) {
        self.aberto = true;
        self.marcados = marcados;
        self.resultado = None;
    }

    pub fn pedir(&mut self, laudos: Vec<Laudo>) {
        let (Some(servico), Some(pasta)) = (&self.servico, &self.pasta) else { return };
        if laudos.is_empty() || self.ocupado {
            return;
        }
        let formatos = match self.formato {
            0 => vec![Formato::Pdf],
            1 => vec![Formato::Planilha],
            _ => vec![Formato::Pdf, Formato::Planilha],
        };
        servico.pedir(Pedido {
            laudos,
            formatos,
            manifesto: self.manifesto,
            responsavel: self.responsavel.texto(),
            caso: self.caso.texto(),
            pasta: pasta.clone(),
        });
        self.ocupado = true;
        self.resultado = None;
    }

    pub fn receber(&mut self) {
        if let Some(resposta) = self.servico.as_ref().and_then(Exportacao::proxima) {
            self.ocupado = false;
            self.resultado = Some(resposta);
        }
    }
}
