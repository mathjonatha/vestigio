//! O que está no PDF e não aparece na página: texto em modo invisível, transparente, fora
//! da página, minúsculo, em camada desligada, coberto por uma forma ou da cor do fundo, e
//! anotações escondidas. A conferência é geométrica, sem desenhar a página: é indício.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use lopdf::{Dictionary, Document, Object, ObjectId, decode_text_string};

use super::pdf_conteudo::{Caixa, Chave, Cor, Forma, Leitor, Pagina, Tipo, Trecho};
use super::pdf_documento::{Carregado, do_arquivo};
use super::pdf_texto::juntar;
use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::{Alerta, Dado, Erro, Fixo, Parte, TipoSecao, prazo};

pub(crate) struct Oculto;

const FONTE: &str = "Desenho das páginas do PDF";
const MAX_PAGINAS: usize = 100;
const MAX_A_VISTA: usize = 400_000;
const MAX_LINHAS: usize = 30;
const MAX_PAGINAS_LISTADAS: usize = 15;
/// Uma imagem que ocupa isto da página é a página digitalizada.
const IMAGEM_DE_PAGINA: f32 = 0.5;
/// Letras à vista a partir das quais a página tem texto comum, e não só um número.
const TEXTO_DE_PAGINA: usize = 20;
/// Para texto coberto, a imagem precisa ser a página, e não uma foto grande sobre ele.
const IMAGEM_QUE_COBRE_A_PAGINA: f32 = 0.8;

/// Os jeitos de esconder, na ordem de importância.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Jeito {
    Coberto,
    CorDoFundo,
    Invisivel,
    CamadaDesligada,
    ForaDaPagina,
    Minusculo,
    Anotacao,
    /// Texto invisível sobre a imagem de um documento digitalizado: esperado.
    Reconhecimento,
    /// Texto coberto só pela imagem da página. Vira [`Jeito::Reconhecimento`] ou
    /// [`Jeito::Coberto`] depois de se ver o documento todo.
    SobAPagina,
}

impl Jeito {
    fn nome(self) -> &'static str {
        match self {
            Self::Coberto => "Texto coberto por uma forma ou imagem",
            Self::CorDoFundo => "Texto da mesma cor do fundo",
            Self::Invisivel => "Texto invisível",
            Self::CamadaDesligada => "Texto em camada desligada",
            Self::ForaDaPagina => "Texto fora da página",
            Self::Minusculo => "Texto pequeno demais para ler",
            Self::Anotacao => "Anotação escondida",
            Self::Reconhecimento => "Texto de reconhecimento (OCR)",
            Self::SobAPagina => "Texto coberto por uma forma ou imagem",
        }
    }
}

impl Analisador for Oculto {
    fn nome(&self) -> &'static str {
        "conteúdo escondido"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("Conteúdo escondido")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        let documento = do_arquivo(amostra).and_then(Carregado::legivel);
        Ok(documento.map_or_else(Achados::nao_se_aplica, examinar))
    }
}

/// Por que uma linha escondida não é de estranhar. Sem isto, um documento de gráfica
/// alertava em quase toda página, e o alerta deixava de dizer algo.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Desculpa {
    MarcaDeImpressao,
    Soltos,
    VisivelNaPagina,
    VisivelNoDocumento,
    UmaPalavra,
    SobAArte,
    Ilegivel,
    MarcaDeComposicao,
}

impl Desculpa {
    fn explicacao(self) -> &'static str {
        match self {
            Self::MarcaDeImpressao => "marcas que o programa de diagramação imprime fora da área final",
            Self::VisivelNoDocumento => "o mesmo trecho aparece visível em outra parte do documento",
            Self::Soltos => "letras ou números soltos, que não formam texto",
            Self::VisivelNaPagina => "o mesmo trecho aparece visível na página",
            Self::UmaPalavra => "rótulo de uma palavra só, comum sob enfeites e capas",
            Self::MarcaDeComposicao => "o mesmo texto, mudando só os números, está fora da área final em quase todas as páginas",
            Self::Ilegivel => "a fonte não diz que letras são, e o que se extrai não se lê",
            Self::SobAArte => "título curto sob uma imagem que toma a maior parte da página, como numa capa",
        }
    }
}

