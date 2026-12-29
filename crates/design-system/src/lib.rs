//! Design system do projeto: o único caminho entre o app e o CUI.
//!
//! - [`tokens`]: cor, espaço, ícone, tom e tamanho. Valores fechados, sem número solto.
//! - [`layout`]: coluna, linha, grade e rolagem.
//! - [`componentes`]: um arquivo por componente do CUI.
//! - [`compostos`]: blocos nossos, montados só com os itens acima.
//!
//! As regras ficam em `docs/design-system/`.

pub mod captura;
pub mod componentes;
pub mod compostos;
pub mod dialogos;
pub mod janela;
pub mod layout;
pub mod tokens;
mod ui;

pub use ui::{Atalho, Ui};

/// Tudo o que uma tela costuma precisar.
pub mod prelude {
    pub use crate::componentes::*;
    pub use crate::compostos::*;
    pub use crate::layout::*;
    pub use crate::tokens::*;
    pub use crate::{Atalho, Ui};
}
