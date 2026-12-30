//! A foto ao lado da miniatura que ela guarda, quando as duas diferem.

use std::path::Path;

use design_system::prelude::*;
use nucleo::Laudo;

use crate::vista_laudo::VistaLaudo;

pub const TITULO: &str = "A foto e a miniatura dela";

pub fn ha(laudo: &Laudo) -> bool {
    laudo.alertas.iter().any(|a| a.titulo == nucleo::ALERTA_MINIATURA)
}

pub fn mostrar(ui: &mut Ui, laudo: &Laudo, vista: &mut VistaLaudo) {
    Secao::nova(TITULO, Icone::ATENCAO).mostrar(ui, |ui| {
        Texto::secundario("A miniatura pode mostrar a imagem de antes de um recorte ou de uma tarja.").mostrar(ui);
        let largura = if ui.estreita() { ui.area().0 - 60.0 } else { 300.0 };
        match vista.figuras.de(ui, Path::new(&laudo.caminho), &vista.avisar) {
            None => giro(ui),
            Some(Err(motivo)) => Texto::secundario(motivo).mostrar(ui),
            Some(Ok(texturas)) => {
                Caixa::linha().espaco(Espaco::M).quebrar().mostrar(ui, |ui| {
                    for (textura, rotulo) in texturas.iter().zip(["A foto", "A miniatura gravada nela"]) {
                        Caixa::coluna().espaco(Espaco::Xxs).mostrar(ui, |ui| {
                            Texto::rotulo(rotulo).mostrar(ui);
                            textura.mostrar(ui, largura);
                        });
                    }
                });
            }
        }
    });
}