/// Uma linha escondida e, havendo, o motivo de não alertar.
type Linha = (String, Option<Desculpa>);

/// Por jeito, as páginas e as linhas escondidas.
#[derive(Default)]
struct Escondido {
    paginas: Vec<usize>,
    linhas: Vec<String>,
    /// Alguma linha não tem desculpa.
    estranhavel: bool,
    desculpas: BTreeSet<Desculpa>,
    /// Por arquivo de origem (ou pelo texto sem os números): como mostrar e em que páginas.
    marcas: BTreeMap<String, (String, BTreeSet<usize>)>,
    trechos: usize,
}

type Registro = BTreeMap<Jeito, Escondido>;

fn anotar(registro: &mut Registro, jeito: Jeito, pagina: usize, linhas: Vec<Linha>, trechos: usize) {
    let item = registro.entry(jeito).or_default();
    item.trechos += trechos;
    if item.paginas.last() != Some(&pagina) {
        item.paginas.push(pagina);
    }
    for (linha, desculpa) in linhas {
        match desculpa {
            // As marcas vão à parte: o nome do arquivo de origem e a data servem à investigação.
            Some(d @ (Desculpa::MarcaDeImpressao | Desculpa::MarcaDeComposicao)) => {
                item.desculpas.insert(d);
                let (chave, rotulo) = marca_de(&linha);
                if item.marcas.len() < MAX_LINHAS || item.marcas.contains_key(&chave) {
                    item.marcas.entry(chave).or_insert_with(|| (rotulo, BTreeSet::new())).1.insert(pagina);
                }
                continue;
            }
            Some(d) => drop(item.desculpas.insert(d)),
            // A primeira linha de estranhar passa à frente, para o corte não a esconder.
            None => {
                if !std::mem::replace(&mut item.estranhavel, true) {
                    item.linhas.insert(0, linha);
                    item.linhas.truncate(MAX_LINHAS);
                    continue;
                }
            }
        }
        if item.linhas.len() < MAX_LINHAS {
            item.linhas.push(linha);
        }
    }
}

/// Programas de diagramação: o nome do arquivo deles, impresso fora da área, é marca de
/// impressão.
const DE_DIAGRAMACAO: &[&str] = &[".indd", ".indb", ".indt", ".idml", ".qxd", ".qxp", ".cdr", ".p65", ".pmd"];

fn palavras(linha: &str) -> impl Iterator<Item = String> {
    linha.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).map(str::to_lowercase)
}

/// O texto com os números, e os nomes de mês, trocados por um sinal só: um código de
/// composição muda de dia, de mês e de quantidade de algarismos a cada página.
fn sem_numeros(texto: &str) -> String {
    const MESES: &[&str] = &[
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ];
    let mut limpo = texto.to_lowercase();
    for mes in MESES {
        limpo = limpo.replace(mes, "0");
    }
    let mut saida = String::with_capacity(limpo.len());
    for c in limpo.chars() {
        if !c.is_ascii_digit() {
            saida.push(c);
        } else if !saida.ends_with('#') {
            saida.push('#');
        }
    }
    saida
}

/// Data e hora (sem os segundos) escritas na linha.
fn data_e_hora(linha: &str) -> Option<String> {
    let partes: Vec<&str> = linha.split_whitespace().collect();
    let data =
        |p: &str| p.len() >= 8 && p.chars().all(|c| c.is_ascii_digit() || "/-.".contains(c)) && p.matches(['/', '-', '.']).count() == 2;
    let i = partes.iter().position(|p| data(p))?;
    let hora = partes.get(i + 1).filter(|h| h.contains(':')).map(|h| h.split(':').take(2).collect::<Vec<_>>().join(":"));
    Some(hora.map_or_else(|| partes[i].to_owned(), |h| format!("{} {h}", partes[i])))
}

