//! Bindings diretos do CUI, a biblioteca de interface em C de `vendor/cui`.
//!
//! Regra do projeto: só o crate `design-system` usa este crate. O resto do app
//! usa os componentes seguros de lá.

#![allow(non_camel_case_types, non_snake_case, clippy::all)]

#[rustfmt::skip]
mod gerado;

pub use gerado::*;
