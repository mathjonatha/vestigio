//! Laudos entram, bytes saem. Sem disco e sem interface: quem grava é o app, a CLI ou o MCP.
//! O padrão visual e o conteúdo estão em `docs/design-system/laudo.md`.

#[cfg(test)]
mod amostras;
mod comparacao;
mod conteudo;
mod exportar;
mod manifesto;
pub mod paleta;
mod pdf;
mod texto;
mod xlsx;

use jiff::Zoned;
use nucleo::Laudo;

pub mod leitura;
pub use comparacao::{CAMADAS, DocumentoDeComparacao, Lado, RELACOES, comparacao_pdf, frase, ressalva, separar_partes};
pub use exportar::{Documento, Formato, exportar, gravar_novo};
pub use manifesto::{Arquivo, Manifesto, Situacao, sha256, sha256_de};
pub use pdf::pdf;
pub use xlsx::xlsx;

/// Nome do app no documento.
pub(crate) const APP: &str = "Vestígio";

/// O que vai num laudo exportado.
pub struct Relatorio<'a> {
    pub laudos: &'a [Laudo],
    /// Momento da geração, com o fuso.
    pub quando: Zoned,
    pub versao_app: &'a str,
    pub responsavel: Option<&'a str>,
    pub caso: Option<&'a str>,
    /// Pedido por uma IA: o documento sai só com o que pode sair do app, e diz isso.
    pub pedido_por_ia: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum Erro {
    #[error("não há laudo para exportar")]
    Vazio,
    #[error("o PDF não pôde ser gerado: {0}")]
    Pdf(String),
    #[error("{0} não pôde ser gravado: {1}")]
    Gravacao(String, std::io::Error),
    #[error("a planilha não pôde ser gerada: {0}")]
    Planilha(#[from] rust_xlsxwriter::XlsxError),
}

impl Relatorio<'_> {
    /// Os laudos como vão para o documento.
    pub(crate) fn laudos_do_documento(&self) -> std::borrow::Cow<'_, [Laudo]> {
        if self.pedido_por_ia { self.laudos.iter().map(Laudo::para_fora).collect() } else { self.laudos.into() }
    }

    /// `laudo-<caso ou nome>-AAAA-MM-DD`, sem extensão e válido como nome de arquivo.
    pub fn nome_base(&self) -> String {
        let assunto = match (self.caso, self.laudos) {
            (Some(caso), _) => caso.to_owned(),
            (None, [unico]) => unico.nome.rsplit_once('.').map_or(unico.nome.as_str(), |(base, _)| base).to_owned(),
            (None, varios) => format!("{}-arquivos", varios.len()),
        };
        format!("laudo-{}-{}", texto::para_nome(&assunto), self.quando.strftime("%Y-%m-%d"))
    }
}
