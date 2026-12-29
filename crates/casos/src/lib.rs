//! Casos salvos. O banco guarda o laudo, nunca uma cópia do arquivo analisado.
//!
//! Vale para duas janelas ao mesmo tempo. Um banco corrompido, de outro programa ou de
//! uma versão mais nova é recusado sem que nada seja escrito nele.

mod banco;
mod migracoes;

pub use banco::{ArquivoSalvo, Banco, CasoInfo, NOME_DO_BANCO};

#[derive(Debug, thiserror::Error)]
pub enum Erro {
    #[error("Os casos foram gravados por uma versão mais nova do app; atualize o app para abri-los. Nada foi alterado")]
    VersaoNova,
    #[error("O arquivo de casos está danificado ou não é do app. Nada foi alterado; guarde uma cópia antes de mexer nele")]
    Corrompido,
    #[error("Os casos estão sendo gravados por outra janela; tente de novo")]
    Ocupado,
    #[error("A pasta de dados do app não pode ser gravada: os casos não serão guardados. Confira a permissão da pasta")]
    SemEscrita,
    #[error("Esse caso não existe mais")]
    SemCaso,
    #[error("Não foi possível usar o arquivo de casos: {0}")]
    Outro(String),
}

impl From<rusqlite::Error> for Erro {
    fn from(erro: rusqlite::Error) -> Self {
        use rusqlite::ErrorCode;
        match erro.sqlite_error_code() {
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => Self::Corrompido,
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Self::Ocupado,
            Some(ErrorCode::ReadOnly | ErrorCode::CannotOpen | ErrorCode::PermissionDenied) => Self::SemEscrita,
            _ => Self::Outro(erro.to_string()),
        }
    }
}
