//! As frases sobre a história e as datas de um laudo: a tela, o PDF e a planilha usam as
//! mesmas.

use std::borrow::Cow;

use nucleo::{Dado, Data, Etapa, Filho, Laudo, Marco, Passo, Peso, TipoSecao, Valor};

pub fn etapa(etapa: Etapa) -> &'static str {
    match etapa {
        Etapa::Feito => "Feito",
        Etapa::GravadoDeNovo => "Gravado de novo",
        Etapa::Assinado => "Assinado",
        Etapa::Baixado => "Baixado",
        Etapa::Guardado => "Guardado",
        Etapa::Aberto => "Aberto",
        Etapa::Impresso => "Impresso",
        Etapa::Excluido => "Excluído",
        Etapa::Entregue => "Entregue",
    }
}

pub fn peso(peso: Peso) -> &'static str {
    match peso {
        Peso::Fato => "fato",
        Peso::IndicioForte => "indício forte",
        Peso::IndicioFraco => "indício fraco",
    }
}

/// A história do arquivo em poucas linhas: um passo ou uma lacuna por linha.
pub fn historia(laudo: &Laudo) -> Vec<String> {
    let passos = laudo.cadeia.iter().map(linha_do_passo);
    passos.chain(laudo.lacunas.iter().map(|l| format!("Não se sabe: {l}"))).collect()
}

/// Uma frase só, para o resumo: de onde veio ou, sem isso, quando foi feito.
pub fn frase(laudo: &Laudo) -> Option<String> {
    let de = |etapa: Etapa| laudo.cadeia.iter().find(|p| p.etapa == etapa);
    de(Etapa::Baixado).or_else(|| de(Etapa::Entregue)).or_else(|| de(Etapa::Feito)).or_else(|| laudo.cadeia.first()).map(linha_do_passo)
}

fn linha_do_passo(p: &Passo) -> String {
    match (p.etapa, p.quando) {
        // A frase termina em "desde".
        (Etapa::Guardado, Some(quando)) => format!("{}: {} {quando}", etapa(p.etapa), p.frase),
        (_, Some(quando)) => format!("{}: {}. Data: {quando}", etapa(p.etapa), p.frase),
        (_, None) => format!("{}: {}", etapa(p.etapa), p.frase),
    }
}

/// O campo que repete outro, com o texto achado.
const DIZ: &str = ": o que diz";

/// Os dados como se leem: "1 trecho, página 1" e o texto dele viram uma linha só.
pub fn juntar(dados: &[Dado]) -> Cow<'_, [Dado]> {
    if !dados.iter().any(|d| d.campo.ends_with(DIZ)) {
        return Cow::Borrowed(dados);
    }
    let mut saida: Vec<Dado> = Vec::new();
    for dado in dados {
        let base = dado.campo.strip_suffix(DIZ);
        match base.and_then(|base| saida.iter_mut().find(|s| *s.campo == *base)) {
            Some(resumo) => {
                resumo.valor = Valor::Texto(format!("{}: {}", resumo.valor, dado.valor));
                // Vale a certeza do que foi lido, que é a menor.
                resumo.certeza = dado.certeza;
            }
            None => saida.push(dado.clone()),
        }
    }
    Cow::Owned(saida)
}

/// Para uma data sem fuso, a faixa de tempo que ela pode ser.
pub fn faixa(marco: &Marco) -> Option<String> {
    let curta = |d: Data| d.local.strftime("%d/%m/%Y %H:%M").to_string();
    marco
        .quando
        .fuso
        .is_none()
        .then(|| format!("Sem fuso: em hora universal, entre {} e {}", curta(marco.mais_cedo), curta(marco.mais_tarde)))
}

/// "Datas que o documento declara" ou "Datas que este computador registra".
pub fn grupo_de_datas(do_sistema: bool) -> &'static str {
    if do_sistema { "Datas que este computador registra" } else { "Datas que o documento declara" }
}

