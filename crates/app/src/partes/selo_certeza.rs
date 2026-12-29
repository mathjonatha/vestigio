use design_system::prelude::*;
use nucleo::Certeza;

pub fn selo_certeza(ui: &mut Ui, certeza: Certeza) {
    match certeza {
        Certeza::Fato => Selo::novo("Fato", Tom::Sucesso).icone(Icone::FATO),
        Certeza::Indicio => Selo::novo("Indício", Tom::Atencao).icone(Icone::INDICIO),
    }
    .mostrar(ui);
}
