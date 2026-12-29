//! Contêineres. Regras de espaçamento em `docs/design-system/fundamentos.md`.

mod caixa;
mod revelar;
mod rolagem;
mod separadores;

pub use caixa::{Alinhar, Caixa, Distribuir};
pub use revelar::Revelar;
pub use rolagem::Rolagem;
pub use separadores::{espacador, separador};