/// O campo e o analisador que sustentam um alerta, e os campos (pelo fim do nome) onde
/// está o que foi achado.
pub struct Pista {
    pub campo: &'static str,
    pub analisador: &'static str,
    achados: &'static [&'static str],
}

/// Fins de nome que outros grupos de campos podem repetir, com os começos que valem.
const SO_DE: &[(&str, &[&str])] = &[(": conferência", &["Assinatura ", "Carimbo do tempo "])];

impl Pista {
    /// O campo é um dos que o alerta achou? O fim do nome sozinho não basta onde outra
    /// origem pode ter um campo com o mesmo fim.
    fn achado(&self, campo: &str) -> bool {
        self.achados.iter().any(|fim| {
            let comecos = SO_DE.iter().find(|(f, _)| f == fim).map(|(_, c)| *c);
            campo.ends_with(fim) && comecos.is_none_or(|c| c.iter().any(|inicio| campo.starts_with(inicio)))
        })
    }

    /// O campo sustenta o alerta, para levar a tela até ele.
    pub fn leva_a(&self, campo: &str) -> bool {
        // "Assinatura C2PA" e a do domínio do e-mail também começam com "Assinatura ".
        if self.achados.contains(&": conferência") { self.achado(campo) } else { campo.starts_with(self.campo) }
    }
}

pub fn pista(titulo: &str) -> Option<Pista> {
    let p = |campo, analisador, achados| Some(Pista { campo, analisador, achados });
    match titulo {
        "A extensão não combina com o conteúdo" => p("Extensão", "", &[]),
        "O PDF parece ter sido gravado mais de uma vez" => p("Revisões", "PDF", &[]),
        "Há texto retirado que continua dentro do PDF" => p("Versões recuperadas", "Versões do PDF", &["Texto que saiu"]),
        "A assinatura digital não confere" => p("Assinatura ", "PDF", &[": bytes assinados", ": bytes carimbados", ": conferência"]),
        "Há conteúdo depois da última assinatura" => p("Bytes depois do trecho assinado", "PDF", &["Bytes depois do trecho assinado"]),
        "O PDF traz arquivos anexados" => p("Anexos", "PDF", &["Nome do anexo"]),
        "O PDF contém JavaScript" => p("JavaScript", "PDF", &[]),
        "Há conteúdo no PDF que não aparece na página" => {
            p("Tarja não aplicada", "Conteúdo escondido", &[": o que diz", "Tarja não aplicada"])
        }
        "Há restos com conteúdo dentro do PDF" => p("Texto que nenhuma página usa", "Restos no PDF", &["Texto que nenhuma página usa"]),
        "Há caracteres escondidos no texto" => {
            p("Caracteres invisíveis", "Texto escondido", &["Sequência que eles formam", "Exemplos dessas palavras"])
        }
        "O documento contém macro" | "Há macro num arquivo cuja extensão não admite macro" => p("Macro", "Office", &[]),
        "O documento tem vínculos externos" => p("Vínculos externos", "Office", &["Destino do vínculo"]),
        "As credenciais de conteúdo não conferem" => p("Assinatura C2PA", "C2PA", &["Problema encontrado"]),
        "O arquivo declara ter conteúdo gerado por IA" => p("Credenciais de conteúdo", "C2PA", &[]),
        "Há conteúdo guardado que não aparece na leitura normal" => {
            p("Trechos", "Office", &["Trecho apagado", "Texto oculto", "Aba oculta", "Slide oculto"])
        }
        "O ZIP tem entradas com o mesmo nome" | "O ZIP tem nomes suspeitos" | "Compactação anormal" => p("Entrada ", "ZIP", &[]),
        "A lista de entradas do ZIP foi cortada" => p("Entradas", "ZIP", &[]),
        _ => None,
    }
}

/// Linhas mostradas junto do alerta, e o tamanho de cada uma.
const LINHAS_ACHADAS: usize = 4;
const LETRAS_POR_LINHA: usize = 160;

