use std::io;
use std::path::PathBuf;

use crate::Fixo;

#[derive(Debug, thiserror::Error)]
pub enum Erro {
    /// Um analisador não conseguiu ler o arquivo; vai para as falhas do laudo.
    #[error("{motivo}{}", detalhe.as_ref().map(|d| format!(" ({d})")).unwrap_or_default())]
    Analise { motivo: Fixo, detalhe: Option<String> },
    /// O caminho fica fora da frase: quem a mostra já diz de que arquivo fala.
    #[error("{}", motivo_de_leitura(causa))]
    Leitura { caminho: PathBuf, causa: io::Error },
    #[error("{} não é um arquivo", .0.display())]
    NaoEArquivo(PathBuf),
    #[error("o laudo não pôde ser lido: {0}")]
    LaudoInvalido(#[from] serde_json::Error),
}

impl Erro {
    pub(crate) fn analise(motivo: impl Into<Fixo>) -> Self {
        Self::Analise { motivo: motivo.into(), detalhe: None }
    }

    /// Acrescenta o que no arquivo deu o erro.
    pub(crate) fn em(self, onde: impl Into<String>) -> Self {
        match self {
            Self::Analise { motivo, .. } => Self::Analise { motivo, detalhe: Some(onde.into()) },
            outro => outro,
        }
    }
}

/// Por que um arquivo não pôde ser lido, numa frase que se entende sozinha.
pub fn motivo_de_leitura(causa: &io::Error) -> &'static str {
    // Códigos do Windows: 32 e 33, outro programa; os demais, a unidade sumiu.
    match (causa.raw_os_error(), causa.kind()) {
        (Some(32 | 33), _) => "Outro programa está usando o arquivo e não deixa lê-lo: feche-o e tente de novo",
        (Some(15 | 21 | 55 | 433 | 483 | 1006 | 1117 | 1167), _) => {
            "A unidade do arquivo foi retirada ou parou de responder: reconecte-a e tente de novo"
        }
        (_, io::ErrorKind::NotFound) => "O arquivo não está mais nesse lugar: foi apagado, movido ou a unidade foi retirada",
        (_, io::ErrorKind::PermissionDenied) => "O Windows não deixou ler o arquivo: este usuário não tem permissão",
        _ => "O arquivo não pôde ser lido",
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cada_causa_tem_a_sua_frase() {
        let frase = |codigo| motivo_de_leitura(&io::Error::from_raw_os_error(codigo));
        assert!(frase(2).contains("não está mais") && frase(32).contains("Outro programa"));
        assert!(frase(1006).contains("unidade") && frase(5).contains("permissão"));
        assert_eq!(frase(87), "O arquivo não pôde ser lido");
    }
}