/// Como agrupar uma marca e como mostrá-la: o arquivo de diagramação e a data dizem de
/// onde e quando o documento saiu.
fn marca_de(linha: &str) -> (String, String) {
    let baixo = linha.to_ascii_lowercase();
    let arquivo = DE_DIAGRAMACAO.iter().find_map(|e| baixo.find(e).map(|i| linha.get(..i + e.len()))).flatten().map(str::trim);
    let data = data_e_hora(linha);
    let rotulo = match (arquivo, &data) {
        (Some(a), Some(d)) => format!("{a}, {d}"),
        (Some(a), None) => a.to_owned(),
        (None, Some(d)) if so_data_e_hora(linha) => d.clone(),
        _ => linha.trim().to_owned(),
    };
    let chave = match (arquivo, &data) {
        (Some(a), _) => a.to_owned(),
        // Sem arquivo, o dia agrupa; a hora muda de página para página.
        (None, Some(d)) if so_data_e_hora(linha) => d.split(' ').next().unwrap_or_default().to_owned(),
        _ => sem_numeros(linha),
    };
    (chave, rotulo)
}

/// Só as letras e os algarismos, sem espaços: letras afastadas no título não mudam o texto.
fn junto(linha: &str) -> String {
    palavras(linha).collect()
}

/// Menos que isto coincide por acaso em qualquer documento.
const MINIMO_PARA_PROCURAR: usize = 10;

/// Uma linha só de data e hora fora da área: a marca que o programa de impressão põe.
fn so_data_e_hora(linha: &str) -> bool {
    let algarismos = linha.chars().filter(char::is_ascii_digit).count();
    let permitido = |c: char| c.is_ascii_digit() || c.is_whitespace() || "/-:.".contains(c);
    (10..=20).contains(&algarismos) && linha.contains(':') && linha.chars().all(permitido)
}

/// Uma palavra seguida só de números curtos.
fn entrada_de_indice(linha: &str) -> bool {
    let mut todas = palavras(linha);
    let palavra = todas.next().is_some_and(|p| p.chars().all(char::is_alphabetic));
    let resto: Vec<String> = todas.collect();
    palavra && !resto.is_empty() && resto.iter().all(|n| n.len() <= 4 && n.chars().all(|c| c.is_ascii_digit()))
}

/// Letras quase sem vogal, ou quase só sinais: o que sai de uma fonte sem mapa de letras.
fn ilegivel(linha: &str) -> bool {
    let sem_espaco = linha.chars().filter(|c| !c.is_whitespace()).count();
    let letras: Vec<char> = linha.chars().filter(|c| c.is_alphabetic()).flat_map(char::to_lowercase).collect();
    let vogais = letras.iter().filter(|c| "aeiouáàâãéêíóôõúüy".contains(**c)).count();
    let sinais = linha.chars().filter(|c| !c.is_alphanumeric() && !c.is_whitespace()).count();
    sem_espaco >= 6 && (letras.len() >= 5 && vogais * 100 < letras.len() * 15 || sinais * 10 > sem_espaco * 3)
}

/// Uma palavra que se lê: três letras ou mais, com vogal, e não é ela mesma ilegível.
fn tem_palavra_legivel(linha: &str) -> bool {
    !ilegivel(linha) && palavras(linha).any(|p| p.chars().filter(|c| c.is_alphabetic()).count() >= 3)
}

/// Até este número de palavras, uma linha sob a arte de uma capa é o título que ela repete.
const PALAVRAS_DE_TITULO: usize = 6;

