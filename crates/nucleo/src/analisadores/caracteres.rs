//! Caracteres que se escondem no texto: os de largura zero, usados para marcar cópias, e
//! letras de outro alfabeto iguais às latinas. Vale para o texto de PDF e do Office.

use std::collections::{BTreeMap, BTreeSet};

use super::pdf_documento::do_arquivo;
use super::{Achados, Analisador, pdf_texto};
use crate::amostra::Amostra;
use crate::pacote::{Pacote, parece_zip, tipo_de_office};
use crate::{Alerta, Dado, Erro, Fixo, Parte, TipoSecao, Valor, xml};

pub(crate) struct Caracteres;

const FONTE: &str = "Texto do documento, caractere a caractere";
const MAX_LETRAS: usize = 200_000;
/// Um ou dois podem ser sobra de copiar e colar.
const MINIMO_INVISIVEIS: usize = 3;
const MAX_EXEMPLOS: usize = 10;
const MAX_PAGINAS_LISTADAS: usize = 20;

/// Invisíveis que não têm uso comum em texto latino.
const INVISIVEIS: &[(char, char, &str)] = &[
    ('\u{200B}', '\u{200B}', "espaço de largura zero"),
    ('\u{200C}', '\u{200D}', "junção de largura zero"),
    ('\u{202A}', '\u{202E}', "controle de direção"),
    ('\u{2060}', '\u{2064}', "separador invisível"),
    ('\u{2066}', '\u{2069}', "isolamento de direção"),
    ('\u{FEFF}', '\u{FEFF}', "marca de ordem no meio do texto"),
    ('\u{E0000}', '\u{E007F}', "etiqueta invisível"),
];

/// Cirílicas e gregas que se confundem com letras latinas.
const SOSIAS: &str = "аеорсухіјѕАВЕЅІЈКМНОРСТУХοανρικΑΒΕΖΗΙΚΜΝΟΡΤΥΧ";

impl Analisador for Caracteres {
    fn nome(&self) -> &'static str {
        "caracteres ocultos"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("Texto escondido")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        if let Some(carregado) = do_arquivo(amostra) {
            let Some(documento) = carregado.legivel() else { return Ok(Achados::nao_se_aplica()) };
            let (paginas, cortado) = pdf_texto::por_pagina(documento);
            let mut achados = procurar(&paginas, true);
            if cortado {
                let motivo = "o conteúdo das páginas passa do limite de operações ou de tempo: só parte do texto foi procurada";
                achados.falhas.push(Erro::analise(motivo));
            }
            return Ok(achados);
        }
        if parece_zip(&amostra.inicio) {
            return Ok(do_office(amostra).map_or_else(Achados::nao_se_aplica, |texto| procurar(&[texto], false)));
        }
        Ok(Achados::nao_se_aplica())
    }
}

/// Os parágrafos do corpo do documento, das células ou dos slides.
fn do_office(amostra: &Amostra) -> Option<Vec<String>> {
    let mut pacote = Pacote::abrir(amostra).ok()?;
    let nomes: Vec<String> = pacote.nomes().map(|n| n.to_ascii_lowercase()).collect();
    tipo_de_office(&nomes)?;
    let com_texto = |n: &&String| {
        ["word/document", "word/header", "word/footer", "xl/sharedstrings", "ppt/slides/slide"].iter().any(|inicio| n.starts_with(inicio))
            && n.ends_with(".xml")
    };
    let mut paragrafos = Vec::new();
    for nome in nomes.iter().filter(com_texto) {
        // Uma parte ilegível ou acima do teto já é dita pelo analisador do Office.
        let Ok(Some(bytes)) = pacote.ler(nome) else { continue };
        paragrafos.extend(xml::paragrafos(&bytes, MAX_LETRAS).unwrap_or_default());
    }
    Some(paragrafos)
}

fn nome_do_invisivel(c: char) -> Option<&'static str> {
    INVISIVEIS.iter().find(|(de, ate, _)| (*de..=*ate).contains(&c)).map(|i| i.2)
}

/// Ao lado de texto latino. Entre emojis e em escritas que usam a junção, é legítimo.
fn em_texto_latino(vizinho: Option<char>) -> bool {
    vizinho.is_some_and(|c| c < '\u{250}' || ('\u{2010}'..='\u{2027}').contains(&c))
}

#[derive(Default)]
struct Escondidos {
    invisiveis: Vec<char>,
    paginas: BTreeSet<usize>,
    palavras: Vec<String>,
}

fn examinar_linha(linha: &str, pagina: usize, achados: &mut Escondidos) {
    let letras: Vec<char> = linha.chars().collect();
    let mut i = 0;
    while i < letras.len() {
        if nome_do_invisivel(letras[i]).is_none() {
            i += 1;
            continue;
        }
        let fim = i + letras[i..].iter().take_while(|c| nome_do_invisivel(**c).is_some()).count();
        let antes = i.checked_sub(1).map(|j| letras[j]);
        let depois = letras.get(fim).copied();
        let depois_de_emoji = antes.is_some_and(|c| c >= '\u{1F000}');
        if !depois_de_emoji && (em_texto_latino(antes) || em_texto_latino(depois)) {
            achados.invisiveis.extend(&letras[i..fim]);
            achados.paginas.insert(pagina);
        }
        i = fim;
    }
    for palavra in linha.split(|c: char| !c.is_alphabetic()) {
        let latinas = palavra.chars().filter(|&c| c < '\u{250}').count();
        let estranhas: Vec<char> = palavra.chars().filter(|&c| c >= '\u{250}').collect();
        // Uma palavra grega ou russa de verdade tem letras que não têm sósia latina.
        if latinas >= 2 && !estranhas.is_empty() && estranhas.iter().all(|&c| SOSIAS.contains(c)) {
            achados.palavras.push(palavra.to_owned());
        }
    }
}

