//! O estado dos casos salvos. O banco é local e pequeno: é usado na thread da tela.

use std::path::Path;

use casos::{Banco, CasoInfo};
use design_system::prelude::CampoTexto;

/// Uma decisão que apaga algo guardado e por isso é confirmada antes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Confirmacao {
    Excluir(i64),
    /// O item da lista, pelo `id` dele.
    Tirar(u64),
}

pub struct PainelCasos {
    pub aberto: bool,
    pub lista: Vec<CasoInfo>,
    /// O caso aberto: id e nome.
    pub atual: Option<(i64, String)>,
    /// O que deu errado na última operação.
    pub erro: Option<String>,
    pub confirmar: Option<Confirmacao>,
    pub novo_nome: CampoTexto,
    pub nome: CampoTexto,
    pub anotacoes: CampoTexto,
    banco: Option<Banco>,
}

impl Default for PainelCasos {
    fn default() -> Self {
        Self {
            aberto: false,
            lista: Vec::new(),
            atual: None,
            erro: None,
            confirmar: None,
            novo_nome: CampoTexto::novo(200),
            nome: CampoTexto::novo(200),
            anotacoes: CampoTexto::novo(20_000),
            banco: None,
        }
    }
}

impl PainelCasos {
    pub fn abrir_banco(&mut self, pasta: &Path) {
        match Banco::abrir(pasta) {
            Ok(banco) => {
                self.banco = Some(banco);
                self.erro = None;
                self.atualizar_lista();
            }
            Err(e) => self.erro = Some(e.to_string()),
        }
    }

    pub fn disponivel(&self) -> bool {
        self.banco.is_some()
    }

    /// Faz uma operação no banco; o erro fica à vista.
    pub fn no_banco<R>(&mut self, operacao: impl FnOnce(&mut Banco) -> Result<R, casos::Erro>) -> Option<R> {
        match operacao(self.banco.as_mut()?) {
            Ok(r) => {
                self.erro = None;
                Some(r)
            }
            Err(e) => {
                self.erro = Some(e.to_string());
                None
            }
        }
    }

    /// Relê a lista: outra janela pode ter mudado.
    pub fn atualizar_lista(&mut self) {
        if let Some(lista) = self.no_banco(|b| b.casos()) {
            self.lista = lista;
        }
    }
}
