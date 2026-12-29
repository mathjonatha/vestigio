//! Os sinais que um programa deixa no PDF e que permitem dizer se dois arquivos saíram da
//! mesma geração: fontes embutidas (com o prefixo de subconjunto e o resumo do programa da
//! fonte), o `/ID` do documento e o histórico de edição do XMP. Coincidir é indício: o
//! mesmo programa gera sinais iguais em máquinas diferentes.

use std::collections::BTreeSet;

use lopdf::{Dictionary, Document, Object};
use sha2::{Digest, Sha256};

use super::pdf_documento::{Carregado, do_arquivo};
use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::{Dado, Erro, Fixo, TipoSecao, Valor, xml};

pub(crate) struct Identidade;

const FONTE: &str = "Fontes, /ID e XMP do PDF";
const MAX_FONTES: usize = 200;
const MAX_LISTADAS: usize = 40;
const MAX_PROGRAMA: usize = 8 * 1024 * 1024;
/// Somando os programas de fonte resumidos.
const MAX_PROGRAMAS: usize = 64 * 1024 * 1024;
const MAX_EVENTOS: usize = 30;

impl Analisador for Identidade {
    fn nome(&self) -> &'static str {
        "identidade do gerador"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("Identidade do gerador")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        let documento = do_arquivo(amostra).and_then(Carregado::legivel);
        Ok(documento.map_or_else(Achados::nao_se_aplica, examinar))
    }
}

struct FontePdf {
    nome: String,
    subconjunto: Option<String>,
    /// SHA-256 do programa embutido.
    programa: Option<String>,
}

fn examinar(documento: &Document) -> Achados {
    let mut achados = Achados::default();
    fontes(documento, &mut achados);
    identificador(documento, &mut achados);
    historico(documento, &mut achados);
    achados
}

fn dicionario<'a>(documento: &'a Document, dono: &'a Dictionary, chave: &[u8]) -> Option<&'a Dictionary> {
    dono.get_deref(chave, documento).ok()?.as_dict().ok()
}

fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// O descritor fica na fonte ou, nas compostas, na fonte descendente.
fn descritor<'a>(documento: &'a Document, fonte: &'a Dictionary) -> Option<&'a Dictionary> {
    dicionario(documento, fonte, b"FontDescriptor").or_else(|| {
        let filhas = fonte.get_deref(b"DescendantFonts", documento).ok()?.as_array().ok()?;
        let filha = documento.dereference(filhas.first()?).ok()?.1.as_dict().ok()?;
        dicionario(documento, filha, b"FontDescriptor")
    })
}

fn listar(documento: &Document) -> Vec<FontePdf> {
    let mut sobra = MAX_PROGRAMAS;
    documento
        .objects
        .values()
        .filter_map(|o| o.as_dict().ok())
        .filter(|d| d.has_type(b"Font"))
        // As descendentes são parte da fonte composta, que já está na lista.
        .filter(|d| !d.get(b"Subtype").and_then(Object::as_name).is_ok_and(|s| s.starts_with(b"CIDFontType")))
        .take(MAX_FONTES)
        .map(|fonte| {
            let completo = fonte.get(b"BaseFont").and_then(Object::as_name).unwrap_or(b"(sem nome)");
            let completo = String::from_utf8_lossy(completo).into_owned();
            let (subconjunto, nome) = match completo.split_once('+') {
                Some((p, n)) if p.len() == 6 && p.bytes().all(|b| b.is_ascii_uppercase()) => (Some(p.to_owned()), n.to_owned()),
                _ => (None, completo),
            };
            let programa = descritor(documento, fonte).and_then(|d| {
                let fluxo = [&b"FontFile"[..], b"FontFile2", b"FontFile3"]
                    .iter()
                    .find_map(|chave| d.get_deref(chave, documento).ok()?.as_stream().ok())?;
                let bytes = fluxo.get_plain_content_with_limit(sobra.min(MAX_PROGRAMA)).ok()?;
                sobra = sobra.saturating_sub(bytes.len());
                Some(hexadecimal(&Sha256::digest(&bytes)))
            });
            FontePdf { nome, subconjunto, programa }
        })
        .collect()
}