/// Todos os trechos estão sob uma imagem que toma a maior parte da página.
fn sob_a_arte(trechos: &[&Trecho], pagina: &Pagina, area: Option<Caixa>) -> bool {
    let Some(area) = area else { return false };
    trechos.iter().all(|t| {
        let (x, y) = t.ponto(0.5);
        let por_cima: Vec<_> = pagina.formas.iter().filter(|f| f.ordem > t.ordem && f.opaca && f.caixa.contem(x, y)).collect();
        // Uma imagem grande por cima, com as figuras menores que a enfeitam. Uma tarja
        // junto não é enfeite de capa; havendo também um fundo do tamanho da página pintado
        // sobre o texto, as faixas menores são parte da arte.
        let grande = |f: &&Forma| f.caixa.area() > area.area() * IMAGEM_DE_PAGINA;
        let retangulos = || por_cima.iter().filter(|f| f.tipo == Tipo::Retangulo);
        por_cima.iter().any(|f| f.tipo == Tipo::Imagem && grande(f)) && (retangulos().next().is_none() || retangulos().any(grande))
    })
}

/// `visivel` é o texto visível da página, em palavras separadas e cercadas por espaço.
fn desculpa(linha: &str, visivel: &str) -> Option<Desculpa> {
    let baixo = linha.to_lowercase();
    if DE_DIAGRAMACAO.iter().any(|e| baixo.contains(e)) {
        return Some(Desculpa::MarcaDeImpressao);
    }
    let todas: Vec<String> = palavras(linha).collect();
    let palavra = todas.iter().any(|p| p.chars().filter(|c| c.is_alphabetic()).count() >= 3);
    // Um número comprido é documento, conta ou matrícula: esconder um é de estranhar.
    let numero = todas.iter().any(|p| p.chars().filter(char::is_ascii_digit).count() >= 6);
    let numeros: usize = todas.iter().map(|p| p.chars().filter(char::is_ascii_digit).count()).sum();
    if !palavra && !numero && numeros < 9 {
        return Some(Desculpa::Soltos);
    }
    if visivel.contains(&format!(" {} ", todas.join(" "))) {
        return Some(Desculpa::VisivelNaPagina);
    }
    (todas.len() < 2 && !numero).then_some(Desculpa::UmaPalavra)
}

