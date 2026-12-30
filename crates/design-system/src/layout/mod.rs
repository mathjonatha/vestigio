//! Contêineres. Regras de espaçamento em `docs/design-system/fundamentos.md`.

mod caixa;
mod revelar;
mod rolagem;
mod separadores;

/// Largura máxima de formulários e textos, para a linha não ficar comprida demais.
pub const LARGURA_DE_LEITURA: f32 = 760.0;

pub use caixa::{Alinhar, Caixa, Distribuir};
pub use revelar::Revelar;
pub use rolagem::Rolagem;
pub use separadores::{espacador, separador};
