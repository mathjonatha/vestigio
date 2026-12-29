//! Versões anteriores de um PDF. Quem salva por cima costuma só acrescentar ao fim do
//! arquivo: o que estava antes continua lá, até a marca `%%EOF` de cada gravação.
//!
//! O laudo conta o que mudou, na ordem de importância: o texto que saiu, o que entrou, os
//! dados declarados e as páginas. Todo texto recuperado é conteúdo do documento e não sai
//! do app.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use lopdf::{Document, Object, ObjectId};

use super::pdf::texto;
use super::pdf_documento::{Carregado, carregar, do_arquivo};
use super::{Achados, Analisador, pdf_texto};
use crate::amostra::Amostra;
use crate::{Alerta, CampoBruto, Dado, Erro, Fixo, TipoSecao, Valor, datas, prazo};

pub(crate) struct Versoes;

/// Mais que isto, ficam a primeira e as últimas.
const MAX_VERSOES: usize = 16;
/// Soma dos trechos carregados.
const MAX_CARREGADO: usize = 768 * 1024 * 1024;
/// Linhas de texto mostradas de cada lado de uma mudança.
const MAX_LINHAS: usize = 30;
const FONTE: &str = "Comparação das gravações do PDF";
/// Substitui o alerta de "gravado mais de uma vez", que diria o mesmo com menos.
pub(crate) const ALERTA_RETIRADO: &str = "Há texto retirado que continua dentro do PDF";

/// Chave do dicionário Info e como chamá-la.
const CAMPOS: &[(&[u8], &str)] = &[
    (b"Title", "Título"),
    (b"Author", "Autor"),
    (b"Subject", "Assunto"),
    (b"Keywords", "Palavras-chave"),
    (b"Creator", "Programa de origem"),
    (b"Producer", "Produtor"),
    (b"ModDate", "Data de modificação"),
];

impl Analisador for Versoes {
    fn nome(&self) -> &'static str {
        "versões do PDF"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("Versões do PDF")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        // Acima do teto, o analisador de PDF já diz que o documento não foi carregado.
        let Some(carregado) = do_arquivo(amostra) else { return Ok(Achados::nao_se_aplica()) };
        let gravacoes = gravacoes(&carregado.bytes);
        if gravacoes.len() < 2 {
            return Ok(Achados::nao_se_aplica());
        }
        Ok(comparar(carregado, &gravacoes))
    }
}

/// O número de cada gravação e onde ela termina: um `%%EOF` precedido de `startxref`, o que
/// separa uma gravação de um `%%EOF` solto dentro de um anexo. No PDF linearizado a
/// primeira marca é só um índice antecipado.
pub(super) fn gravacoes(bytes: &[u8]) -> Vec<(usize, usize)> {
    let linearizado = bytes[..bytes.len().min(1024)].windows(11).any(|j| j == b"/Linearized");
    let marcas = bytes.windows(5).enumerate().filter(|(_, j)| *j == b"%%EOF").map(|(i, _)| i);
    let de_gravacao = marcas.filter(|&i| bytes[i.saturating_sub(64)..i].windows(9).any(|j| j == b"startxref"));
    let mut fins: Vec<(usize, usize)> = de_gravacao
        .skip(usize::from(linearizado))
        .enumerate()
        .map(|(n, i)| {
            let quebra = bytes[i + 5..].iter().take(2).take_while(|&&b| b == b'\r' || b == b'\n').count();
            (n + 1, i + 5 + quebra)
        })
        .collect();
    if fins.len() > MAX_VERSOES {
        fins.drain(1..fins.len() - (MAX_VERSOES - 1));
    }
    fins
}

/// O que se compara de uma versão.
struct Versao<'a> {
    numero: usize,
    documento: Cow<'a, Document>,
    paginas: usize,
    info: BTreeMap<&'static str, String>,
    linhas: Vec<String>,
    /// O texto foi lido só em parte: comparar faria o corte parecer texto retirado.
    texto_cortado: bool,
}

