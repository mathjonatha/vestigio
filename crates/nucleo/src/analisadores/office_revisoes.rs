//! O que o documento do Office guarda além do que aparece: alterações controladas,
//! comentários, texto, abas e slides ocultos, anotações, pessoas e sessões de edição.
//! Os nomes são os que o programa tinha configurado, e as datas vêm do relógio de quem
//! editou: nada disso identifica uma pessoa.

use std::collections::BTreeSet;

use super::Achados;
use crate::pacote::Pacote;
use crate::xml::{self, Passo};
use crate::{Alerta, Dado, Data, Erro, Fixo, Valor, datas, prazo};

const FONTE: &str = "Office, conteúdo do documento";
/// O relógio é o de quem editou. O Word grava a hora local com "Z" no fim: ali o fuso
/// fica desconhecido.
const FONTE_DATA: &str = "Office, registro de revisões e comentários";
/// Quantos itens de cada tipo são listados; a contagem continua.
const MAX_ITENS: usize = 50;
const MAX_TRECHO: usize = 200;
/// Partes numeradas (abas, slides) lidas, no máximo.
const MAX_PARTES: usize = 500;

/// Itens de um tipo: quantos são e o texto dos primeiros.
#[derive(Default)]
struct Lista {
    total: usize,
    itens: Vec<String>,
}

impl Lista {
    fn somar(&mut self, texto: &str, autor: Option<&str>, data: Option<&str>) {
        let texto = texto.trim();
        if texto.is_empty() {
            return;
        }
        self.total += 1;
        if self.itens.len() >= MAX_ITENS {
            return;
        }
        let mut item: String = texto.chars().take(MAX_TRECHO).collect();
        if texto.chars().count() > MAX_TRECHO {
            item.push('…');
        }
        let quem = match (autor, data.and_then(datas::iso8601)) {
            (Some(autor), Some(data)) => format!(" (por {autor}, em {})", data.local.date()),
            (Some(autor), None) => format!(" (por {autor})"),
            (None, Some(data)) => format!(" (em {})", data.local.date()),
            (None, None) => String::new(),
        };
        self.itens.push(item + &quem);
    }
}

/// A menor e a maior data vistas.
#[derive(Default)]
struct Periodo(Option<(Data, Data)>);

impl Periodo {
    fn somar(&mut self, data: Option<&str>) {
        let Some(data) = data.and_then(datas::iso8601) else { return };
        let (primeira, ultima) = self.0.get_or_insert((data, data));
        if data.local < primeira.local {
            *primeira = data;
        }
        if data.local > ultima.local {
            *ultima = data;
        }
    }
}

#[derive(Default)]
struct Revisoes {
    apagados: Lista,
    inseridos: Lista,
    ocultos: Lista,
    comentarios: Lista,
    anotacoes: Lista,
    /// Alterações sem texto próprio: formatação, linha de tabela, marca de parágrafo.
    alteracoes: usize,
    autores: BTreeSet<String>,
    contas: BTreeSet<String>,
    usuarios: BTreeSet<String>,
    datas_de_alteracao: Periodo,
    datas_de_comentario: Periodo,
    abas_ocultas: Lista,
    linhas_ocultas: usize,
    faixas_ocultas: usize,
    slides_ocultos: Lista,
}

impl Revisoes {
    fn autor(&mut self, autor: Option<&str>) {
        if let Some(autor) = autor.map(str::trim).filter(|a| !a.is_empty() && !a.starts_with("tc="))
            && self.autores.len() < MAX_ITENS
        {
            self.autores.insert(autor.to_owned());
        }
    }

    /// O nome de usuário que um caminho do Windows ou do macOS deixa escapar.
    fn caminho(&mut self, texto: &str) {
        if let Some(usuario) = usuario_no_caminho(texto)
            && self.usuarios.len() < MAX_ITENS
        {
            self.usuarios.insert(usuario);
        }
    }
}

pub(super) fn usuario_no_caminho(texto: &str) -> Option<String> {
    let simples = texto.replace('\\', "/").replace("%5C", "/").replace("%5c", "/").replace("%20", " ");
    let baixo = simples.to_ascii_lowercase();
    let i = baixo.find("/users/")?;
    // Sem a unidade ou o "file:", "/users/" é um endereço qualquer.
    let antes = &baixo[..i];
    if !(antes.ends_with(':') || baixo.starts_with("file:")) || antes.contains("http") {
        return None;
    }
    let nome = simples[i + "/users/".len()..].split(['/', '"']).next()?.trim();
    let generico = ["", "public", "default", "all users", "shared"].contains(&&*nome.to_ascii_lowercase());
    (!generico && nome.chars().count() <= 64).then(|| nome.to_owned())
}