fn examinar(documento: &Document) -> Achados {
    let desligadas = camadas_desligadas(documento);
    let mut leitor = Leitor::novo(documento);
    // O que se achou num conteúdo, para as páginas que o repetem na mesma área.
    let mut feitas: HashMap<(Chave, [u32; 4]), (Achadas, String)> = HashMap::new();
    let mut por_pagina: Vec<(usize, Achadas)> = Vec::new();
    // Páginas com texto comum à vista, sem nada sob imagem.
    let mut a_vista_em = 0;
    // O que se vê no documento todo, sem espaços.
    let mut a_vista = String::new();
    let mut registro = Registro::new();
    let mut tarjas = 0;
    let mut revisao = BTreeSet::new();
    for (i, id) in documento.page_iter().take(MAX_PAGINAS).enumerate() {
        let numero = i + 1;
        let area = area_da_pagina(documento, id);
        if let Some((chave, pagina)) = leitor.pagina(id) {
            let onde = area.map_or([0; 4], |a| [a.x0, a.y0, a.x1, a.y1].map(f32::to_bits));
            let (achadas, visivel) = feitas.entry((chave, onde)).or_insert_with(|| escondidos(&pagina, area, &desligadas));
            if a_vista.len() < MAX_A_VISTA {
                a_vista.extend(visivel.chars().filter(|c| *c != ' '));
            }
            let coberta = achadas.iter().any(|(j, ..)| *j == Jeito::SobAPagina);
            a_vista_em += usize::from(!coberta && visivel.chars().filter(|c| c.is_alphabetic()).count() >= TEXTO_DE_PAGINA);
            por_pagina.push((numero, achadas.clone()));
        }
        tarjas += anotacoes(documento, id, numero, &mut registro, &mut revisao);
    }
    // Em quantas páginas cada linha escondida aparece, sem contar os números.
    let mut repeticoes: HashMap<(Jeito, String), BTreeSet<usize>> = HashMap::new();
    for (numero, achadas) in &por_pagina {
        for (jeito, linhas, _) in achadas {
            for (linha, _) in linhas {
                repeticoes.entry((*jeito, sem_numeros(&junto(linha)))).or_default().insert(*numero);
            }
        }
    }
    let lidas = por_pagina.len();
    // Digitalizado é o documento, não uma página dele: com mais páginas de texto à vista do
    // que cobertas, a página coberta pela imagem é um texto escondido.
    let cobertas = por_pagina.iter().filter(|(_, a)| a.iter().any(|(j, ..)| *j == Jeito::SobAPagina)).count();
    let isolada = a_vista_em > cobertas;
    let a_vista_sem_numeros = sem_numeros(&a_vista);
    for (numero, achadas) in por_pagina {
        for (jeito, mut linhas, quantos) in achadas {
            let jeito = match jeito {
                Jeito::SobAPagina if isolada => Jeito::Coberto,
                Jeito::SobAPagina => Jeito::Reconhecimento,
                outro => outro,
            };
            for (linha, motivo) in linhas.iter_mut().filter(|(_, m)| m.is_none()) {
                let procurado = junto(linha);
                let modelo = sem_numeros(&procurado);
                let paginas = repeticoes.get(&(jeito, modelo.clone())).map_or(0, BTreeSet::len);
                let longo = procurado.chars().count() >= MINIMO_PARA_PROCURAR;
                if jeito == Jeito::ForaDaPagina && paginas >= 3 && paginas * 5 >= lidas * 4 {
                    *motivo = Some(Desculpa::MarcaDeComposicao);
                } else if longo && (a_vista.contains(&procurado) || paginas >= 2 && a_vista_sem_numeros.contains(&modelo)) {
                    // O rodapé coberto numa página aparece nas outras, com outro número.
                    *motivo = Some(Desculpa::VisivelNoDocumento);
                }
            }
            anotar(&mut registro, jeito, numero, linhas, quantos);
        }
    }
    let mut achados = descrever(&registro, tarjas);
    for marca in revisao {
        achados.dados.push(Dado::indicio("Estado de revisão anotado", marca, FONTE));
    }
    if leitor.cortado {
        let motivo = "o conteúdo das páginas passa do limite de operações ou de tempo: só parte foi examinada";
        achados.falhas.push(Erro::analise(motivo));
    }
    achados
}

/// O que está escondido num conteúdo: o jeito, as linhas e quantos trechos.
type Achadas = Vec<(Jeito, Vec<Linha>, usize)>;

