use cui_sys as sys;

use crate::Ui;
use crate::tokens::Icone;

/// O que aconteceu na área neste quadro.
#[derive(Debug, PartialEq, Eq)]
pub enum Entrega {
    Nada,
    /// Clique ou Enter: abra o seletor de arquivos.
    Procurar,
    Soltos(Vec<String>),
}

/// Área que recebe arquivos arrastados do Explorer.
#[must_use = "chame .mostrar(ui)"]
pub struct AreaArquivos<'a> {
    id: &'a str,
    titulo: &'a str,
    descricao: &'a str,
    compacta: bool,
}

impl<'a> AreaArquivos<'a> {
    pub fn nova(id: &'a str, titulo: &'a str, descricao: &'a str) -> Self {
        Self { id, titulo, descricao, compacta: false }
    }

    /// Versão de uma linha.
    pub fn compacta(mut self) -> Self {
        self.compacta = true;
        self
    }

    pub fn mostrar(self, ui: &mut Ui) -> Entrega {
        let opcoes = sys::cui_dropzone_opts {
            title: ui.c(self.titulo),
            description: ui.c(self.descricao),
            icon: Icone::ENVIAR_ARQUIVO.ptr(),
            compact: self.compacta,
            ..Default::default()
        };
        // SAFETY: ctx, textos e opções válidos.
        match unsafe { sys::cui_dropzone_ex(ui.ctx(), ui.c(self.id), &opcoes) } {
            0 => Entrega::Nada,
            n if n < 0 => Entrega::Procurar,
            n => Entrega::Soltos(ui.ler_soltos(n)),
        }
    }
}