fn atributo<'a>(atributos: &'a [(String, String)], nome: &str) -> Option<&'a str> {
    let local = |chave: &str| chave.rsplit(':').next() == Some(nome);
    atributos.iter().find(|(chave, _)| local(chave)).map(|(_, valor)| valor.as_str())
}

fn ligado(atributos: &[(String, String)], nome: &str) -> bool {
    atributo(atributos, nome).is_some_and(|v| !matches!(v, "0" | "false" | "off" | "none"))
}

/// Entradas `prefixoN.xml`, na ordem de N.
fn partes<'a>(nomes: &'a [String], prefixo: &str) -> Vec<&'a str> {
    let numero = |n: &str| -> Option<u32> {
        let resto = n.strip_prefix(prefixo)?.strip_suffix(".xml")?;
        if resto.is_empty() { Some(0) } else { resto.trim_start_matches(['_', '-']).parse().ok().or(Some(u32::MAX)) }
    };
    let mut achadas: Vec<(u32, &str)> = nomes.iter().filter_map(|n| Some((numero(n)?, n.as_str()))).collect();
    achadas.sort_unstable();
    achadas.truncate(MAX_PARTES);
    achadas.into_iter().map(|(_, n)| n).collect()
}

struct Leitura<'a> {
    pacote: &'a mut Pacote,
    falhas: Vec<Erro>,
}

impl Leitura<'_> {
    /// Uma parte que não existe é só ausência; uma que não se lê vira falha.
    fn percorrer(&mut self, entrada: &str, visitar: impl FnMut(Passo<'_>)) -> bool {
        if prazo::esgotado() {
            if self.falhas.is_empty() {
                self.falhas.push(Erro::analise("o tempo da análise acabou: parte do documento não foi lida"));
            }
            return false;
        }
        match self.pacote.ler(entrada) {
            Ok(Some(bytes)) => match xml::percorrer(&bytes, visitar) {
                Ok(()) => true,
                Err(e) => {
                    self.falhas.push(e.em(entrada));
                    false
                }
            },
            Ok(None) => false,
            Err(e) => {
                self.falhas.push(e);
                false
            }
        }
    }
}

pub(super) fn ler(pacote: &mut Pacote, nomes: &[String], achados: &mut Achados) {
    let mut leitura = Leitura { pacote, falhas: Vec::new() };
    let mut r = Revisoes::default();
    let tem = |nome: &str| nomes.iter().any(|n| n == nome);
    if tem("word/document.xml") || tem("word/document2.xml") {
        word(&mut leitura, nomes, &mut r, achados);
    } else if tem("xl/workbook.xml") {
        excel(&mut leitura, nomes, &mut r);
    } else if tem("ppt/presentation.xml") {
        powerpoint(&mut leitura, nomes, &mut r);
    }
    if nomes.iter().any(|n| n.starts_with("docprops/thumbnail.")) {
        achados.dados.push(Dado::fato("Miniatura do documento", "Presente", FONTE));
    }
    achados.falhas.append(&mut leitura.falhas);
    publicar(r, achados);
}

