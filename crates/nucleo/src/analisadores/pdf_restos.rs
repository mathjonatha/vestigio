//! O que continua dentro de um PDF sem que página nenhuma use: objetos soltos, imagens e
//! páginas retiradas, miniaturas e dados guardados por programas. Muitos geradores deixam
//! sobras inofensivas; o laudo descreve e só alerta quando há texto ou página retirada.

use std::collections::{BTreeSet, HashSet};

use lopdf::content::Content;
use lopdf::{Dictionary, Document, Object, ObjectId, decode_text_string};

use super::pdf_documento::{Carregado, do_arquivo};
use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::{Alerta, Dado, Erro, Fixo, Parte, TipoSecao, Valor};

pub(crate) struct Restos;

const FONTE: &str = "Objetos do PDF que nada usa";
const MAX_FLUXO: usize = 4 * 1024 * 1024;
const MAX_LETRAS: usize = 4000;
const MAX_IMAGENS_LISTADAS: usize = 10;

impl Analisador for Restos {
    fn nome(&self) -> &'static str {
        "restos no PDF"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("Restos no PDF")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        // A estrutura ilegível, a senha e o teto já são ditos pelo analisador de PDF.
        let documento = do_arquivo(amostra).and_then(Carregado::legivel);
        Ok(documento.map_or_else(Achados::nao_se_aplica, examinar))
    }
}

/// Tudo o que se alcança a partir do `trailer`, seguindo as referências.
fn alcancaveis(documento: &Document) -> HashSet<ObjectId> {
    let mut visitados = HashSet::new();
    let mut pilha: Vec<&Object> = documento.trailer.iter().map(|(_, o)| o).collect();
    while let Some(objeto) = pilha.pop() {
        match objeto {
            Object::Reference(id) => {
                if visitados.insert(*id)
                    && let Some(alvo) = documento.objects.get(id)
                {
                    pilha.push(alvo);
                }
            }
            Object::Array(itens) => pilha.extend(itens),
            Object::Dictionary(d) => pilha.extend(d.iter().map(|(_, o)| o)),
            Object::Stream(s) => pilha.extend(s.dict.iter().map(|(_, o)| o)),
            _ => {}
        }
    }
    visitados
}

fn dicionario(objeto: &Object) -> Option<&Dictionary> {
    match objeto {
        Object::Dictionary(d) => Some(d),
        Object::Stream(s) => Some(&s.dict),
        _ => None,
    }
}

fn nome<'a>(d: &'a Dictionary, chave: &[u8]) -> Option<&'a [u8]> {
    d.get(chave).and_then(Object::as_name).ok()
}

/// Peças do próprio formato, que ninguém referencia por natureza.
fn estrutural(d: &Dictionary) -> bool {
    matches!(nome(d, b"Type"), Some(b"XRef" | b"ObjStm"))
        || d.has(b"Linearized")
        // A tabela de dicas do PDF linearizado.
        || (d.has(b"S") && !d.has(b"Type") && !d.has(b"Subtype"))
}

#[derive(Default)]
struct Sobras {
    objetos: usize,
    paginas: usize,
    /// Largura e altura.
    imagens: Vec<(i64, i64)>,
    texto: String,
}

fn examinar(documento: &Document) -> Achados {
    let usados = alcancaveis(documento);
    let mut sobras = Sobras::default();
    for (id, objeto) in &documento.objects {
        let Some(d) = dicionario(objeto).filter(|d| !usados.contains(id) && !estrutural(d)) else { continue };
        sobras.objetos += 1;
        if nome(d, b"Type") == Some(b"Page") {
            sobras.paginas += 1;
        } else if nome(d, b"Subtype") == Some(b"Image") {
            let lado = |chave: &[u8]| d.get(chave).and_then(Object::as_i64).unwrap_or(0);
            sobras.imagens.push((lado(b"Width"), lado(b"Height")));
        } else if let Object::Stream(fluxo) = objeto {
            // Só fluxos de desenho: fontes e formulários de dados não têm os operadores.
            if d.has(b"Subtype") && nome(d, b"Subtype") != Some(b"Form") {
                continue;
            }
            if let Ok(bytes) = fluxo.get_plain_content_with_limit(MAX_FLUXO) {
                texto_solto(&bytes, &mut sobras.texto);
            }
        }
    }

    let (mut miniaturas, mut programas) = (0usize, BTreeSet::new());
    for d in documento.objects.values().filter_map(dicionario) {
        miniaturas += usize::from(d.has(b"Thumb"));
        let pecas = d.get(b"PieceInfo").and_then(|o| documento.dereference(o)).ok().and_then(|(_, o)| o.as_dict().ok());
        for (programa, _) in pecas.into_iter().flat_map(Dictionary::iter) {
            programas.insert(String::from_utf8_lossy(programa).into_owned());
        }
    }
    descrever(&sobras, miniaturas, &programas)
}

