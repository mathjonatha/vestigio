//! O PDF carregado uma vez só e partilhado pelos analisadores, com os tetos de memória.

use std::cell::Cell;
use std::io::Read;

use lopdf::{DecompressError, Document, LoadOptions, Object};

use crate::amostra::Amostra;
use crate::formatos;

/// Acima disto o documento não é carregado: o processo de análise tem 1 GB.
pub(super) const MAX_ARQUIVO: u64 = 256 * 1024 * 1024;
/// Por fluxo descompactado durante a carga, e a soma dos fluxos de objetos.
const MAX_FLUXO: usize = 16 * 1024 * 1024;
const MAX_FLUXOS: usize = 128 * 1024 * 1024;

pub(crate) struct Carregado {
    pub bytes: Vec<u8>,
    /// O documento, e se algum fluxo ficou de fora pelo teto.
    pub documento: Result<(Document, bool), lopdf::Error>,
}

impl Carregado {
    /// O documento, quando abre e não exige senha.
    pub fn legivel(&self) -> Option<&Document> {
        let (documento, _) = self.documento.as_ref().ok()?;
        let cifrado = documento.trailer.has(b"Encrypt") && !documento.was_encrypted();
        (!cifrado).then_some(documento)
    }
}

/// A versão escrita no cabeçalho, se o conteúdo for um PDF.
pub(super) fn cabecalho(inicio: &[u8]) -> Option<String> {
    // Outro formato que cite "%PDF-" no começo não é um PDF.
    if infer::get(inicio).is_some_and(|t| t.extension() != "pdf") {
        return None;
    }
    let posicao = formatos::posicao_do_pdf(inicio)?;
    let versao = inicio[posicao + 5..].iter().take(8).take_while(|b| b.is_ascii_digit() || **b == b'.');
    Some(versao.map(|&b| char::from(b)).collect())
}

/// `None` quando o arquivo não é um PDF, passa do teto ou não pôde ser lido.
pub(super) fn do_arquivo(amostra: &Amostra) -> Option<&Carregado> {
    amostra
        .pdf
        .get_or_init(|| {
            cabecalho(&amostra.inicio)?;
            if amostra.tamanho > MAX_ARQUIVO {
                return None;
            }
            let mut bytes = Vec::new();
            amostra.abrir_leitura().and_then(|f| f.take(MAX_ARQUIVO).read_to_end(&mut bytes)).ok()?;
            let documento = carregar(&bytes);
            Some(Carregado { bytes, documento })
        })
        .as_ref()
}

thread_local! {
    /// Quanto os fluxos de objetos ainda podem descompactar, e se algum ficou de fora.
    static RESTANTE: Cell<usize> = const { Cell::new(0) };
    static CORTADO: Cell<bool> = const { Cell::new(false) };
}

/// O `lopdf` limita cada fluxo, não a soma; este filtro, chamado antes de cada fluxo de
/// objetos ser aberto, limita a soma.
fn orcamento(id: (u32, u16), objeto: &mut Object) -> Option<((u32, u16), Object)> {
    let Object::Stream(fluxo) = objeto else { return Some((id, objeto.clone())) };
    if fluxo.dict.has_type(b"ObjStm") {
        let restante = RESTANTE.get();
        match fluxo.get_plain_content_with_limit(restante.min(MAX_FLUXO)) {
            Ok(conteudo) => RESTANTE.set(restante.saturating_sub(conteudo.len())),
            Err(lopdf::Error::Decompress(DecompressError::MemoryLimitExceeded { .. })) => {
                CORTADO.set(true);
                return None;
            }
            // Os outros erros o carregamento trata por conta própria.
            Err(_) => {}
        }
    }
    // Para fluxos o retorno só indica que ficam; um clone seria gasto à toa.
    Some((id, Object::Null))
}

pub(super) fn carregar(bytes: &[u8]) -> Result<(Document, bool), lopdf::Error> {
    RESTANTE.set(MAX_FLUXOS);
    CORTADO.set(false);
    let opcoes = LoadOptions { filter: Some(orcamento), max_decompressed_size: Some(MAX_FLUXO), ..Default::default() };
    let documento = Document::load_mem_with_options(bytes, opcoes)?;
    Ok((documento, CORTADO.get()))
}

/// Listas e dicionários um dentro do outro além disto não são de um documento de verdade.
const MAX_ANINHAMENTO: usize = 200;

/// Olha só a sintaxe, pulando textos, comentários e fluxos: um arquivo montado para isso
/// faz um leitor gastar minutos, e há leitor que não se interrompe por dentro.
pub(super) fn aninhado_demais(bytes: &[u8]) -> bool {
    let achar = |de: usize, marca: &[u8]| bytes.get(de..)?.windows(marca.len()).position(|j| j == marca).map(|p| de + p + marca.len());
    let (mut i, mut nivel) = (0, 0usize);
    while let Some(&b) = bytes.get(i) {
        let seguinte = bytes.get(i + 1).copied();
        i += 1;
        match b {
            b'%' => i += bytes[i..].iter().position(|&c| c == b'\r' || c == b'\n').unwrap_or(bytes.len() - i),
            b'(' => {
                let mut abertos = 1;
                while abertos > 0 && i < bytes.len() {
                    match bytes[i] {
                        b'\\' => i += 1,
                        b'(' => abertos += 1,
                        b')' => abertos -= 1,
                        _ => {}
                    }
                    i += 1;
                }
            }
            b'<' if seguinte == Some(b'<') => (i, nivel) = (i + 1, nivel + 1),
            b'>' if seguinte == Some(b'>') => (i, nivel) = (i + 1, nivel.saturating_sub(1)),
            b'[' => nivel += 1,
            b']' => nivel = nivel.saturating_sub(1),
            b's' if bytes[i..].starts_with(b"tream\r") || bytes[i..].starts_with(b"tream\n") => {
                i = achar(i, b"endstream").unwrap_or(bytes.len());
            }
            b'e' if bytes[i..].starts_with(b"ndobj") => nivel = 0,
            _ => {}
        }
        if nivel > MAX_ANINHAMENTO {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod testes {
    use super::aninhado_demais;

    #[test]
    fn so_o_aninhamento_de_verdade_conta() {
        let fundo = |n: usize| format!("1 0 obj {}{} endobj", "[".repeat(n), "]".repeat(n));
        assert!(!aninhado_demais(fundo(200).as_bytes()));
        assert!(aninhado_demais(fundo(201).as_bytes()));
        let muitos = "[".repeat(5000);
        for inocente in [format!("({muitos})"), format!("% {muitos}\n"), format!("stream\n{muitos}\nendstream")] {
            assert!(!aninhado_demais(inocente.as_bytes()));
        }
        assert!(!aninhado_demais("1 0 obj << /A [1 (\\) [)] >> endobj ".repeat(1000).as_bytes()));
    }
}
