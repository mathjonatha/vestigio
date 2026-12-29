use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::{Dado, Erro, TipoSecao};

/// Hashes: a identidade do conteúdo.
pub(crate) struct Integridade;

impl Analisador for Integridade {
    fn nome(&self) -> &'static str {
        "integridade"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Integridade
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        const FONTE: &str = "Calculado sobre todo o conteúdo";
        let hash = |nome: &'static str, valor: &str| Dado::fato(nome, valor.to_owned(), FONTE).liberar();
        let dados = vec![hash("SHA-256", &amostra.sha256), hash("BLAKE3", &amostra.blake3)];
        Ok(Achados { dados, ..Default::default() })
    }
}