/// As frases de um fluxo de desenho sem página. Sem a fonte, só o que é texto comum se lê.
fn texto_solto(bytes: &[u8], destino: &mut String) {
    let Ok(conteudo) = Content::decode(bytes) else { return };
    for operacao in conteudo.operations.iter().filter(|o| matches!(o.operator.as_str(), "Tj" | "TJ" | "'" | "\"")) {
        let mut frase = String::new();
        for operando in &operacao.operands {
            let partes = match operando {
                Object::Array(partes) => partes.as_slice(),
                unico => std::slice::from_ref(unico),
            };
            for parte in partes {
                // Bytes zero são códigos de dois bytes de uma fonte embutida: sem a fonte
                // o resultado é lixo com cara de texto.
                if matches!(parte, Object::String(b, _) if !b.contains(&0) || b.starts_with(&[0xFE, 0xFF])) {
                    frase.push_str(&decode_text_string(parte).unwrap_or_default());
                }
            }
        }
        let legiveis = frase.chars().filter(|c| c.is_alphanumeric() || *c == ' ' || c.is_ascii_punctuation()).count();
        // Códigos de fonte embutida viram lixo, que não se mostra.
        if legiveis >= 3 && legiveis * 5 >= frase.chars().count() * 4 && destino.len() < MAX_LETRAS {
            destino.push_str(frase.trim());
            destino.push('\n');
        }
    }
}

fn descrever(sobras: &Sobras, miniaturas: usize, programas: &BTreeSet<String>) -> Achados {
    let mut achados = Achados::default();
    let numero = |n: usize| Valor::Numero { numero: n as i64 };
    let mut contar = |campo: &'static str, n: usize| {
        if n > 0 {
            achados.dados.push(Dado::fato(campo, numero(n), FONTE));
        }
    };
    contar("Objetos que nada usa", sobras.objetos);
    contar("Páginas retiradas que continuam no arquivo", sobras.paginas);
    contar("Miniaturas de página guardadas", miniaturas);
    if !sobras.imagens.is_empty() {
        let mut partes: Vec<&dyn Parte> = Vec::new();
        for (i, (largura, altura)) in sobras.imagens.iter().take(MAX_IMAGENS_LISTADAS).enumerate() {
            if i > 0 {
                partes.push(&", ");
            }
            partes.extend([largura as &dyn Parte, &"×", altura]);
        }
        let total = sobras.imagens.len();
        partes.extend([&" (" as &dyn Parte, &total, &" no total)"]);
        achados.dados.push(Dado::fato("Imagens que nenhuma página usa", Fixo::compor(&partes), FONTE));
    }
    if !sobras.texto.is_empty() {
        achados.dados.push(Dado::indicio("Texto que nenhuma página usa", sobras.texto.trim_end().to_owned(), FONTE));
    }
    if !programas.is_empty() {
        let lista = programas.iter().cloned().collect::<Vec<_>>().join(", ");
        achados.dados.push(Dado::indicio("Programas que guardaram dados próprios", lista, FONTE));
    }
    if sobras.paginas > 0 || !sobras.texto.is_empty() {
        let descricao = "Há texto ou página que não aparece em lugar nenhum e continua no arquivo. Alguns programas \
                         deixam sobras assim ao salvar; vale conferir o que são.";
        achados.alertas.push(Alerta::novo("Há restos com conteúdo dentro do PDF", descricao));
    }
    achados
}