/// O que mudou de uma gravação para a seguinte.
struct Mudanca {
    de: usize,
    para: usize,
    sairam: Vec<String>,
    entraram: Vec<String>,
    info: Vec<(&'static str, String)>,
    paginas: (usize, usize),
    /// Objetos novos, trocados e removidos.
    objetos: (usize, usize, usize),
}

fn comparar(arquivo: &Carregado, gravacoes: &[(usize, usize)]) -> Achados {
    let bytes = &arquivo.bytes;
    let mut achados = Achados::default();
    let mut carregado = 0;
    let mut anterior: Option<Versao> = None;
    let mut mudancas = Vec::new();
    let mut abertas = 0;
    for &(numero, fim) in gravacoes {
        carregado += fim;
        if carregado > MAX_CARREGADO {
            let motivo = Fixo::compor(&[&"as versões a partir da ", &numero, &" não foram comparadas: passam do limite"]);
            achados.falhas.push(Erro::analise(motivo));
            break;
        }
        if prazo::esgotado() {
            let motivo = Fixo::compor(&[&"o tempo da análise acabou: as versões a partir da ", &numero, &" não foram comparadas"]);
            achados.falhas.push(Erro::analise(motivo));
            break;
        }
        // A última gravação é o arquivo inteiro, que já está aberto.
        let inteiro = arquivo.documento.as_ref().ok().filter(|_| fim == bytes.len());
        let documento = match inteiro {
            Some((documento, _)) => Some(Cow::Borrowed(documento)),
            None => carregar(&bytes[..fim]).ok().map(|(documento, _)| Cow::Owned(documento)),
        };
        let Some(versao) = documento.and_then(|d| ler(numero, d)) else {
            let motivo = Fixo::compor(&[&"a versão ", &numero, &" não pôde ser aberta"]);
            achados.falhas.push(Erro::analise(motivo));
            continue;
        };
        abertas += 1;
        if let Some(antes) = &anterior {
            let mut feita = mudanca(antes, &versao);
            if antes.texto_cortado || versao.texto_cortado {
                feita.sairam.clear();
                feita.entraram.clear();
                let motivo =
                    Fixo::compor(&[&"o texto da versão ", &numero, &" não foi comparado: passa do limite de operações ou de tempo"]);
                achados.falhas.push(Erro::analise(motivo));
            }
            mudancas.push(feita);
        }
        anterior = Some(versao);
    }
    if !mudancas.is_empty() {
        descrever(abertas, &mudancas, &mut achados);
    }
    achados
}

/// `None` quando o trecho não é um PDF completo.
fn ler(numero: usize, documento: Cow<'_, Document>) -> Option<Versao<'_>> {
    // Um índice reconstruído significa que o trecho não era uma gravação inteira.
    if documento.xref_recovery.is_some() || (documento.trailer.has(b"Encrypt") && !documento.was_encrypted()) {
        return None;
    }
    let paginas = documento.page_iter().count();
    if paginas == 0 {
        return None;
    }
    let dicionario = documento.trailer.get(b"Info").ok().and_then(|o| documento.dereference(o).ok()?.1.as_dict().ok());
    let info = dicionario.map_or_else(BTreeMap::new, |d| {
        CAMPOS
            .iter()
            .filter_map(|&(chave, nome)| {
                let mut valor = texto(&documento, d, chave)?;
                if chave.ends_with(b"Date") {
                    valor = datas::ou_texto(&valor, datas::pdf).to_string();
                }
                Some((nome, valor))
            })
            .collect()
    });
    let (linhas, texto_cortado) = pdf_texto::por_pagina(&documento);
    let linhas = linhas.into_iter().flatten().collect();
    Some(Versao { numero, documento, paginas, info, linhas, texto_cortado })
}

fn mudanca(antes: &Versao, depois: &Versao) -> Mudanca {
    let chaves: BTreeSet<&'static str> = antes.info.keys().chain(depois.info.keys()).copied().collect();
    let vazio = "(vazio)".to_owned();
    let info = chaves
        .into_iter()
        .filter_map(|chave| {
            let (a, d) = (antes.info.get(chave), depois.info.get(chave));
            (a != d).then(|| (chave, format!("de \"{}\" para \"{}\"", a.unwrap_or(&vazio), d.unwrap_or(&vazio))))
        })
        .collect();
    Mudanca {
        de: antes.numero,
        para: depois.numero,
        sairam: sumidas(&antes.linhas, &depois.linhas),
        entraram: sumidas(&depois.linhas, &antes.linhas),
        info,
        paginas: (antes.paginas, depois.paginas),
        objetos: objetos(&antes.documento.objects, &depois.documento.objects),
    }
}

/// As linhas de `de` que não estão em `para`, contando repetições.
fn sumidas(de: &[String], para: &[String]) -> Vec<String> {
    let mut sobra: HashMap<&str, usize> = HashMap::new();
    for linha in para {
        *sobra.entry(linha).or_default() += 1;
    }
    de.iter()
        .filter(|linha| match sobra.get_mut(linha.as_str()) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .cloned()
        .collect()
}

fn objetos(antes: &BTreeMap<ObjectId, Object>, depois: &BTreeMap<ObjectId, Object>) -> (usize, usize, usize) {
    let novos = depois.keys().filter(|id| !antes.contains_key(id)).count();
    let trocados = depois.iter().filter(|(id, o)| antes.get(id).is_some_and(|a| a != *o)).count();
    let removidos = antes.keys().filter(|id| !depois.contains_key(id)).count();
    (novos, trocados, removidos)
}

/// Uma linha por linha do documento, até o teto.
fn juntar(linhas: &[String]) -> String {
    let mut texto = linhas.iter().take(MAX_LINHAS).map(String::as_str).collect::<Vec<_>>().join("\n");
    if linhas.len() > MAX_LINHAS {
        texto.push_str(&format!("\n(e mais {} linhas)", linhas.len() - MAX_LINHAS));
    }
    texto
}

/// Do mais ao menos importante; dentro de cada assunto, a mudança mais recente primeiro.
fn descrever(abertas: usize, mudancas: &[Mudanca], achados: &mut Achados) {
    let campo = |m: &Mudanca, o_que: &'static str| Fixo::compor(&[&"Versão ", &m.de, &" → ", &m.para, &": ", &o_que]);
    let recentes = || mudancas.iter().rev();
    let dados = &mut achados.dados;
    dados.push(Dado::fato("Versões recuperadas", Valor::Numero { numero: abertas as i64 }, FONTE));
    for m in recentes() {
        let resumo = Fixo::compor(&[
            &Fixo::contar(m.sairam.len(), "linha saiu", "linhas saíram"),
            &", ",
            &Fixo::contar(m.entraram.len(), "linha entrou", "linhas entraram"),
            &", ",
            &Fixo::contar(m.info.len(), "dado declarado mudou", "dados declarados mudaram"),
            &", páginas: ",
            &m.paginas.0,
            &" → ",
            &m.paginas.1,
        ]);
        dados.push(Dado::fato(campo(m, "Resumo"), resumo, FONTE));
    }
    // Texto do documento: `String`, que não sai do app.
    for m in recentes().filter(|m| !m.sairam.is_empty()) {
        dados.push(Dado::indicio(campo(m, "Texto que saiu"), juntar(&m.sairam), FONTE));
    }
    for m in recentes().filter(|m| !m.entraram.is_empty()) {
        dados.push(Dado::indicio(campo(m, "Texto que entrou"), juntar(&m.entraram), FONTE));
    }
    for m in recentes() {
        for (nome, mudanca) in &m.info {
            dados.push(Dado::indicio(campo(m, nome), mudanca.clone(), FONTE));
        }
    }
    // O detalhe técnico não ocupa a tela.
    for m in mudancas {
        let (novos, trocados, removidos) = m.objetos;
        achados.brutos.push(CampoBruto {
            grupo: "Versões do PDF".into(),
            campo: format!("Versão {} → {}: objetos", m.de, m.para),
            valor: format!("{novos} novos, {trocados} trocados, {removidos} removidos"),
        });
    }

    let retiradas: usize = mudancas.iter().map(|m| m.sairam.len()).sum();
    if retiradas > 0 {
        let descricao = Fixo::compor(&[
            &"O arquivo foi gravado mais de uma vez (",
            &Fixo::contar(abertas, "versão", "versões"),
            &" recuperadas), e ",
            &Fixo::contar(retiradas, "linha retirada continua", "linhas retiradas continuam"),
            &" nele. Editar ou corrigir um documento faz isso; vale conferir o que saiu.",
        ]);
        achados.alertas.push(Alerta::novo(ALERTA_RETIRADO, descricao));
    }
}
