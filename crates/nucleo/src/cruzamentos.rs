//! Passos que rodam sobre o laudo já montado, sem abrir o arquivo de novo: cruzam o que
//! os analisadores acharam. Cada achado é um indício a investigar; nada aqui soma pontos
//! nem dá veredito.

mod ausencias;
mod cadeia;
mod contradicoes;
mod instante;
mod linha_do_tempo;

use crate::Laudo;
use crate::analisadores::{ALERTA_REGRAVADO, ALERTA_RETIRADO};

/// Refaz os cruzamentos. Chamado depois dos analisadores e de cada consulta que acrescenta
/// dados ao laudo.
pub(crate) fn aplicar(laudo: &mut Laudo) {
    agrupar_alertas(laudo);
    laudo.contradicoes = contradicoes::procurar(laudo);
    laudo.ausencias = ausencias::procurar(laudo);
    laudo.linha_do_tempo = linha_do_tempo::montar(laudo);
    let historia = cadeia::montar(laudo);
    laudo.cadeia = historia.passos;
    laudo.lacunas = historia.lacunas;
}

/// Dois alertas sobre o mesmo fato viram um: o mais informativo fica.
fn agrupar_alertas(laudo: &mut Laudo) {
    if laudo.alertas.iter().any(|a| a.titulo == ALERTA_RETIRADO) {
        laudo.alertas.retain(|a| a.titulo != ALERTA_REGRAVADO);
    }
}