/// O alerta que vem de um arquivo de dentro chama-se "lugar: título". Aqui, o lugar, o
/// título original e os arquivos de dentro citados no detalhe.
fn de_dentro<'a>(laudo: &'a Laudo, titulo: &'a str, detalhe: Option<&str>) -> Option<(&'a str, Vec<usize>)> {
    let (lugar, original) = titulo.split_once(": ")?;
    pista(original)?;
    let detalhe = detalhe.unwrap_or_default();
    let citado = |f: &Filho| *f.papel == *lugar && f.nome.as_deref().is_none_or(|n| detalhe.contains(n));
    let filhos: Vec<usize> = (0..laudo.filhos.len()).filter(|&i| citado(&laudo.filhos[i])).collect();
    (!filhos.is_empty()).then_some((original, filhos))
}

/// O arquivo de dentro a que o alerta leva: o primeiro citado que tem o que mostrar.
pub fn filho_do_alerta(laudo: &Laudo, titulo: &str, detalhe: Option<&str>) -> Option<(usize, usize)> {
    let (original, filhos) = de_dentro(laudo, titulo, detalhe)?;
    let pista = pista(original)?;
    filhos.into_iter().find_map(|f| {
        let dados = juntar(&laudo.filhos[f].dados);
        let achado = |d: &Dado| pista.achado(&d.campo);
        (!dados.is_empty()).then(|| (f, dados.iter().position(achado).unwrap_or(0)))
    })
}

/// Numa assinatura que falhou, uma das respostas pode estar certa: junto do alerta, ela
/// pareceria desmenti-lo.
fn esta_certo(dado: &Dado) -> bool {
    let assinatura = ["Assinatura ", "Carimbo do tempo "].iter().any(|c| dado.campo.starts_with(c));
    assinatura && ["Íntegros", "Confere"].iter().any(|c| dado.valor.to_string().starts_with(c))
}

/// As primeiras linhas do que o alerta achou. Traz texto do arquivo: nunca vai para um
/// documento pedido por IA.
pub fn achados(laudo: &Laudo, titulo: &str, detalhe: Option<&str>) -> Vec<String> {
    let mut saida = Vec::new();
    let mut sobrou = false;
    if let Some(pista) = pista(titulo) {
        // O que veio deste computador não é conteúdo do arquivo.
        let dados = laudo.secoes.iter().filter(|s| s.tipo != TipoSecao::Origem).flat_map(|s| &s.dados);
        for dado in dados.filter(|d| pista.achado(&d.campo) && !esta_certo(d)) {
            let todos = laudo.secoes.iter().flat_map(|s| &s.dados);
            linhas_do_achado(&mut saida, &mut sobrou, &rotulo(todos, dado), &dado.valor);
        }
    } else if let Some((original, filhos)) = de_dentro(laudo, titulo, detalhe)
        && let Some(pista) = self::pista(original)
    {
        for filho in filhos.into_iter().map(|f| &laudo.filhos[f]) {
            let dados = filho.dados.iter().filter(|d| pista.achado(&d.campo) && !esta_certo(d));
            for dado in dados {
                let nome = filho.nome.as_deref().unwrap_or("(sem nome)");
                let campo = format!("{nome} › {}", rotulo(filho.dados.iter(), dado));
                linhas_do_achado(&mut saida, &mut sobrou, &campo, &dado.valor);
            }
        }
    }
    if sobrou {
        saida.push("Há mais: veja os dados.".into());
    }
    saida
}

/// Junta as linhas de um valor, até o teto, com o nome do campo na primeira.
fn linhas_do_achado(saida: &mut Vec<String>, sobrou: &mut bool, campo: &str, valor: &Valor) {
    let valor = valor.to_string();
    for (i, linha) in valor.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        if saida.len() == LINHAS_ACHADAS {
            *sobrou = true;
            return;
        }
        let mut curta: String = linha.trim().chars().take(LETRAS_POR_LINHA).collect();
        if curta.len() < linha.trim().len() {
            curta.push('…');
        }
        saida.push(if i == 0 { format!("{campo}: {curta}") } else { curta });
    }
}

