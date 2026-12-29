//! Pedaços de tela que conhecem o domínio (laudo, certeza). O que servir a qualquer
//! assunto vai para `design_system::compostos`.

mod corte;
mod selo_certeza;
mod tabela_dados;

pub use corte::meio;
pub use selo_certeza::selo_certeza;
pub use tabela_dados::tabela_dados;
