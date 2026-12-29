//! A comparação em camadas, da mais forte para a mais fraca.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use nucleo::{Classe, Impressao, Pagina, TipoImpresso};
use serde::{Deserialize, Serialize};

use crate::{imagem, texto};

/// A camada mais forte que respondeu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Camada {
    /// Os mesmos bytes (fato).
    Identicos,
    /// Mesmo texto, desenho e figuras; só o que diz quem gravou difere.
    MesmoConteudo,
    /// Há páginas, figuras ou partes iguais.
    PartesIguais,
    /// Texto ou imagem parecidos (indício).
    Parecidos,
    Nenhuma,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relacao {
    /// O conteúdo de A é anterior ao de B: B começa com os bytes de A.
    AVersaoAnteriorDeB,
    BVersaoAnteriorDeA,
    /// Um vem do outro, ou os dois de um terceiro: a direção não se sabe.
    MesmaOrigem,
    SemRelacao,
}

/// O resultado. `motivos`, `iguais` e `diferencas` podem citar texto e nomes dos
/// arquivos: só no app.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Comparacao {
    pub camada: Camada,
    pub relacao: Relacao,
    /// De 0 a 1, quando há o que medir: fração do texto ou do desenho em comum.
    pub semelhanca: Option<f32>,
    pub motivos: Vec<String>,
    pub iguais: Vec<String>,
    pub diferencas: Vec<String>,
    /// O que não foi lido em um dos dois: a comparação pode estar incompleta.
    pub incompleto: Vec<String>,
    /// Entre duas imagens iguais fora de uma área, o retângulo dela: esquerda, topo,
    /// largura e altura, em frações de cada imagem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<[f32; 4]>,
}

/// Só o que a comparação prova: um arquivo é o começo do outro. Quem foi feito primeiro
/// não sai daí, porque cortar o maior nesse ponto dá o mesmo menor.
fn motivo_do_prefixo(menor: &str, maior: &str, bytes: u64) -> String {
    format!(
        "Os primeiros {bytes} bytes de {maior} são o arquivo {menor} inteiro: {maior} foi gravado de novo por cima dele. O conteúdo \
         de {menor} é o mais antigo, mas alguém também pode ter obtido {menor} cortando {maior} nesse ponto."
    )
}

/// Fração do texto do menor que precisa estar no maior para dizer "mesma origem". Alto de
/// propósito: num documento curto, a capa e os avisos do modelo passam de 0,6, e afirmar
/// origem comum entre dois documentos diferentes é o pior erro possível.
const TEXTO_DA_MESMA_ORIGEM: f32 = 0.8;
/// Abaixo disto, dois textos lidos são de coisas diferentes, por mais parecido que o
/// desenho seja: é o que separa duas páginas do mesmo modelo.
const TEXTO_QUE_DESMENTE: f32 = 0.55;
const TEXTO_PARECIDO: f32 = 0.4;
/// Menos sequências que isto não sustentam conclusão.
const MINIMO_DE_SEQUENCIAS: usize = 30;
const IMAGEM_DA_MESMA_ORIGEM: f32 = 0.9;
const IMAGEM_PARECIDA: f32 = 0.7;
const MAX_ITENS: usize = 40;
const MAX_TRECHOS: usize = 3;

/// As palavras, sem as linhas que se repetem em mais de uma página: cabeçalho e rodapé
/// são do modelo, e repetidos inflariam o que há em comum.
fn todo_o_texto(paginas: &[Pagina]) -> Vec<String> {
    let mut em_paginas: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
    for (i, p) in paginas.iter().enumerate() {
        for linha in p.texto.lines() {
            em_paginas.entry(linha.trim()).or_default().insert(i);
        }
    }
    let linhas = paginas.iter().flat_map(|p| p.texto.lines()).filter(|l| em_paginas.get(l.trim()).is_none_or(|em| em.len() < 2));
    linhas.flat_map(texto::palavras).collect()
}

/// Fração das sequências do menor que também estão no outro, e quantas o menor tem.
fn contido(a: &HashSet<String>, b: &HashSet<String>) -> (f32, usize) {
    let (menor, maior) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if menor.is_empty() {
        return (0.0, 0);
    }
    (menor.iter().filter(|s| maior.contains(*s)).count() as f32 / menor.len() as f32, menor.len())
}

fn mesmas_paginas(a: &[Pagina], b: &[Pagina]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| texto::palavras(&x.texto) == texto::palavras(&y.texto) && x.desenho == y.desenho && x.figuras == y.figuras)
}

