//! Preenche a ficha de comparação com os mesmos leitores dos analisadores.

use std::collections::BTreeSet;
use std::io::Read;

use lopdf::{Dictionary, Document, Object, ObjectId, Stream};

use super::pdf_documento::{Carregado, carregar, do_arquivo};
use super::{Achados, codigos, dentro_imagem, ocr, office, pdf, pdf_texto, pdf_versoes};
use crate::amostra::Amostra;
use crate::impressao::{Classe, Grade, Gravacao, Impressao, Pagina, Peca, TipoImpresso, resumo};
use crate::pacote::{Pacote, tipo_de_office};
use crate::{Dado, prazo, xml};

const MAX_ARQUIVO: u64 = 64 * 1024 * 1024;
const MAX_FIGURA: usize = 32 * 1024 * 1024;
const MAX_PAGINAS: usize = 100;
const MAX_GRAVACOES: usize = 8;
const LARGURA_DA_GRADE: usize = 256;

pub(crate) fn preencher(amostra: &Amostra, ficha: &mut Impressao) {
    if let Some(carregado) = do_arquivo(amostra) {
        ficha.tipo = TipoImpresso::Pdf;
        return pdf(carregado, ficha);
    }
    if let Ok(pacote) = Pacote::abrir(amostra) {
        let nomes: Vec<String> = pacote.nomes().map(|n| n.into_owned()).collect();
        if tipo_de_office(&nomes).is_some() {
            ficha.tipo = TipoImpresso::Documento;
            return office(pacote, &nomes, ficha);
        }
    }
    let mut bytes = Vec::new();
    if amostra.tamanho > MAX_ARQUIVO || amostra.abrir_leitura().and_then(|f| f.take(MAX_ARQUIVO).read_to_end(&mut bytes)).is_err() {
        ficha.incompleto.push("o arquivo é grande demais, ou não pôde ser lido: só os resumos foram calculados".into());
        return;
    }
    if ocr::serve(&amostra.inicio) {
        ficha.tipo = TipoImpresso::Imagem;
        ficha.declarados = declarados(&dentro_imagem::ler(&bytes));
        return imagem(&bytes, ficha);
    }
    // Texto puro: UTF-8 sem byte nulo e sem formato reconhecido.
    if infer::get(&amostra.inicio).is_none()
        && !bytes.contains(&0)
        && let Ok(texto) = String::from_utf8(bytes)
    {
        ficha.tipo = TipoImpresso::Texto;
        ficha.paginas.push(Pagina { texto, ..Default::default() });
    }
}

fn imagem(bytes: &[u8], ficha: &mut Impressao) {
    match codigos::pontos_de(bytes) {
        Some((pontos, cinza)) => {
            ficha.pontos = Some(pontos);
            let (largura, altura, _) = cinza.partes();
            ficha.dimensoes = Some((largura, altura));
            ficha.grade = Some(grade(&cinza));
        }
        None => ficha.incompleto.push("os pontos da imagem não foram lidos neste formato".into()),
    }
    match ocr::ler(bytes) {
        Ok(linhas) => ficha.paginas.push(Pagina { texto: linhas.join("\n"), ..Default::default() }),
        Err(motivo) => ficha.incompleto.push(motivo),
    }
}

fn grade(cinza: &codigos::Cinza) -> Grade {
    let (l, a, pontos) = cinza.partes();
    let largura = LARGURA_DA_GRADE.min(l);
    let altura = (largura * a / l).clamp(1, 4 * LARGURA_DA_GRADE);
    let faixa = |i: usize, n: usize, total: usize| (i * total / n)..(((i + 1) * total / n).max(i * total / n + 1)).min(total);
    let reduzidos = (0..altura * largura)
        .map(|i| {
            let (xs, ys) = (faixa(i % largura, largura, l), faixa(i / largura, altura, a));
            let n = (xs.len() * ys.len()).max(1);
            (ys.flat_map(|y| xs.clone().map(move |x| usize::from(pontos[y * l + x]))).sum::<usize>() / n) as u8
        })
        .collect();
    Grade { largura, altura, pontos: reduzidos }
}

fn dicionario<'a>(documento: &'a Document, dono: &'a Dictionary, chave: &[u8]) -> Option<&'a Dictionary> {
    dono.get_deref(chave, documento).ok().and_then(|o| o.as_dict().ok())
}

/// O resumo dos pontos de uma figura: dois arquivos que a guardam de jeitos diferentes,
/// mas sem perda, dão o mesmo.
fn figura(documento: &Document, fluxo: &Stream) -> String {
    let jpeg = fluxo.filters().is_ok_and(|f| f.last().is_some_and(|n| *n == b"DCTDecode"));
    if !jpeg && let Some((_, bytes)) = codigos::cinza_do_pdf(documento, fluxo, MAX_FIGURA as u64) {
        return resumo(&bytes);
    }
    resumo(&fluxo.content)
}