/// "Texto coberto: o que diz" vira "Texto coberto (1 trecho, página 1)".
fn rotulo<'a>(mut vizinhos: impl Iterator<Item = &'a Dado>, dado: &Dado) -> String {
    let Some(base) = dado.campo.strip_suffix(DIZ) else { return dado.campo.to_string() };
    match vizinhos.find(|d| *d.campo == *base) {
        Some(resumo) => format!("{base} ({})", resumo.valor),
        None => base.to_owned(),
    }
}

/// "Assinatura 1: titular" vira o grupo "Assinatura 1" e o nome "titular". Sem número no
/// começo, o campo não tem grupo.
pub fn grupo_do_campo(campo: &str) -> (Option<&str>, &str) {
    match campo.split_once(": ") {
        Some((grupo, nome)) if grupo.ends_with(|c: char| c.is_ascii_digit()) => (Some(grupo), nome),
        _ => (None, campo),
    }
}

/// Com a primeira letra maiúscula.
pub fn maiuscula(texto: &str) -> String {
    let mut letras = texto.chars();
    letras.next().map(|p| p.to_uppercase().chain(letras).collect()).unwrap_or_default()
}

/// Vai antes da lista dos arquivos de dentro.
pub const SOBRE_OS_FILHOS: &str = "Figuras, anexos e entradas que o arquivo carrega. Os dados de cada um são dele, e não do documento.";

/// Um arquivo de dentro, no lugar dele na lista.
pub struct Ramo<'a> {
    pub posicao: usize,
    pub filho: &'a Filho,
    /// Quantos arquivos o contêm, fora o analisado.
    pub nivel: usize,
    /// Tem dados, ou contém quem tenha.
    pub com_dados: bool,
}

/// Os arquivos de dentro em árvore: cada um depois de quem o contém.
pub fn filhos(laudo: &Laudo) -> Vec<Ramo<'_>> {
    let lista = &laudo.filhos;
    // Só vale um pai que veio antes: um laudo adulterado não pode fazer um laço.
    let pai = |i: usize| lista[i].dentro_de.filter(|&p| p < i);
    // O que não foi examinado também não pode ficar recolhido.
    let mut com_dados: Vec<bool> = lista.iter().map(|f| !f.dados.is_empty() || !f.incompleto.is_empty()).collect();
    for i in (0..lista.len()).rev() {
        if let Some(p) = pai(i)
            && com_dados[i]
        {
            com_dados[p] = true;
        }
    }
    let mut dentro = vec![Vec::new(); lista.len()];
    let mut raizes = Vec::new();
    for i in 0..lista.len() {
        match pai(i) {
            Some(p) => dentro[p].push(i),
            None => raizes.push(i),
        }
    }
    let mut ramos = Vec::with_capacity(lista.len());
    let mut falta: Vec<(usize, usize)> = raizes.into_iter().rev().map(|i| (i, 0)).collect();
    while let Some((posicao, nivel)) = falta.pop() {
        ramos.push(Ramo { posicao, filho: &lista[posicao], nivel, com_dados: com_dados[posicao] });
        falta.extend(dentro[posicao].iter().rev().map(|&i| (i, nivel + 1)));
    }
    ramos
}

/// "Figura · foto.jpg".
pub fn titulo_do_filho(filho: &Filho) -> String {
    match &filho.nome {
        Some(nome) => format!("{} · {nome}", maiuscula(&filho.papel)),
        None => maiuscula(&filho.papel),
    }
}

/// Tipo, tamanho e, se não está direto no arquivo, dentro de quem.
pub fn sobre_o_filho(laudo: &Laudo, filho: &Filho) -> String {
    let tamanho = Valor::Bytes { bytes: filho.tamanho };
    let mut texto = format!("{} · {tamanho}", filho.tipo);
    if let Some(pai) = filho.dentro_de.and_then(|p| laudo.filhos.get(p)) {
        texto = format!("{texto} · dentro de {}", titulo_do_filho(pai));
    }
    for falta in &filho.incompleto {
        texto = format!("{texto} · Não examinado: {falta}");
    }
    texto
}

#[cfg(test)]
mod testes_de_origem;
