//! Procura, confere e instala a versão nova do app.
//!
//! É o único código do projeto que usa a internet, e só com o GitHub. Roda num processo à
//! parte (`--atualizar`), que nunca abre um arquivo analisado; o processo que lê arquivos
//! nunca abre conexão. Nada é enviado além do pedido da página: nem contagem, nem
//! identificador.
//!
//! O que vem da internet só vale assinado: o manifesto da versão traz a assinatura feita com
//! a chave do dono, e o executável precisa ter o tamanho e o SHA-256 que o manifesto diz.

mod manifesto;
mod processo;
mod rede;
mod troca;

pub use manifesto::{Manifesto, assinar, chave_publica, maior};
pub use processo::{Novidade, atender, procurar};
pub use troca::{limpar, trocar};

/// A versão deste programa.
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
/// Onde o projeto mora.
pub const PAGINA: &str = "https://github.com/mathjonatha/vestigio";
/// Nomes dos arquivos publicados em cada versão.
pub const PROGRAMA: &str = "vestigio.exe";
pub const MANIFESTO: &str = "versao.json";
pub const ASSINATURA: &str = "versao.json.sig";
