//! O app como servidor MCP, só por stdio, e o que o cerca: quem pode chamar, quais pastas,
//! o registro das chamadas e a conexão com cada programa de IA.
//!
//! O programa chama [`atender`] no começo do `main`. A tela usa [`Central`].

mod arquivo;
mod caminho;
mod central;
pub mod clientes;
mod conexao;
mod config;
mod corte;
mod entrada;
mod limite;
mod registro;
mod resposta;
mod salvos;
mod servidor;

pub use caminho::{Recusa, permitido};
pub use central::{Central, Linha, Quadro, Resultado, Situacao};
pub use config::{Ajustes, Armazem, Config, VARIAVEL_PASTA};
pub use registro::Entrada;
pub use servidor::atender;