/// Devolve também o texto visível da página, em palavras cercadas por espaço.
fn escondidos(pagina: &Pagina, area: Option<Caixa>, desligadas: &HashSet<ObjectId>) -> (Achadas, String) {
    let mut por_jeito: BTreeMap<Jeito, Vec<&Trecho>> = BTreeMap::new();
    let com_letras = pagina.trechos.iter().filter(|t| t.texto.chars().any(char::is_alphanumeric));
    let mut visiveis = Vec::new();
    for (i, trecho) in com_letras.enumerate() {
        // Cada trecho é comparado com todas as formas: cresce com o produto dos dois.
        if i % 256 == 0 && prazo::esgotado() {
            break;
        }
        match como_se_esconde(trecho, pagina, area, desligadas) {
            Some(jeito) => por_jeito.entry(jeito).or_default().push(trecho),
            None => visiveis.push(trecho),
        }
    }
    let visivel: Vec<String> = juntar(visiveis).iter().flat_map(|l| palavras(l)).collect();
    let visivel = format!(" {} ", visivel.join(" "));
    let mut achadas = Achadas::new();
    for (jeito, trechos) in por_jeito {
        // Uma ou duas letras sob uma forma são rótulos de figura, não um texto escondido.
        let letras = trechos.iter().flat_map(|t| t.texto.chars()).filter(|c| c.is_alphanumeric()).count();
        if matches!(jeito, Jeito::Coberto | Jeito::CorDoFundo | Jeito::SobAPagina) && letras < 3 {
            continue;
        }
        let quantos = trechos.len();
        let de_capa = matches!(jeito, Jeito::Coberto | Jeito::SobAPagina) && sob_a_arte(&trechos, pagina, area);
        let linhas = juntar(trechos);
        // Havendo lixo e nenhuma palavra, os números soltos no meio também são lixo.
        let lixo = linhas.iter().any(|l| ilegivel(l)) && !linhas.iter().any(|l| tem_palavra_legivel(l));
        let linhas = linhas.into_iter().map(|l| {
            let marca = jeito == Jeito::ForaDaPagina && so_data_e_hora(&l);
            let titulo = de_capa && palavras(&l).count() <= PALAVRAS_DE_TITULO;
            // "Index 453" em modo invisível é entrada de índice, não uma frase.
            let indice = jeito == Jeito::Invisivel && entrada_de_indice(&l);
            let motivo = marca
                .then_some(Desculpa::MarcaDeImpressao)
                .or_else(|| (lixo || ilegivel(&l)).then_some(Desculpa::Ilegivel))
                .or_else(|| indice.then_some(Desculpa::UmaPalavra))
                .or_else(|| desculpa(&l, &visivel))
                .or_else(|| titulo.then_some(Desculpa::SobAArte));
            (l, motivo)
        });
        achadas.push((jeito, linhas.collect(), quantos));
    }
    (achadas, visivel)
}

fn como_se_esconde(t: &Trecho, pagina: &Pagina, area: Option<Caixa>, desligadas: &HashSet<ObjectId>) -> Option<Jeito> {
    if t.camada.is_some_and(|c| desligadas.contains(&c)) {
        return Some(Jeito::CamadaDesligada);
    }
    if matches!(t.modo, 3 | 7) || t.alfa < 0.05 {
        let digitalizada =
            area.is_some_and(|a| pagina.formas.iter().any(|f| f.tipo == Tipo::Imagem && f.caixa.area() > a.area() * IMAGEM_DE_PAGINA));
        return Some(if digitalizada { Jeito::Reconhecimento } else { Jeito::Invisivel });
    }
    // Fora só quando o trecho inteiro está fora, na direção em que for escrito.
    let extremos = [t.ponto(0.0), t.ponto(0.5), t.ponto(1.0)];
    if area.is_some_and(|a| extremos.iter().all(|&(x, y)| !a.contem(x, y))) {
        return Some(Jeito::ForaDaPagina);
    }
    if t.tamanho > 0.0 && t.tamanho < 1.0 {
        return Some(Jeito::Minusculo);
    }
    // Dois pontos do meio do trecho, para uma forma que só o toca não contar.
    let pontos = [t.ponto(0.2), t.ponto(0.8)];
    let sob = |caixa: &Caixa| pontos.iter().all(|&(x, y)| caixa.contem(x, y));
    let por_cima: Vec<_> = pagina
        .formas
        .iter()
        .filter(|f| f.ordem > t.ordem && f.opaca && matches!(f.tipo, Tipo::Retangulo | Tipo::Imagem) && sob(&f.caixa))
        .collect();
    if !por_cima.is_empty() {
        // A página digitalizada por cima do texto reconhecido, como alguns leitores de
        // digitalização gravam. Havendo também algo menor por cima, é outra coisa.
        let so_a_pagina =
            area.is_some_and(|a| por_cima.iter().all(|f| f.tipo == Tipo::Imagem && f.caixa.area() > a.area() * IMAGEM_QUE_COBRE_A_PAGINA));
        return Some(if so_a_pagina { Jeito::SobAPagina } else { Jeito::Coberto });
    }
    // O fundo é a última forma pintada antes, ou o papel branco.
    let fundo = pagina.formas.iter().rfind(|f| f.ordem < t.ordem && sob(&f.caixa));
    let cor_do_fundo = match fundo {
        None => Some([1.0; 3]),
        Some(f) if matches!(f.tipo, Tipo::Retangulo) && f.opaca => f.cor,
        Some(_) => None,
    };
    let contorno = matches!(t.modo, 1 | 2 | 5 | 6);
    (!contorno && mesma_cor(t.cor, cor_do_fundo)).then_some(Jeito::CorDoFundo)
}

