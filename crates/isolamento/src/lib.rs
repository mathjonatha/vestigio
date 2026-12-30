//! Análise em processo separado: um arquivo malicioso que derrube, trave ou esgote a
//! memória do leitor não leva o programa junto.
//!
//! Quem usa (app e, depois, o servidor MCP) chama [`atender`] no começo do `main` e
//! [`analisar`] para cada arquivo: o filho é o próprio executável.

mod alocador;
mod erro;
mod execucao;
mod filho;
mod job;
mod limites;
mod recursos;

pub use alocador::Alocador;
pub use erro::Erro;
pub use execucao::executar;
pub use exiftool::VERSAO as VERSAO_DO_EXIFTOOL;
pub use filho::{
    analisar, analisar_com, atender, definir_exiftool, extrair_ficha, extrair_ficha_com, figura, figuras, preparar_exiftool,
    procurar_vestigios,
};
pub use limites::{Cancelamento, Limites};
pub use nucleo::Figura;
pub use recursos::{MAXIMO_SIMULTANEAS, simultaneas_agora};
pub use vestigios::{Impressao, Locais, Rastreio};

/// Para os testes, que fazem o papel do filho sem passar por [`atender`].
#[doc(hidden)]
pub fn como_filho() {
    alocador::ligar();
    job::sem_memoria_no_relatorio();
}
