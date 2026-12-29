use crate::TipoSecao;
use crate::analisadores::TODOS;

/// Nome e seção de cada analisador, na ordem do laudo.
pub fn analisadores() -> Vec<(&'static str, TipoSecao)> {
    TODOS.iter().map(|a| (a.nome(), a.secao())).collect()
}
