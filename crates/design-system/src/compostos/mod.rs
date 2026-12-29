//! Blocos do projeto, montados só com tokens, layout e componentes. Sem `unsafe` e sem `cui_sys`.

mod cabecalho;
mod secao;
mod texto_longo;

pub use cabecalho::Cabecalho;
pub use secao::Secao;
pub use texto_longo::{TextoLongo, quebrar_palavras};