/// Corpo do Word: cabeçalhos, rodapés e notas também guardam revisões.
fn word(leitura: &mut Leitura, nomes: &[String], r: &mut Revisoes, achados: &mut Achados) {
    let mut corpos = vec!["word/document.xml", "word/document2.xml"];
    for prefixo in ["word/header", "word/footer", "word/footnotes", "word/endnotes"] {
        corpos.extend(partes(nomes, prefixo));
    }
    for entrada in corpos {
        corpo_do_word(leitura, entrada, r);
    }

    comentarios(leitura, "word/comments.xml", "comment", &["t"], r, |a| {
        (atributo(a, "author").map(str::to_owned), atributo(a, "date").map(str::to_owned).map(sem_fuso))
    });

    pessoas(leitura, "word/people.xml", r);

    let (mut sessoes, mut raiz, mut documento, mut controle) = (BTreeSet::new(), None, None, false);
    leitura.percorrer("word/settings.xml", |passo| {
        let Passo::Abre(nome, a) = passo else { return };
        let val = || atributo(&a, "val").filter(|v| v.len() <= 40).map(str::to_owned);
        match nome {
            "rsidRoot" => raiz = val(),
            "rsid" => {
                if sessoes.len() < 100_000 {
                    sessoes.extend(val());
                }
            }
            "docId" if documento.is_none() => documento = val(),
            "trackRevisions" => controle = !matches!(atributo(&a, "val"), Some("0" | "false")),
            _ => {}
        }
    });
    if !sessoes.is_empty() {
        achados.dados.push(Dado::indicio("Sessões de edição registradas (RSID)", numero(sessoes.len()), "Office, ajustes do Word"));
    }
    for (campo, valor) in [("Primeira sessão de edição (rsidRoot)", raiz), ("ID do documento no Word", documento)] {
        if let Some(valor) = valor {
            achados.dados.push(Dado::indicio(campo, valor, "Office, ajustes do Word"));
        }
    }
    if controle {
        achados.dados.push(Dado::fato("Controle de alterações", "Ligado", "Office, ajustes do Word"));
    }

    // Caminhos do computador de quem montou o documento: modelo, imagens e campos.
    for entrada in nomes.iter().filter(|n| n.ends_with(".rels")) {
        leitura.percorrer(entrada, |passo| {
            if let Passo::Abre("Relationship", a) = passo
                && atributo(&a, "TargetMode") == Some("External")
            {
                r.caminho(atributo(&a, "Target").unwrap_or_default());
            }
        });
    }
}

fn sem_fuso(data: String) -> String {
    data.strip_suffix('Z').map(str::to_owned).unwrap_or(data)
}

/// Cada `elemento` é um comentário: o texto é o dos descendentes em `textos`. `dono`
/// lê o autor e a data dos atributos dele.
fn comentarios(
    leitura: &mut Leitura,
    entrada: &str,
    elemento: &str,
    textos: &[&str],
    r: &mut Revisoes,
    mut dono: impl FnMut(&[(String, String)]) -> (Option<String>, Option<String>),
) {
    let mut atual: Option<(usize, Option<String>, Option<String>, String)> = None;
    let (mut nivel, mut em_texto) = (0usize, false);
    leitura.percorrer(entrada, |passo| match passo {
        Passo::Abre(nome, a) => {
            nivel += 1;
            if nome == elemento && atual.is_none() {
                let (autor, data) = dono(&a);
                atual = Some((nivel, autor, data, String::new()));
            }
            em_texto = textos.contains(&nome);
            // Parágrafos seguidos não podem virar uma palavra só.
            if nome == "p"
                && let Some((.., texto)) = atual.as_mut().filter(|(.., t)| !t.is_empty())
            {
                texto.push(' ');
            }
        }
        Passo::Texto(t) => {
            if let Some((.., texto)) = atual.as_mut().filter(|(.., t)| em_texto && t.len() < 8 * MAX_TRECHO) {
                texto.push_str(t);
            }
        }
        Passo::Fecha => {
            if let Some((_, autor, data, texto)) = atual.take_if(|(n, ..)| *n == nivel) {
                r.autor(autor.as_deref());
                r.datas_de_comentario.somar(data.as_deref());
                r.comentarios.somar(&texto, autor.as_deref(), data.as_deref());
            }
            nivel = nivel.saturating_sub(1);
            em_texto = false;
        }
    });
}

/// Um trecho apagado, inserido ou movido que ainda está aberto.
struct Marca {
    nivel: usize,
    apagado: bool,
    autor: Option<String>,
    data: Option<String>,
    texto: String,
}

