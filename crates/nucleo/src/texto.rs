//! A separação entre o que o programa escreveu e o que veio do arquivo, garantida pelo
//! compilador. Nomes de campo, fontes, alertas e motivos de falha são [`Fixo`]: só se
//! constroem de texto escrito no código e de números. Tudo o que sai do arquivo vai no
//! valor de um dado ou no `detalhe`, que não vão para fora do app sem liberação.

use std::borrow::Cow;
use std::fmt;
use std::ops::Deref;

use serde::{Deserialize, Serialize};

use crate::{Data, Valor};

/// Texto do programa.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Fixo(Cow<'static, str>);

impl Fixo {
    /// Junta pedaços de texto do programa e números.
    pub fn compor(partes: &[&dyn Parte]) -> Self {
        let mut texto = String::new();
        for parte in partes {
            parte.escrever(&mut texto);
        }
        Self(texto.into())
    }
}

impl Fixo {
    /// `n` seguido da forma certa do singular ou do plural.
    pub fn contar(n: usize, um: &'static str, varios: &'static str) -> Self {
        Self::compor(&[&n, &" ", &if n == 1 { um } else { varios }])
    }
}

impl From<&'static str> for Fixo {
    fn from(texto: &'static str) -> Self {
        Self(Cow::Borrowed(texto))
    }
}

impl Deref for Fixo {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Fixo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self)
    }
}

impl PartialEq<str> for Fixo {
    fn eq(&self, outro: &str) -> bool {
        &**self == outro
    }
}

impl PartialEq<&str> for Fixo {
    fn eq(&self, outro: &&str) -> bool {
        &**self == *outro
    }
}

/// O que pode entrar num [`Fixo`]. Selado: um `String` nunca entra.
pub trait Parte: selo::Selado {
    fn escrever(&self, destino: &mut String);
}

mod selo {
    pub trait Selado {}
}

impl selo::Selado for &'static str {}
impl Parte for &'static str {
    fn escrever(&self, destino: &mut String) {
        destino.push_str(self);
    }
}

impl selo::Selado for Fixo {}
impl Parte for Fixo {
    fn escrever(&self, destino: &mut String) {
        destino.push_str(self);
    }
}

macro_rules! numeros {
    ($($tipo:ty),*) => {$(
        impl selo::Selado for $tipo {}
        impl Parte for $tipo {
            fn escrever(&self, destino: &mut String) {
                destino.push_str(&self.to_string());
            }
        }
    )*};
}
numeros!(u64, usize, i64);

/// O valor de um dado e se ele nasce liberado para sair do app. Texto do programa, datas,
/// números e tamanhos nascem liberados; um `String` (o que se leu do arquivo), não.
pub(crate) trait IntoValor {
    fn converter(self) -> (Valor, bool);
}

impl IntoValor for &'static str {
    fn converter(self) -> (Valor, bool) {
        (self.into(), true)
    }
}

impl IntoValor for Fixo {
    fn converter(self) -> (Valor, bool) {
        (Valor::Texto(self.to_string()), true)
    }
}

impl IntoValor for String {
    fn converter(self) -> (Valor, bool) {
        (self.into(), false)
    }
}

impl IntoValor for Data {
    fn converter(self) -> (Valor, bool) {
        (self.into(), true)
    }
}

impl IntoValor for Valor {
    fn converter(self) -> (Valor, bool) {
        let liberado = !matches!(self, Valor::Texto(_));
        (self, liberado)
    }
}