fn fontes(documento: &Document, achados: &mut Achados) {
    let fontes = listar(documento);
    if fontes.is_empty() {
        return;
    }
    let numero = |n: usize| Valor::Numero { numero: n as i64 };
    let embutidas = fontes.iter().filter(|f| f.programa.is_some()).count();
    achados.dados.push(Dado::fato("Fontes usadas", numero(fontes.len()), FONTE));
    achados.dados.push(Dado::fato("Fontes embutidas", numero(embutidas), FONTE));
    // Um resumo só, para comparar dois documentos de relance. Não depende do prefixo, que
    // muitos programas sorteiam a cada gravação.
    let conjunto: BTreeSet<String> = fontes.iter().map(|f| format!("{}:{}", f.nome, f.programa.as_deref().unwrap_or("-"))).collect();
    let resumo = hexadecimal(&Sha256::digest(conjunto.into_iter().collect::<Vec<_>>().join("\n")));
    achados.dados.push(Dado::fato("Resumo do conjunto de fontes", resumo, FONTE).liberar());
    let lista: Vec<String> = fontes
        .iter()
        .take(MAX_LISTADAS)
        .map(|f| {
            let subconjunto = f.subconjunto.as_ref().map_or_else(String::new, |p| format!(", subconjunto {p}"));
            let programa = f.programa.as_ref().map_or_else(|| ", não embutida".to_owned(), |h| format!(", programa {}", &h[..16]));
            format!("{}{subconjunto}{programa}", f.nome)
        })
        .collect();
    achados.dados.push(Dado::fato("Lista das fontes", lista.join("\n"), FONTE));
}

/// O `/ID` tem duas partes: a primeira nasce com o documento, a segunda muda a cada
/// gravação.
fn identificador(documento: &Document, achados: &mut Achados) {
    let partes = documento.trailer.get(b"ID").and_then(Object::as_array).ok();
    let partes: Vec<String> =
        partes.into_iter().flatten().filter_map(|o| o.as_str().ok()).map(|b| hexadecimal(&b[..b.len().min(64)])).collect();
    let [primeira, segunda] = partes.as_slice() else { return };
    achados.dados.push(Dado::fato("Identificador do documento (/ID)", primeira.clone(), FONTE));
    achados.dados.push(Dado::fato("Identificador desta gravação (/ID)", segunda.clone(), FONTE));
    if primeira != segunda {
        let aviso = "Os dois identificadores diferem: o arquivo foi gravado de novo depois de criado";
        achados.dados.push(Dado::indicio("Sobre o /ID", aviso, FONTE));
    }
}

/// `xmpMM:History`: o que cada programa diz ter feito, e quando.
fn historico(documento: &Document, achados: &mut Achados) {
    let fluxo = documento.catalog().ok().and_then(|c| c.get_deref(b"Metadata", documento).ok()?.as_stream().ok());
    let Some(bytes) = fluxo.and_then(|f| f.get_plain_content_with_limit(4 * 1024 * 1024).ok()) else { return };
    let Ok(elementos) = xml::ler(&bytes) else { return };
    let no_historico = |e: &&xml::Elemento| e.caminho.iter().any(|p| p == "History") && e.caminho.last().is_some_and(|p| p == "li");
    let eventos: Vec<String> = elementos
        .iter()
        .enumerate()
        .filter(|(_, e)| no_historico(e))
        .map(|(i, item)| {
            // Cada campo vem como atributo do item ou como elemento dentro dele.
            let campo = |nome: &str| {
                item.atributo(nome).map(str::to_owned).or_else(|| {
                    let dentro = elementos[i + 1..].iter().take_while(|f| f.caminho.len() > item.caminho.len());
                    dentro.into_iter().find(|f| f.caminho.last().is_some_and(|p| p == nome)).map(|f| f.texto.clone())
                })
            };
            [campo("when"), campo("action"), campo("softwareAgent")].into_iter().flatten().collect::<Vec<_>>().join(" · ")
        })
        .filter(|linha| !linha.is_empty())
        .collect();
    if eventos.is_empty() {
        return;
    }
    let total = Fixo::contar(eventos.len(), "evento", "eventos");
    achados.dados.push(Dado::indicio("Histórico de edição declarado", total, "PDF, histórico do XMP"));
    let linhas = eventos.iter().take(MAX_EVENTOS).cloned().collect::<Vec<_>>().join("\n");
    achados.dados.push(Dado::indicio("O que o histórico diz", linhas, "PDF, histórico do XMP"));
}
