//! Blocos do projeto, montados só com tokens, layout e componentes. Sem `unsafe` e sem `cui_sys`.

mod cabecalho;
mod linha_ajuste;
mod secao;
mod texto_longo;
mod topo;

pub use cabecalho::Cabecalho;
pub use linha_ajuste::LinhaAjuste;
pub use secao::Secao;
pub use texto_longo::{TextoLongo, quebrar_palavras};
pub use topo::{Topo, rodape};