/// Os recursos da página e dos nós acima: fontes e figuras que ela pode usar.
fn recursos(documento: &Document, pagina: ObjectId) -> Option<&Dictionary> {
    let mut atual = documento.get_dictionary(pagina).ok()?;
    for _ in 0..32 {
        if let Some(recursos) = dicionario(documento, atual, b"Resources") {
            return Some(recursos);
        }
        atual = dicionario(documento, atual, b"Parent")?;
    }
    None
}

fn figuras_da_pagina(documento: &Document, pagina: ObjectId) -> Vec<String> {
    let Some(objetos) = recursos(documento, pagina).and_then(|r| dicionario(documento, r, b"XObject")) else { return Vec::new() };
    let mut figuras: Vec<String> = objetos
        .iter()
        .take(100)
        .filter_map(|(_, o)| documento.dereference(o).ok()?.1.as_stream().ok())
        .map(|fluxo| figura(documento, fluxo))
        .collect();
    figuras.sort_unstable();
    figuras
}

fn paginas(documento: &Document) -> (Vec<Pagina>, bool) {
    let (textos, mut cortado) = pdf_texto::por_pagina(documento);
    let mut textos = textos.into_iter();
    let mut paginas = Vec::new();
    for id in documento.page_iter().take(MAX_PAGINAS) {
        if prazo::esgotado() {
            cortado = true;
            break;
        }
        let desenho = documento.get_page_content_with_limit(id, MAX_FIGURA).map(|c| resumo(&c)).unwrap_or_default();
        let texto = textos.next().unwrap_or_default().join("\n");
        paginas.push(Pagina { texto, desenho, figuras: figuras_da_pagina(documento, id) });
    }
    (paginas, cortado)
}

fn pdf(carregado: &Carregado, ficha: &mut Impressao) {
    let Some(documento) = carregado.legivel() else {
        ficha.incompleto.push("o PDF não pôde ser aberto, ou exige senha: só os resumos foram calculados".into());
        return;
    };
    let (lidas, cortado) = paginas(documento);
    ficha.paginas = lidas;
    if cortado || documento.page_iter().count() > MAX_PAGINAS {
        ficha.incompleto.push("só parte das páginas foi lida".into());
    }
    partes_do_pdf(documento, &mut ficha.partes);
    let mut achados = Achados::default();
    pdf::info(documento, &mut achados);
    ficha.declarados = declarados(&achados.dados);
    let bytes = &carregado.bytes;
    let anteriores = pdf_versoes::gravacoes(bytes).into_iter().filter(|&(_, fim)| fim < bytes.len());
    let anteriores: Vec<_> = anteriores.collect();
    for &(numero, fim) in anteriores.iter().rev().take(MAX_GRAVACOES) {
        let paginas = match carregar(&bytes[..fim]) {
            Ok((versao, _)) if !prazo::esgotado() => paginas(&versao).0,
            _ => Vec::new(),
        };
        let numero = u32::try_from(numero).unwrap_or(u32::MAX);
        ficha.anteriores.push(Gravacao { numero, tamanho: fim as u64, sha256: resumo(&bytes[..fim]), paginas });
    }
}

fn partes_do_pdf(documento: &Document, partes: &mut Vec<Peca>) {
    let mut parte = |nome: String, classe, bytes: &[u8]| partes.push(Peca { nome, classe, sha256: resumo(bytes) });
    let descricao = |o: &Object| format!("{o:?}").into_bytes();
    if let Ok(info) = documento.trailer.get(b"Info").and_then(|o| documento.dereference(o)) {
        parte("Informações do documento".into(), Classe::Metadado, &descricao(info.1));
    }
    if let Ok(id) = documento.trailer.get(b"ID") {
        parte("Identificador (/ID)".into(), Classe::Metadado, &descricao(id));
    }
    if let Ok(xmp) = documento.catalog().and_then(|c| c.get_deref(b"Metadata", documento)).and_then(Object::as_stream) {
        parte("Metadados XMP".into(), Classe::Metadado, &xmp.content);
    }
    let mut vistas = BTreeSet::new();
    for objeto in documento.objects.values() {
        let dicionario_do_objeto = match objeto {
            Object::Dictionary(d) => d,
            Object::Stream(s) => &s.dict,
            _ => continue,
        };
        if let Object::Stream(fluxo) = objeto
            && fluxo.dict.get(b"Subtype").and_then(Object::as_name).is_ok_and(|n| n == b"Image")
        {
            let sha = figura(documento, fluxo);
            if vistas.insert(sha.clone()) {
                partes.push(Peca { nome: "Figura".into(), classe: Classe::Figura, sha256: sha });
            }
            continue;
        }
        // O descritor aponta o programa da fonte, que é o que a distingue.
        for chave in [b"FontFile".as_slice(), b"FontFile2", b"FontFile3"] {
            if let Ok(programa) = dicionario_do_objeto.get_deref(chave, documento).and_then(Object::as_stream) {
                let nome = dicionario_do_objeto.get(b"FontName").and_then(Object::as_name).unwrap_or(b"fonte");
                let nome = String::from_utf8_lossy(nome).into_owned();
                partes.push(Peca { nome: format!("Fonte {nome}"), classe: Classe::Fonte, sha256: resumo(&programa.content) });
            }
        }
        if dicionario_do_objeto.get(b"Type").and_then(Object::as_name).is_ok_and(|n| n == b"Annot") {
            // A posição e o texto, sem as datas e os nomes, que são de quem anotou.
            let mut anotacao = dicionario_do_objeto.clone();
            for chave in [b"M".as_slice(), b"CreationDate", b"NM", b"P", b"Popup", b"AP"] {
                anotacao.remove(chave);
            }
            let sha256 = resumo(format!("{anotacao:?}").as_bytes());
            partes.push(Peca { nome: "Anotação".into(), classe: Classe::Conteudo, sha256 });
        }
        if let Object::Stream(fluxo) = objeto
            && fluxo.dict.has_type(b"EmbeddedFile")
        {
            partes.push(Peca { nome: "Arquivo anexado".into(), classe: Classe::Anexo, sha256: resumo(&fluxo.content) });
        }
    }
}

