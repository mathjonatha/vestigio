//! A foto e a miniatura do arquivo na tela, pedidas quando o laudo diz que diferem. O
//! processo isolado decodifica; aqui só se guardam os pontos e as texturas.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use design_system::prelude::{Textura, Ui};
use isolamento::{Cancelamento, Figura};

type Resposta = Result<[Figura; 2], String>;

#[derive(Default)]
pub struct Figuras {
    /// De qual arquivo são as que estão aqui.
    de: Option<PathBuf>,
    chegada: Option<Receiver<Resposta>>,
    prontas: Option<Resposta>,
    texturas: Vec<Textura>,
}

impl Figuras {
    /// As duas texturas do arquivo, ou o que deu errado. `None` enquanto não chegam.
    pub fn de(&mut self, ui: &mut Ui, caminho: &Path, avisar: &Arc<dyn Fn() + Send + Sync>) -> Option<Result<&[Textura], &str>> {
        if self.de.as_deref() != Some(caminho) {
            self.texturas.drain(..).for_each(|t| t.destruir(ui));
            self.de = Some(caminho.to_owned());
            self.prontas = None;
            self.chegada = Some(pedir(caminho.to_owned(), Arc::clone(avisar)));
        }
        if let Some(resposta) = self.chegada.as_ref().and_then(|c| c.try_recv().ok()) {
            self.prontas = Some(resposta);
            self.chegada = None;
        }
        let figuras = match self.prontas.as_ref()? {
            Ok(figuras) => figuras,
            Err(motivo) => return Some(Err(motivo)),
        };
        // Outra janela, como a dos testes, precisa das texturas dela.
        if !self.texturas.iter().all(|t| t.serve(ui)) || self.texturas.is_empty() {
            self.texturas = figuras.iter().filter_map(|f| Textura::criar(ui, f.largura, f.altura, &f.rgba)).collect();
        }
        Some(Ok(&self.texturas))
    }

    /// Para os testes, que não têm o processo isolado.
    #[cfg(test)]
    pub fn com(de: PathBuf, figuras: [Figura; 2]) -> Self {
        Self { de: Some(de), prontas: Some(Ok(figuras)), ..Self::default() }
    }
}

fn pedir(caminho: PathBuf, avisar: Arc<dyn Fn() + Send + Sync>) -> Receiver<Resposta> {
    let (envio, chegada) = channel();
    std::thread::spawn(move || {
        let resposta = isolamento::figuras(&caminho, &Cancelamento::default()).map_err(|e| e.to_string());
        if envio.send(resposta).is_ok() {
            avisar();
        }
    });
    chegada
}
