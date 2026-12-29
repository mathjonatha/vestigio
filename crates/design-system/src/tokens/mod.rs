//! Valores visuais do projeto. Todos são tipos fechados: não existe cor em hexadecimal
//! nem medida solta fora daqui.

mod cor;
mod espaco;
pub(crate) mod icone;
mod tamanho;
mod tom;

pub use cor::Cor;
pub use espaco::Espaco;
pub use icone::Icone;
pub use tamanho::{Medida, Tamanho};
pub use tom::Tom;