fn mesma_cor(a: Cor, b: Cor) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.04))
}

fn caixa_de(documento: &Document, pagina: ObjectId, chave: &[u8]) -> Option<Caixa> {
    let mut atual = documento.get_dictionary(pagina).ok()?;
    for _ in 0..32 {
        if let Ok(valor) = atual.get_deref(chave, documento) {
            let n = valor.as_array().ok()?.iter().filter_map(|o| o.as_float().ok()).collect::<Vec<_>>();
            let [x0, y0, x1, y1] = n.as_slice() else { return None };
            return Caixa::de_pontos([(*x0, *y0), (*x1, *y1)]);
        }
        atual = atual.get_deref(b"Parent", documento).ok()?.as_dict().ok()?;
    }
    None
}

/// A parte visível: `CropBox`, ou `MediaBox`.
fn area_da_pagina(documento: &Document, pagina: ObjectId) -> Option<Caixa> {
    caixa_de(documento, pagina, b"CropBox").or_else(|| caixa_de(documento, pagina, b"MediaBox"))
}

fn referencias(documento: &Document, dicionario: &Dictionary, chave: &[u8]) -> HashSet<ObjectId> {
    let lista = dicionario.get_deref(chave, documento).ok().and_then(|o| o.as_array().ok());
    lista.into_iter().flatten().filter_map(|o| o.as_reference().ok()).collect()
}

/// As camadas que a visualização padrão do documento deixa desligadas.
fn camadas_desligadas(documento: &Document) -> HashSet<ObjectId> {
    let dicionario = |d: &Dictionary, chave: &[u8]| -> Option<Dictionary> { d.get_deref(chave, documento).ok()?.as_dict().ok().cloned() };
    let Some(propriedades) = documento.catalog().ok().and_then(|c| dicionario(c, b"OCProperties")) else {
        return HashSet::new();
    };
    let Some(padrao) = dicionario(&propriedades, b"D") else { return HashSet::new() };
    let mut desligadas = referencias(documento, &padrao, b"OFF");
    if padrao.get(b"BaseState").and_then(Object::as_name).is_ok_and(|n| n == b"OFF") {
        let ligadas = referencias(documento, &padrao, b"ON");
        desligadas.extend(referencias(documento, &propriedades, b"OCGs").difference(&ligadas));
    }
    desligadas
}

/// Anota as anotações escondidas e devolve quantas tarjas marcadas e não aplicadas há.
fn anotacoes(documento: &Document, pagina: ObjectId, numero: usize, registro: &mut Registro, revisao: &mut BTreeSet<String>) -> usize {
    let lista = documento.get_dictionary(pagina).ok().and_then(|p| p.get_deref(b"Annots", documento).ok()).and_then(|o| o.as_array().ok());
    let mut tarjas = 0;
    for anotacao in lista.into_iter().flatten().take(1000) {
        let Ok((_, Object::Dictionary(d))) = documento.dereference(anotacao) else { continue };
        let tipo = d.get(b"Subtype").and_then(Object::as_name).unwrap_or_default();
        tarjas += usize::from(tipo == b"Redact");
        // 2: escondida; 32: não é mostrada. Links e janelinhas não têm conteúdo próprio.
        let escondida = d.get(b"F").and_then(Object::as_i64).unwrap_or(0) & (2 | 32) != 0;
        // "Aceito" e "rejeitado" de uma revisão são anotações escondidas por definição.
        if escondida && d.has(b"State") {
            let texto = d.get_deref(b"Contents", documento).ok().and_then(|o| decode_text_string(o).ok());
            if let Some(texto) = texto.filter(|t| !t.trim().is_empty() && revisao.len() < MAX_LINHAS) {
                revisao.insert(texto);
            }
            continue;
        }
        if escondida && !matches!(tipo, b"Link" | b"Popup") {
            let texto = d.get_deref(b"Contents", documento).ok().and_then(|o| decode_text_string(o).ok());
            if let Some(texto) = texto.filter(|t| !t.trim().is_empty()) {
                anotar(registro, Jeito::Anotacao, numero, vec![(texto, None)], 1);
            }
        }
    }
    tarjas
}