fn corpo_do_word(leitura: &mut Leitura, entrada: &str, r: &mut Revisoes) {
    let mut caminho: Vec<String> = Vec::new();
    let mut marcas: Vec<Marca> = Vec::new();
    let (mut run_oculto, mut oculto, mut instrucao) = (false, String::new(), false);
    let mut em_texto = false;
    leitura.percorrer(entrada, |passo| match passo {
        Passo::Abre(nome, a) => {
            caminho.push(nome.to_owned());
            for (chave, valor) in &a {
                // A descrição de uma figura inserida pelo Word costuma ser o caminho dela.
                if chave == "descr" || chave == "title" {
                    r.caminho(valor);
                }
            }
            match nome {
                "ins" | "del" | "moveFrom" | "moveTo" => {
                    let autor = atributo(&a, "author").map(str::to_owned);
                    let data = atributo(&a, "date").map(str::to_owned).map(sem_fuso);
                    r.autor(autor.as_deref());
                    r.datas_de_alteracao.somar(data.as_deref());
                    let apagado = nome == "del";
                    marcas.push(Marca { nivel: caminho.len(), apagado, autor, data, texto: String::new() });
                }
                "rPrChange" | "pPrChange" | "sectPrChange" | "tblPrChange" | "trPrChange" | "tcPrChange" => {
                    r.alteracoes += 1;
                    r.autor(atributo(&a, "author"));
                    r.datas_de_alteracao.somar(atributo(&a, "date").map(str::to_owned).map(sem_fuso).as_deref());
                }
                "r" => run_oculto = false,
                // Só a formatação atual do trecho: a anterior fica dentro de rPrChange.
                "vanish" if caminho.iter().rev().skip(1).take(2).eq(["rPr", "r"]) => {
                    run_oculto = ligado(&a, "val") || a.is_empty();
                }
                _ => {}
            }
            em_texto = matches!(nome, "t" | "delText");
            instrucao = nome == "instrText";
        }
        Passo::Texto(t) => {
            if instrucao {
                r.caminho(&t.replace("\\\\", "\\"));
            }
            if !em_texto {
                return;
            }
            let apagado = caminho.last().is_some_and(|n| n == "delText");
            if let Some(marca) = marcas.last_mut().filter(|m| m.apagado == apagado) {
                marca.texto.push_str(t);
            }
            if run_oculto && !apagado && oculto.len() < 4 * MAX_TRECHO {
                oculto.push_str(t);
            }
        }
        Passo::Fecha => {
            em_texto = false;
            instrucao = false;
            if let Some(marca) = marcas.pop_if(|m| m.nivel == caminho.len()) {
                let lista = if marca.apagado { &mut r.apagados } else { &mut r.inseridos };
                // Movido não é apagado nem novo; e há marcas sem texto (linha, parágrafo).
                let movido = caminho.last().is_some_and(|n| n.starts_with("move"));
                if movido || marca.texto.trim().is_empty() {
                    r.alteracoes += 1;
                } else {
                    lista.somar(&marca.texto, marca.autor.as_deref(), marca.data.as_deref());
                }
            }
            // Runs ocultos seguidos formam um trecho só, até o fim do parágrafo.
            let fechou = caminho.pop();
            let fim_do_trecho = match fechou.as_deref() {
                Some("p") => true,
                Some("r") => !run_oculto,
                _ => false,
            };
            if fim_do_trecho {
                r.ocultos.somar(&std::mem::take(&mut oculto), None, None);
            }
        }
    });
}

/// Pessoas com a conta que o Office guardou.
fn pessoas(leitura: &mut Leitura, entrada: &str, r: &mut Revisoes) {
    let mut nome = None;
    leitura.percorrer(entrada, |passo| {
        let Passo::Abre(elemento, a) = passo else { return };
        if elemento == "person" {
            nome = atributo(&a, "author").or_else(|| atributo(&a, "displayName")).map(str::to_owned);
            r.autor(nome.as_deref());
        }
        // A conta vem no próprio `person` (Excel) ou num filho `presenceInfo` (Word).
        if let (Some(provedor), Some(conta)) = (atributo(&a, "providerId"), atributo(&a, "userId"))
            && provedor != "None"
            && r.contas.len() < MAX_ITENS
        {
            let dono = nome.clone().or_else(|| atributo(&a, "name").map(str::to_owned)).unwrap_or_default();
            r.contas.insert(format!("{dono} — {provedor}: {conta}"));
        }
    });
}

