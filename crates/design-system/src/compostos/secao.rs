use crate::Ui;
use crate::componentes::{Texto, icone};
use crate::layout::Caixa;
use crate::tokens::{Cor, Espaco, Icone, Medida};

/// Grupo de conteúdo com título e ícone, sem borda própria.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Secao<'a> {
    titulo: &'a str,
    icone: Icone,
}

impl<'a> Secao<'a> {
    pub fn nova(titulo: &'a str, icone: Icone) -> Self {
        Self { titulo, icone }
    }

    pub fn mostrar<R>(self, ui: &mut Ui, conteudo: impl FnOnce(&mut Ui) -> R) -> R {
        Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::S).mostrar(ui, |ui| {
            Caixa::linha().espaco(Espaco::Xs).mostrar(ui, |ui| {
                icone(ui, self.icone, Cor::TextoSecundario);
                Texto::subtitulo(self.titulo).mostrar(ui);
            });
            conteudo(ui)
        })
    }
}