/// As partes que contam como conteúdo, sem as que só dizem quem gravou.
fn conteudo(i: &Impressao) -> BTreeMap<(&str, &str), usize> {
    let mut partes = BTreeMap::new();
    // No PDF o nome é genérico e o número dos objetos muda ao regravar: vale o resumo.
    for p in i.partes.iter().filter(|p| p.classe != Classe::Metadado) {
        *partes.entry((p.nome.as_str(), p.sha256.as_str())).or_insert(0) += 1;
    }
    partes
}

fn mesmo_conteudo(a: &Impressao, b: &Impressao) -> bool {
    if a.tipo != b.tipo || !a.incompleto.is_empty() || !b.incompleto.is_empty() {
        return false;
    }
    match a.tipo {
        TipoImpresso::Pdf => !a.paginas.is_empty() && mesmas_paginas(&a.paginas, &b.paginas) && conteudo(a) == conteudo(b),
        TipoImpresso::Documento => !a.partes.is_empty() && conteudo(a) == conteudo(b),
        TipoImpresso::Imagem => a.pontos.is_some() && a.pontos == b.pontos,
        TipoImpresso::Texto => !todo_o_texto(&a.paginas).is_empty() && todo_o_texto(&a.paginas) == todo_o_texto(&b.paginas),
        TipoImpresso::Outro => false,
    }
}

fn citar(trechos: Vec<String>) -> String {
    trechos.iter().map(|t| format!("\"{t}\"")).collect::<Vec<_>>().join(", ")
}

/// O que difere e o que é igual, página a página e parte a parte.
fn detalhar(a: &Impressao, b: &Impressao, iguais: &mut Vec<String>, diferencas: &mut Vec<String>) -> usize {
    let mut conteudo_igual = 0;
    if a.paginas.len() != b.paginas.len() {
        diferencas.push(format!("páginas: {} em A, {} em B", a.paginas.len(), b.paginas.len()));
    }
    for (i, (x, y)) in a.paginas.iter().zip(&b.paginas).enumerate() {
        let n = i + 1;
        let (px, py) = (texto::palavras(&x.texto), texto::palavras(&y.texto));
        if px == py && x.desenho == y.desenho && x.figuras == y.figuras && !(px.is_empty() && x.desenho.is_empty()) {
            iguais.push(format!("página {n}"));
            conteudo_igual += 1;
        } else if px == py {
            let mut quais = Vec::new();
            if x.desenho != y.desenho {
                quais.push("o desenho (posição, espaçamento, cor ou traços)");
            }
            if x.figuras != y.figuras {
                quais.push("as figuras");
            }
            if x.texto != y.texto {
                quais.push("a pontuação ou as quebras de linha");
            }
            // Numa imagem não há desenho nem figuras: o que difere são os pontos. Sem nada
            // que difira, não há linha.
            if !quais.is_empty() {
                diferencas.push(format!("página {n}: mesmo texto; difere {}", quais.join(" e ")));
            }
        } else {
            let (sx, sy) = (texto::sequencias(&px), texto::sequencias(&py));
            let so_a = texto::trechos(&px, |s| !sy.contains(s), MAX_TRECHOS);
            let so_b = texto::trechos(&py, |s| !sx.contains(s), MAX_TRECHOS);
            let mut frase = format!("página {n}: o texto difere");
            if !so_a.is_empty() {
                frase += &format!("; só em A: {}", citar(so_a));
            }
            if !so_b.is_empty() {
                frase += &format!("; só em B: {}", citar(so_b));
            }
            diferencas.push(frase);
        }
    }

    if a.tipo == TipoImpresso::Imagem && b.tipo == TipoImpresso::Imagem && a.pontos != b.pontos {
        let o_que = match (a.dimensoes, b.dimensoes) {
            (Some(x), Some(y)) if x != y => format!("{} x {} em A, {} x {} em B", x.0, x.1, y.0, y.1),
            _ => "nos pontos".to_owned(),
        };
        diferencas.push(format!("a imagem difere: {o_que}"));
    }

    // Os campos declarados, um a um: diz o que mudou, e não só que mudou.
    let campos = |i: &Impressao| -> BTreeMap<String, String> {
        let mut mapa: BTreeMap<String, String> = BTreeMap::new();
        for (campo, valor) in &i.declarados {
            let junto = mapa.entry(campo.to_lowercase()).or_default();
            if !junto.is_empty() {
                junto.push_str(", ");
            }
            junto.push_str(valor);
        }
        mapa
    };
    let (da, db) = (campos(a), campos(b));
    for campo in da.keys().chain(db.keys()).collect::<BTreeSet<_>>() {
        let (x, y) = (da.get(campo), db.get(campo));
        if x != y {
            let vazio = |v: Option<&String>| v.map_or("nada".to_owned(), Clone::clone);
            diferencas.push(format!("{campo}: {} em A, {} em B", vazio(x), vazio(y)));
        }
    }

    let chaves = |i: &Impressao| -> BTreeSet<(Classe, String, String)> {
        i.partes.iter().map(|p| (p.classe, p.nome.clone(), p.sha256.clone())).collect()
    };
    let (ca, cb) = (chaves(a), chaves(b));
    let mut formato = false;
    for (classe, nome, _) in ca.intersection(&cb) {
        match classe {
            Classe::Metadado => {}
            Classe::Formato => formato = true,
            _ => {
                iguais.push(nome.clone());
                conteudo_igual += usize::from(matches!(classe, Classe::Conteudo | Classe::Figura | Classe::Anexo));
            }
        }
    }
    if formato {
        iguais.push("partes do formato".to_owned());
    }
    let nomes = |lado: &BTreeSet<(Classe, String, String)>, outro: &BTreeSet<(Classe, String, String)>| -> BTreeSet<(Classe, String)> {
        lado.difference(outro).map(|(c, n, _)| (*c, n.clone())).collect()
    };
    let (so_a, so_b) = (nomes(&ca, &cb), nomes(&cb, &ca));
    let mut formato_difere = false;
    for chave in so_a.union(&so_b) {
        let (classe, nome) = chave;
        // Com os campos ditos acima, a parte que os guarda não acrescenta nada.
        if *classe == Classe::Metadado && !da.is_empty() {
            continue;
        }
        if *classe == Classe::Formato {
            formato_difere = true;
            continue;
        }
        let onde = match (so_a.contains(chave), so_b.contains(chave)) {
            (true, true) => "diferente nos dois",
            (true, false) => "só em A",
            _ => "só em B",
        };
        diferencas.push(format!("{nome}: {onde}"));
    }
    if formato_difere {
        diferencas.push("partes do formato: diferentes".to_owned());
    }
    iguais.dedup();
    diferencas.dedup();
    conteudo_igual
}

