//! Gera e grava os laudos exportados fora da thread da tela.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use nucleo::Laudo;
use relatorio::{Formato, Relatorio};

pub struct Pedido {
    pub laudos: Vec<Laudo>,
    pub formatos: Vec<Formato>,
    pub manifesto: bool,
    pub responsavel: String,
    pub caso: String,
    pub pasta: PathBuf,
}

/// Um documento gravado.
#[derive(Clone, Debug)]
pub struct Gerado {
    pub caminho: PathBuf,
    pub sha256: String,
}

pub type Resposta = Result<Vec<Gerado>, String>;

pub struct Exportacao {
    envio: Sender<Resposta>,
    chegada: Receiver<Resposta>,
    avisar: Arc<dyn Fn() + Send + Sync>,
}

impl Exportacao {
    /// `avisar` é chamado quando há uma resposta para [`Exportacao::proxima`].
    pub fn nova(avisar: impl Fn() + Send + Sync + 'static) -> Self {
        let (envio, chegada) = channel();
        Self { envio, chegada, avisar: Arc::new(avisar) }
    }

    pub fn pedir(&self, pedido: Pedido) {
        let (envio, avisar) = (self.envio.clone(), Arc::clone(&self.avisar));
        std::thread::spawn(move || {
            // Se a janela fechou, não há a quem avisar.
            if envio.send(gravar(&pedido)).is_ok() {
                avisar();
            }
        });
    }

    pub fn proxima(&self) -> Option<Resposta> {
        self.chegada.try_recv().ok()
    }
}

/// Cada arquivo é criado como novo: nada no disco é sobrescrito.
pub fn gravar(pedido: &Pedido) -> Resposta {
    let preenchido = |texto: &String| Some(texto.trim().to_owned()).filter(|t| !t.is_empty());
    let (responsavel, caso) = (preenchido(&pedido.responsavel), preenchido(&pedido.caso));
    let relatorio = Relatorio {
        laudos: &pedido.laudos,
        quando: jiff::Zoned::now(),
        versao_app: env!("CARGO_PKG_VERSION"),
        responsavel: responsavel.as_deref(),
        caso: caso.as_deref(),
        pedido_por_ia: false,
    };
    let feitos = relatorio::exportar(&relatorio, &pedido.formatos, pedido.manifesto, |nome, bytes| {
        relatorio::gravar_novo(&pedido.pasta, nome, bytes)
    });
    let feitos = feitos.map_err(|e| e.to_string())?;
    Ok(feitos.into_iter().map(|d| Gerado { caminho: pedido.pasta.join(d.nome), sha256: d.sha256 }).collect())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn grava_sem_passar_por_cima_e_informa_o_hash() {
        let pasta = tempfile::tempdir().unwrap();
        let analisado = pasta.path().join("a.pdf");
        std::fs::write(&analisado, b"%PDF-1.7\n").unwrap();
        let pedido = Pedido {
            laudos: vec![nucleo::analisar(&analisado).unwrap()],
            formatos: vec![Formato::Pdf, Formato::Planilha],
            manifesto: true,
            responsavel: "  ".into(),
            caso: String::new(),
            pasta: pasta.path().into(),
        };
        let (primeiro, segundo) = (gravar(&pedido).unwrap(), gravar(&pedido).unwrap());
        assert_eq!(primeiro.len(), 3);
        for gerado in primeiro.iter().chain(&segundo) {
            assert_eq!(relatorio::sha256(&std::fs::read(&gerado.caminho).unwrap()), gerado.sha256);
        }
        assert!(segundo[0].caminho.to_string_lossy().ends_with("(2).pdf"));
        assert_eq!(std::fs::read(&analisado).unwrap(), b"%PDF-1.7\n");
        let sem_pasta = Pedido { pasta: pasta.path().join("nao-existe"), ..pedido };
        assert!(gravar(&sem_pasta).unwrap_err().contains("não pôde ser gravado"));
    }
}