fn excel(leitura: &mut Leitura, nomes: &[String], r: &mut Revisoes) {
    leitura.percorrer("xl/workbook.xml", |passo| {
        if let Passo::Abre("sheet", a) = passo {
            let nome = atributo(&a, "name").unwrap_or_default();
            match atributo(&a, "state") {
                Some("hidden") => r.abas_ocultas.somar(nome, None, None),
                Some("veryHidden") => r.abas_ocultas.somar(&format!("{nome} (muito oculta)"), None, None),
                _ => {}
            }
        }
    });
    for entrada in partes(nomes, "xl/worksheets/sheet") {
        leitura.percorrer(entrada, |passo| {
            if let Passo::Abre(nome @ ("row" | "col"), a) = passo
                && ligado(&a, "hidden")
            {
                if nome == "row" {
                    r.linhas_ocultas += 1;
                } else {
                    r.faixas_ocultas += 1;
                }
            }
        });
    }

    // Pessoas primeiro: os comentários novos só citam o identificador delas.
    let mut quem = std::collections::HashMap::new();
    for entrada in partes(nomes, "xl/persons/person") {
        leitura.percorrer(entrada, |passo| {
            if let Passo::Abre("person", a) = passo
                && let (Some(id), Some(nome)) = (atributo(&a, "id"), atributo(&a, "displayName"))
                && quem.len() < MAX_PARTES
            {
                quem.insert(id.to_owned(), nome.to_owned());
            }
        });
        pessoas(leitura, entrada, r);
    }

    // Comentários em conversa.
    for entrada in partes(nomes, "xl/threadedcomments/threadedcomment") {
        comentarios(leitura, entrada, "threadedComment", &["text"], r, |a| {
            let autor = atributo(a, "personId").and_then(|id| quem.get(id)).cloned();
            (autor, atributo(a, "dT").map(str::to_owned))
        });
    }

    // Comentários antigos. Os em conversa se repetem aqui com autor "tc=...".
    let conversa = nomes.iter().any(|n| n.starts_with("xl/threadedcomments/"));
    for entrada in partes(nomes, "xl/comments") {
        let mut autores: Vec<String> = Vec::new();
        let mut em_autor = false;
        leitura.percorrer(entrada, |passo| match passo {
            Passo::Abre(nome, _) => {
                em_autor = nome == "author";
                if em_autor && autores.len() < MAX_PARTES {
                    autores.push(String::new());
                }
            }
            Passo::Texto(t) => {
                if let Some(autor) = autores.last_mut().filter(|_| em_autor) {
                    autor.push_str(t);
                }
            }
            Passo::Fecha => em_autor = false,
        });
        let autor_de = |a: &[(String, String)]| atributo(a, "authorId").and_then(|i| autores.get(i.parse::<usize>().ok()?));
        let repetidos = conversa && !autores.is_empty() && autores.iter().all(|a| a.starts_with("tc="));
        if !repetidos {
            comentarios(leitura, entrada, "comment", &["t"], r, |a| (autor_de(a).cloned(), None));
        }
    }
}

fn powerpoint(leitura: &mut Leitura, nomes: &[String], r: &mut Revisoes) {
    // A ordem em que os slides aparecem não é a do nome dos arquivos.
    let mut alvos = std::collections::HashMap::new();
    leitura.percorrer("ppt/_rels/presentation.xml.rels", |passo| {
        if let Passo::Abre("Relationship", a) = passo
            && let (Some(id), Some(alvo)) = (atributo(&a, "Id"), atributo(&a, "Target"))
            && alvos.len() < 10_000
        {
            alvos.insert(id.to_owned(), format!("ppt/{}", alvo.trim_start_matches("/ppt/")));
        }
    });
    let mut ordem = Vec::new();
    leitura.percorrer("ppt/presentation.xml", |passo| {
        if let Passo::Abre("sldId", a) = passo
            && let Some(alvo) = a.iter().find(|(c, _)| c.ends_with(":id")).and_then(|(_, id)| alvos.get(id))
            && ordem.len() < MAX_PARTES
        {
            ordem.push(alvo.clone());
        }
    });
    for (posicao, entrada) in ordem.iter().enumerate() {
        let (mut raiz, mut oculto) = (true, false);
        leitura.percorrer(entrada, |passo| {
            if let Passo::Abre(_, a) = passo
                && std::mem::take(&mut raiz)
            {
                oculto = matches!(atributo(&a, "show"), Some("0" | "false"));
            }
        });
        if oculto {
            r.slides_ocultos.somar(&format!("slide {}", posicao + 1), None, None);
        }
    }

    for entrada in partes(nomes, "ppt/notesslides/notesslide") {
        let (mut texto, mut em_texto, mut campo) = (String::new(), false, 0usize);
        leitura.percorrer(entrada, |passo| match passo {
            // Campos (número do slide, data) são do programa, não anotação.
            Passo::Abre(nome, _) => {
                if campo > 0 || nome == "fld" {
                    campo += 1;
                }
                em_texto = nome == "t" && campo == 0;
            }
            Passo::Texto(t) => {
                if em_texto && texto.len() < 4 * MAX_TRECHO {
                    texto.push_str(t);
                }
            }
            Passo::Fecha => {
                campo = campo.saturating_sub(1);
                em_texto = false;
            }
        });
        r.anotacoes.somar(&texto, None, None);
    }

    let mut quem = std::collections::HashMap::new();
    for entrada in ["ppt/commentAuthors.xml", "ppt/authors.xml"] {
        leitura.percorrer(entrada, |passo| {
            if let Passo::Abre("cmAuthor" | "author", a) = passo
                && let (Some(id), Some(nome)) = (atributo(&a, "id"), atributo(&a, "name"))
                && quem.len() < MAX_PARTES
            {
                quem.insert(id.to_owned(), nome.to_owned());
            }
        });
    }
    pessoas(leitura, "ppt/authors.xml", r);
    let partes_de_comentario = nomes.iter().filter(|n| n.starts_with("ppt/comments/") && n.ends_with(".xml")).take(MAX_PARTES);
    for entrada in partes_de_comentario {
        // Formato antigo: `p:text`; novo: os `a:t` do corpo.
        comentarios(leitura, entrada, "cm", &["text", "t"], r, |a| {
            let autor = atributo(a, "authorId").and_then(|id| quem.get(id)).cloned();
            (autor, atributo(a, "created").or_else(|| atributo(a, "dt")).map(str::to_owned))
        });
    }
}