fn anterior<'a>(de: &Impressao, em: &'a Impressao) -> Option<&'a nucleo::Gravacao> {
    em.anteriores.iter().find(|g| g.sha256 == de.sha256 && g.tamanho == de.tamanho)
}

/// Em que parte da imagem está o ponto.
fn onde((x, y): (f32, f32)) -> &'static str {
    const NOMES: [[&str; 3]; 3] = [
        ["no canto superior esquerdo", "no alto, ao centro", "no canto superior direito"],
        ["à esquerda, no meio", "no centro", "à direita, no meio"],
        ["no canto inferior esquerdo", "embaixo, ao centro", "no canto inferior direito"],
    ];
    let terco = |v: f32| {
        if v < 1.0 / 3.0 {
            0
        } else if v < 2.0 / 3.0 {
            1
        } else {
            2
        }
    };
    NOMES[terco(y)][terco(x)]
}

/// Compara duas fichas. A ordem só muda quem é "A" e "B" nas frases.
pub fn comparar(a: &Impressao, b: &Impressao) -> Comparacao {
    let mut r = Comparacao {
        camada: Camada::Nenhuma,
        relacao: Relacao::SemRelacao,
        semelhanca: None,
        motivos: Vec::new(),
        iguais: Vec::new(),
        diferencas: Vec::new(),
        incompleto: Vec::new(),
        area: None,
    };
    for (lado, ficha) in [("A", a), ("B", b)] {
        r.incompleto.extend(ficha.incompleto.iter().map(|m| format!("{lado}: {}", &**m)));
    }
    if a.sha256 == b.sha256 && a.tamanho == b.tamanho {
        r.camada = Camada::Identicos;
        r.relacao = Relacao::MesmaOrigem;
        r.semelhanca = Some(1.0);
        r.motivos.push(
            "São o mesmo arquivo, byte a byte. Cópias idênticas não se distinguem: nada no conteúdo diz de onde cada uma \
             veio."
                .to_owned(),
        );
        return r;
    }

    // A direção, só com prova: um começa com os bytes do outro.
    let direcao = if anterior(a, b).is_some() {
        r.motivos.push(motivo_do_prefixo("A", "B", a.tamanho));
        Some(Relacao::AVersaoAnteriorDeB)
    } else if anterior(b, a).is_some() {
        r.motivos.push(motivo_do_prefixo("B", "A", b.tamanho));
        Some(Relacao::BVersaoAnteriorDeA)
    } else {
        None
    };

    let partes_iguais = detalhar(a, b, &mut r.iguais, &mut r.diferencas);
    r.iguais.truncate(MAX_ITENS);
    r.diferencas.truncate(MAX_ITENS);

    let (ta, tb) = (texto::sequencias(&todo_o_texto(&a.paginas)), texto::sequencias(&todo_o_texto(&b.paginas)));
    let (texto_em_comum, sequencias) = contido(&ta, &tb);
    let imagens = a.grade.as_ref().zip(b.grade.as_ref()).map(|(x, y)| imagem::semelhanca(x, y));
    r.semelhanca = imagens.or((sequencias > 0).then_some(texto_em_comum));

    // Iguais fora de uma área, nas mesmas dimensões: uma foi alterada ali.
    let alterada =
        (a.tipo == TipoImpresso::Imagem && b.tipo == TipoImpresso::Imagem && a.dimensoes.is_some() && a.dimensoes == b.dimensoes)
            .then(|| a.grade.as_ref().zip(b.grade.as_ref()).and_then(|(x, y)| imagem::area_alterada(x, y)))
            .flatten();

    let mesma = if mesmo_conteudo(a, b) {
        r.camada = Camada::MesmoConteudo;
        r.motivos.push("O conteúdo é o mesmo; a diferença está no que diz quem gravou o arquivo, quando e com o quê.".to_owned());
        true
    } else if let Some(area) = alterada {
        r.camada = Camada::PartesIguais;
        r.semelhanca = Some(1.0 - area.fracao);
        r.area = Some(area.caixa);
        let mut frase = format!(
            "As duas imagens são iguais fora de uma área: {}, cerca de {:.0}% da imagem.",
            onde(area.centro),
            (area.fracao * 100.0).max(1.0)
        );
        if let Some(lado) = area.lisa {
            frase += &format!(" Em {}, a área é de uma cor só, como sob uma tarja.", ["A", "B"][lado]);
        }
        r.motivos.push(frase);
        r.motivos.push(
            "Uma pode ter sido alterada ali, ou são duas vias do mesmo modelo, preenchidas de modo diferente. Esta comparação \
             não diz qual dos casos é, nem qual das duas mudou."
                .to_owned(),
        );
        true
    } else {
        // Duas imagens quase iguais com uma área diferente são o mesmo formulário com outra
        // marca, outro número ou outro nome: nem o texto igual do modelo sustenta origem.
        let outra_marca = a.grade.as_ref().zip(b.grade.as_ref()).is_some_and(|(x, y)| imagem::area_diferente(x, y));
        let mesmo_desenho = imagens.is_some_and(|s| s >= IMAGEM_DA_MESMA_ORIGEM);
        let preenchido = mesmo_desenho && outra_marca;
        let por_texto = !preenchido && sequencias >= MINIMO_DE_SEQUENCIAS && texto_em_comum >= TEXTO_DA_MESMA_ORIGEM;
        // Imagem parecida só conta com texto que a confirme.
        let confirmada = sequencias >= MINIMO_DE_SEQUENCIAS && texto_em_comum >= TEXTO_QUE_DESMENTE;
        let por_imagem = mesmo_desenho && !outra_marca && confirmada;
        if preenchido {
            r.motivos.push("Mesmo desenho, com áreas diferentes, como num formulário preenchido de outro jeito.".to_owned());
        } else if mesmo_desenho && !confirmada {
            r.motivos.push("As imagens são muito parecidas, mas não houve texto para confirmar que é o mesmo documento.".to_owned());
        }
        let parecido =
            sequencias >= MINIMO_DE_SEQUENCIAS && texto_em_comum >= TEXTO_PARECIDO || imagens.is_some_and(|s| s >= IMAGEM_PARECIDA);
        r.camada = if partes_iguais > 0 {
            Camada::PartesIguais
        } else if por_texto || por_imagem || parecido {
            Camada::Parecidos
        } else {
            Camada::Nenhuma
        };
        if por_texto {
            r.motivos.push(format!(
                "{:.0}% das sequências de palavras do menor estão no outro: é o mesmo texto, com mudanças.",
                texto_em_comum * 100.0
            ));
        } else if sequencias > 0 && texto_em_comum > 0.0 {
            r.motivos.push(format!("{:.0}% do texto do menor aparece no outro.", texto_em_comum * 100.0));
        }
        if let Some(s) = imagens {
            r.motivos.push(format!("{:.0}% das áreas desenhadas das duas imagens coincidem.", s * 100.0));
        }
        por_texto || por_imagem
    };

    // A direção provada já diz que um está dentro do outro.
    if direcao.is_some() && matches!(r.camada, Camada::Nenhuma | Camada::Parecidos) {
        r.camada = Camada::PartesIguais;
    }
    r.relacao = match direcao {
        Some(direcao) => direcao,
        None if mesma => Relacao::MesmaOrigem,
        None => Relacao::SemRelacao,
    };
    if r.relacao == Relacao::SemRelacao && partes_iguais > 0 {
        r.motivos.push(
            "Há partes iguais, mas não o bastante para dizer que um veio do outro: um mesmo modelo, com cabeçalho, avisos ou \
             figura em comum, explica isso."
                .to_owned(),
        );
    }
    r
}
