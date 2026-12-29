//! Compara dois arquivos pelas fichas extraídas no processo isolado
//! ([`nucleo::extrair_impressao`]).
//!
//! Três regras valem em tudo: o que é idêntico não se distingue; não achar é resposta; e
//! direção ("um deu origem ao outro") só com prova.

mod comparar;
mod imagem;
mod texto;

pub use comparar::{Camada, Comparacao, Relacao, comparar};