fn paginas(lista: &[usize]) -> Fixo {
    let mut partes: Vec<&dyn Parte> = Vec::new();
    for (i, pagina) in lista.iter().take(MAX_PAGINAS_LISTADAS).enumerate() {
        if i > 0 {
            partes.push(&", ");
        }
        partes.push(pagina);
    }
    if lista.len() > MAX_PAGINAS_LISTADAS {
        partes.push(&" e outras");
    }
    Fixo::compor(&partes)
}

fn descrever(registro: &Registro, tarjas: usize) -> Achados {
    let mut achados = Achados::default();
    let mut suspeitos = Vec::new();
    for (&jeito, item) in registro {
        let campo = Fixo::from(jeito.nome());
        let resumo = Fixo::compor(&[&Fixo::contar(item.trechos, "trecho", "trechos"), &", página(s) ", &paginas(&item.paginas)]);
        achados.dados.push(Dado::fato(campo.clone(), resumo, FONTE));
        if jeito == Jeito::Reconhecimento {
            let explicacao = "Texto sob a imagem da página inteira, ou invisível sobre ela, é o normal de documento digitalizado";
            achados.dados.push(Dado::fato("Sobre o texto de reconhecimento", explicacao, FONTE));
            if !item.linhas.is_empty() {
                let campo = Fixo::compor(&[&campo, &": o que diz"]);
                achados.dados.push(Dado::indicio(campo, item.linhas.join("\n"), FONTE));
            }
            continue;
        }
        if item.estranhavel {
            suspeitos.push(jeito);
        } else {
            for d in &item.desculpas {
                let campo = Fixo::compor(&[&campo, &": por que não há alerta"]);
                achados.dados.push(Dado::fato(campo, d.explicacao(), FONTE));
            }
        }
        for (rotulo, paginas) in item.marcas.values() {
            let valor = format!("{rotulo}, {}", &*Fixo::contar(paginas.len(), "página", "páginas"));
            achados.dados.push(Dado::indicio("Marcas de impressão", valor, FONTE));
        }
        if !item.linhas.is_empty() {
            let campo = Fixo::compor(&[&campo, &": o que diz"]);
            achados.dados.push(Dado::indicio(campo, item.linhas.join("\n"), FONTE));
        }
    }
    if tarjas > 0 {
        let aviso = Fixo::compor(&[&Fixo::contar(tarjas, "marca de tarja", "marcas de tarja"), &" sem aplicar"]);
        achados.dados.push(Dado::fato("Tarja não aplicada", aviso, FONTE));
    }
    if !suspeitos.is_empty() || tarjas > 0 {
        let mut partes: Vec<&dyn Parte> = vec![&"Encontrado: "];
        let mut nomes: Vec<&'static str> = suspeitos.iter().map(|j| j.nome()).collect();
        if tarjas > 0 {
            nomes.push("tarja marcada e não aplicada");
        }
        for (i, nome) in nomes.iter().enumerate() {
            if i > 0 {
                partes.push(&"; ");
            }
            partes.push(nome);
        }
        partes.push(&". Alguns programas fazem isso sem intenção; vale abrir e comparar com o que se vê.");
        let descricao = Fixo::compor(&partes);
        achados.alertas.push(Alerta::novo("Há conteúdo no PDF que não aparece na página", descricao));
    }
    achados
}