fn numero(n: usize) -> Valor {
    Valor::Numero { numero: n as i64 }
}

fn publicar(r: Revisoes, achados: &mut Achados) {
    let ocultos_no_documento = [
        (r.apagados.total, "trecho apagado", "trechos apagados"),
        (r.ocultos.total, "trecho de texto oculto", "trechos de texto oculto"),
        (r.abas_ocultas.total, "aba oculta", "abas ocultas"),
        (r.slides_ocultos.total, "slide oculto", "slides ocultos"),
    ];
    let mut resumo: Option<Fixo> = None;
    for (n, um, varios) in ocultos_no_documento.into_iter().filter(|(n, ..)| *n > 0) {
        let parte = Fixo::contar(n, um, varios);
        resumo = Some(match resumo {
            Some(antes) => Fixo::compor(&[&antes, &", ", &parte]),
            None => parte,
        });
    }
    if let Some(resumo) = resumo {
        let descricao = Fixo::compor(&[
            &"O arquivo guarda ",
            &resumo,
            &". Está nos dados do laudo. É comum em documento revisado ou em planilha com tabelas de apoio: não prova que \
              alguém quis esconder, nem quem editou.",
        ]);
        achados.alertas.push(Alerta::novo("Há conteúdo guardado que não aparece na leitura normal", descricao));
    }

    let listas = [
        ("Trechos apagados que continuam no arquivo", "Trecho apagado", r.apagados),
        ("Trechos inseridos com controle de alterações", "Trecho inserido", r.inseridos),
        ("Trechos de texto oculto", "Texto oculto", r.ocultos),
        ("Comentários de revisão", "Comentário de revisão", r.comentarios),
        ("Anotações de apresentador", "Anotação de slide", r.anotacoes),
        ("Abas ocultas", "Aba oculta", r.abas_ocultas),
        ("Slides ocultos", "Slide oculto", r.slides_ocultos),
    ];
    for (total, cada, lista) in listas {
        if lista.total == 0 {
            continue;
        }
        achados.dados.push(Dado::fato(total, numero(lista.total), FONTE));
        for item in lista.itens {
            achados.dados.push(Dado::indicio(cada, item, FONTE));
        }
    }
    for (campo, n) in [
        ("Outras alterações controladas (formatação, parágrafos, texto movido)", r.alteracoes),
        ("Linhas ocultas", r.linhas_ocultas),
        ("Faixas de colunas ocultas", r.faixas_ocultas),
    ] {
        if n > 0 {
            achados.dados.push(Dado::fato(campo, numero(n), FONTE));
        }
    }
    for autor in r.autores {
        achados.dados.push(Dado::indicio("Autor de revisão ou comentário", autor, FONTE));
    }
    for conta in r.contas {
        achados.dados.push(Dado::indicio("Conta registrada no documento", conta, FONTE));
    }
    for usuario in r.usuarios {
        achados.dados.push(Dado::indicio("Nome de usuário num caminho do computador", usuario, FONTE));
    }
    for (periodo, primeira, ultima) in [
        (r.datas_de_alteracao, "Primeira alteração controlada", "Última alteração controlada"),
        (r.datas_de_comentario, "Primeiro comentário", "Último comentário"),
    ] {
        if let Some((de, ate)) = periodo.0 {
            achados.dados.push(Dado::indicio(primeira, Valor::Data { data: de }, FONTE_DATA));
            if ate != de {
                achados.dados.push(Dado::indicio(ultima, Valor::Data { data: ate }, FONTE_DATA));
            }
        }
    }
}