/// A mensagem que os invisíveis formam: etiquetas viram letras; dois símbolos viram bits.
fn sequencia(invisiveis: &[char]) -> Option<String> {
    let etiquetas: String = invisiveis
        .iter()
        .filter(|&&c| ('\u{E0020}'..='\u{E007E}').contains(&c))
        .filter_map(|&c| char::from_u32(u32::from(c) - 0xE0000))
        .collect();
    if !etiquetas.is_empty() {
        return Some(etiquetas);
    }
    let distintos: Vec<char> = invisiveis.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
    let [zero, _] = distintos.as_slice() else { return None };
    Some(invisiveis.iter().take(512).map(|c| if c == zero { '0' } else { '1' }).collect())
}

fn procurar(paginas: &[Vec<String>], numeradas: bool) -> Achados {
    let mut escondidos = Escondidos::default();
    for (i, linhas) in paginas.iter().enumerate() {
        for linha in linhas {
            examinar_linha(linha, i + 1, &mut escondidos);
        }
    }
    descrever(&escondidos, numeradas)
}

fn descrever(escondidos: &Escondidos, numeradas: bool) -> Achados {
    let mut achados = Achados::default();
    let numero = |n: usize| Valor::Numero { numero: n as i64 };
    let Escondidos { invisiveis, paginas, palavras } = escondidos;
    if !invisiveis.is_empty() {
        achados.dados.push(Dado::fato("Caracteres invisíveis", numero(invisiveis.len()), FONTE));
        let mut quais: BTreeMap<&'static str, usize> = BTreeMap::new();
        for nome in invisiveis.iter().filter_map(|&c| nome_do_invisivel(c)) {
            *quais.entry(nome).or_default() += 1;
        }
        let mut partes: Vec<&dyn Parte> = Vec::new();
        for (i, (nome, quantos)) in quais.iter().enumerate() {
            if i > 0 {
                partes.push(&", ");
            }
            partes.extend([quantos as &dyn Parte, &" × ", nome]);
        }
        achados.dados.push(Dado::fato("Quais são", Fixo::compor(&partes), FONTE));
        if numeradas {
            let lista: Vec<&usize> = paginas.iter().take(MAX_PAGINAS_LISTADAS).collect();
            let mut partes: Vec<&dyn Parte> = Vec::new();
            for (i, pagina) in lista.iter().enumerate() {
                if i > 0 {
                    partes.push(&", ");
                }
                partes.push(*pagina);
            }
            achados.dados.push(Dado::fato("Páginas com caracteres invisíveis", Fixo::compor(&partes), FONTE));
        }
        // O que a marca diz é conteúdo do arquivo.
        if let Some(mensagem) = sequencia(invisiveis) {
            achados.dados.push(Dado::indicio("Sequência que eles formam", mensagem, FONTE));
        }
    }
    if !palavras.is_empty() {
        achados.dados.push(Dado::fato("Palavras com letras de outro alfabeto", numero(palavras.len()), FONTE));
        let exemplos = palavras.iter().take(MAX_EXEMPLOS).cloned().collect::<Vec<_>>().join(", ");
        achados.dados.push(Dado::indicio("Exemplos dessas palavras", exemplos, FONTE));
    }
    if invisiveis.len() >= MINIMO_INVISIVEIS || !palavras.is_empty() {
        let descricao = "Há caracteres invisíveis ou letras trocadas por outras iguais. É um jeito conhecido de marcar \
                         cada cópia de um documento; copiar e colar de páginas da internet também pode deixá-los.";
        achados.alertas.push(Alerta::novo("Há caracteres escondidos no texto", descricao));
    }
    achados
}

#[cfg(test)]
mod testes {
    use super::*;

    fn examinar(linha: &str) -> Escondidos {
        let mut achados = Escondidos::default();
        examinar_linha(linha, 1, &mut achados);
        achados
    }

    #[test]
    fn texto_comum_nao_acusa() {
        for linha in [
            "Variação ΔS em µm, com λ e π; calcule α2.",
            "Família 👨\u{200D}👩\u{200D}👧 e bandeira 🏴\u{E0067}\u{E0062}\u{E007F}",
            "Привет мир, Αθήνα",
            "não-separável\u{00A0}e\u{00AD}hifenizado",
        ] {
            let e = examinar(linha);
            assert!(e.invisiveis.is_empty() && e.palavras.is_empty(), "{linha}: {:?} {:?}", e.invisiveis, e.palavras);
        }
    }

    #[test]
    fn marcas_e_sosias() {
        let marca = examinar("Ga\u{200B}ba\u{200C}ri\u{200B}to");
        assert_eq!(marca.invisiveis.len(), 3);
        assert_eq!(sequencia(&marca.invisiveis).as_deref(), Some("010"));
        let etiqueta = examinar("Prova\u{E0041}\u{E0037} final");
        assert_eq!(sequencia(&etiqueta.invisiveis).as_deref(), Some("A7"));
        // "a" e "o" cirílicos no meio de palavras latinas.
        assert_eq!(examinar("gab\u{0430}rito c\u{043E}rreto").palavras, ["gab\u{0430}rito", "c\u{043E}rreto"]);
    }
}