/// Campo e valor, como o laudo os mostra.
fn declarados(dados: &[Dado]) -> Vec<(String, String)> {
    dados.iter().map(|d| (d.campo.to_string(), d.valor.to_string())).collect()
}

/// O nome de uma parte que só monta o documento.
fn de_montagem(nome: &str) -> bool {
    const PECAS: &[&str] = &["/theme/", "/slidemasters/", "/slidelayouts/", "/notesmasters/", "/printersettings/"];
    const ARQUIVOS: &[&str] = &[
        "styles.xml",
        "styleswitheffects.xml",
        "settings.xml",
        "websettings.xml",
        "fonttable.xml",
        "numbering.xml",
        "tablestyles.xml",
        "presprops.xml",
        "viewprops.xml",
        "calcchain.xml",
    ];
    let arquivo = nome.rsplit('/').next().unwrap_or(nome);
    nome == "[content_types].xml" || nome.ends_with(".rels") || PECAS.iter().any(|p| nome.contains(p)) || ARQUIVOS.contains(&arquivo)
}

fn classe_no_pacote(nome: &str) -> Classe {
    let nome = &nome.to_ascii_lowercase();
    if de_montagem(nome) {
        return Classe::Formato;
    }
    if nome.starts_with("docprops/") || nome.starts_with("docmetadata/") || nome.starts_with("customxml/") {
        Classe::Metadado
    } else if nome.contains("/media/") {
        Classe::Figura
    } else if nome.contains("/fonts/") {
        Classe::Fonte
    } else if nome.contains("/embeddings/") {
        Classe::Anexo
    } else {
        Classe::Conteudo
    }
}

fn office(mut pacote: Pacote, nomes: &[String], ficha: &mut Impressao) {
    let mut textos: Vec<(u32, String)> = Vec::new();
    let mut cortado = false;
    let mut achados = Achados::default();
    for &(entrada, campos) in office::PROPRIEDADES {
        if let Ok(Some(bytes)) = pacote.ler(entrada)
            && let Ok(elementos) = xml::ler(&bytes)
        {
            office::propriedades_de(elementos, entrada, campos, &mut achados);
        }
    }
    ficha.declarados = declarados(&achados.dados);
    for nome in nomes.iter().filter(|n| !n.ends_with('/')) {
        if prazo::esgotado() {
            cortado = true;
            break;
        }
        let Ok(Some(bytes)) = pacote.ler(nome) else {
            cortado = true;
            continue;
        };
        ficha.partes.push(Peca { nome: nome.clone(), classe: classe_no_pacote(nome), sha256: resumo(&bytes) });
        let baixo = nome.to_ascii_lowercase();
        let slide = baixo.strip_prefix("ppt/slides/slide").and_then(|r| r.strip_suffix(".xml")?.parse::<u32>().ok());
        let ordem = match baixo.as_str() {
            "word/document.xml" | "word/document2.xml" | "xl/sharedstrings.xml" => Some(0),
            _ => slide,
        };
        if let Some(ordem) = ordem {
            let paragrafos = xml::paragrafos(&bytes, 200_000).unwrap_or_default();
            let texto = paragrafos.into_iter().filter(|p| !p.trim().is_empty()).collect::<Vec<_>>().join("\n");
            textos.push((ordem, texto));
        }
    }
    textos.sort_by_key(|(ordem, _)| *ordem);
    ficha.paginas = textos.into_iter().map(|(_, texto)| Pagina { texto, ..Default::default() }).collect();
    if cortado {
        ficha.incompleto.push("parte do documento não foi lida".into());
    }
}
