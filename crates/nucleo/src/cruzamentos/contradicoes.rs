//! Regras que apontam o que não combina entre os dados do laudo. Cada uma é uma função
//! pequena sobre o laudo, testável sem arquivo, e cada achado diz a explicação inocente
//! mais comum.

use jiff::civil::{Date, date};

use super::instante::{antes, faixa};
use crate::{Contradicao, Dado, Data, Fixo, Forca, Laudo, TipoSecao, Valor};

const MAX_CONTRADICOES: usize = 30;
/// Diferença que um relógio um pouco adiantado explica.
const FOLGA: i64 = 5 * 60;
const DIA: i64 = 24 * 3600;

const INFO: &str = "PDF, dicionário Info";
const XMP: &str = "PDF, pacote XMP";

const REGRAS: &[fn(&Laudo) -> Vec<Contradicao>] = &[
    modificado_antes_de_criado,
    info_difere_do_xmp,
    criado_depois_do_download,
    disco_anterior_ao_conteudo,
    assinatura_antes_da_criacao,
    programa_mais_novo_que_a_data,
    fuso_contra_gps,
    gps_contra_captura,
    data_no_nome,
    sem_tempo_de_edicao,
];

pub(super) fn procurar(laudo: &Laudo) -> Vec<Contradicao> {
    let mut achadas: Vec<_> = REGRAS.iter().flat_map(|regra| regra(laudo)).collect();
    // As mais fortes primeiro; entre iguais, a ordem das regras.
    achadas.sort_by_key(|c| std::cmp::Reverse(c.forca));
    achadas.truncate(MAX_CONTRADICOES);
    achadas
}

// Acesso ao laudo.

/// Os dados de metadados, com o grupo de quem leu.
fn metadados(laudo: &Laudo) -> impl Iterator<Item = (&str, &Dado)> {
    laudo
        .secoes
        .iter()
        .filter(|s| s.tipo == TipoSecao::Metadados)
        .flat_map(|s| s.dados.iter().map(move |d| (s.grupo.as_deref().unwrap_or_default(), d)))
}

/// Datas declaradas dentro do arquivo num dos campos pedidos.
fn datas<'a>(laudo: &'a Laudo, campos: &'a [&str]) -> impl Iterator<Item = (&'a str, &'a Dado, Data)> {
    metadados(laudo).filter_map(move |(grupo, dado)| match dado.valor {
        Valor::Data { data } if campos.contains(&&*dado.campo) => Some((grupo, dado, data)),
        _ => None,
    })
}

const CRIACAO: &[&str] = &["Data de criação", "Capturado em"];
const MODIFICACAO: &[&str] = &["Data de modificação"];

/// A anotação de onde a data saiu. Um arquivo pode ter várias, escritas por relógios
/// diferentes (no DOC antigo, uma em hora universal e outra local; no PDF, Info e XMP):
/// só datas da mesma anotação se comparam.
fn origem<'a>(grupo: &'a str, dado: &'a Dado) -> (&'a str, &'a str) {
    let anotacao = match grupo {
        "PDF" => &dado.fonte,
        "ExifTool" => match dado.fonte.strip_prefix("ExifTool, grupo ").and_then(|f| f.split(',').next()) {
            // Os dois blocos do EXIF são escritos pelo mesmo aparelho.
            Some("IFD0" | "ExifIFD") => "EXIF",
            Some(outro) => outro,
            None => "",
        },
        _ => "",
    };
    (grupo, anotacao)
}

/// A criação mais antiga declarada no arquivo.
fn criacao(laudo: &Laudo) -> Option<(&Dado, Data)> {
    datas(laudo, CRIACAO).map(|(_, dado, data)| (dado, data)).min_by_key(|(_, data)| faixa(*data))
}

fn contradicao(regra: &'static str, forca: Forca, titulo: impl Into<Fixo>, explicacao: &'static str, evidencias: &[&Dado]) -> Contradicao {
    Contradicao {
        regra: regra.into(),
        titulo: titulo.into(),
        explicacao: explicacao.into(),
        forca,
        evidencias: evidencias.iter().map(|&d| d.clone()).collect(),
    }
}

// Regras.

fn modificado_antes_de_criado(laudo: &Laudo) -> Vec<Contradicao> {
    let mut achadas = Vec::new();
    let mut vistas = Vec::new();
    for (grupo, criado, quando) in datas(laudo, CRIACAO) {
        let chave = origem(grupo, criado);
        // No DOC antigo, o bloco `MS-DOC` guarda a criação num relógio e a modificação em
        // outro, horas à parte: em arquivos comuns a regra disparava sempre.
        if chave.1 == "MS-DOC" {
            continue;
        }
        let anterior = datas(laudo, MODIFICACAO).find(|(g, d, data)| origem(g, d) == chave && antes(*data, quando, FOLGA, true));
        if let Some((_, modificado, _)) = anterior.filter(|_| !vistas.contains(&chave)) {
            vistas.push(chave);
            achadas.push(contradicao(
                "modificado_antes_de_criado",
                Forca::Media,
                "A modificação é anterior à criação",
                "Relógio errado no computador ou no aparelho, ou um programa que copiou a data de criação de um modelo.",
                &[criado, modificado],
            ));
        }
    }
    achadas
}

fn info_difere_do_xmp(laudo: &Laudo) -> Vec<Contradicao> {
    let de =
        |fonte: &'static str, campo: &'static str| metadados(laudo).map(|(_, d)| d).filter(move |d| d.fonte == fonte && d.campo == campo);
    ["Autor", "Título", "Data de criação", "Data de modificação", "Produtor", "Programa de origem"]
        .into_iter()
        .filter_map(|campo| {
            let (info, xmp) = (de(INFO, campo).next()?, de(XMP, campo).collect::<Vec<_>>());
            let primeiro = *xmp.first()?;
            if combinam(&info.valor, &xmp) {
                return None;
            }
            let forca = if campo.starts_with("Data") || campo == "Autor" { Forca::Media } else { Forca::Fraca };
            Some(contradicao(
                "info_difere_do_xmp",
                forca,
                Fixo::compor(&[&campo, &": as duas anotações do PDF não dizem o mesmo"]),
                "Um programa atualizou só uma das duas ao salvar, o que é comum em editores de PDF.",
                &[info, primeiro],
            ))
        })
        .collect()
}

/// Há no XMP algo que diz o mesmo que o Info. Listas (vários autores) viram um texto só no
/// Info, então basta um lado conter o outro.
fn combinam(info: &Valor, xmp: &[&Dado]) -> bool {
    let simples = |v: &Valor| v.to_string().chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    match info {
        Valor::Data { data } => xmp.iter().any(|d| match d.valor {
            Valor::Data { data: outra } => !antes(*data, outra, FOLGA, true) && !antes(outra, *data, FOLGA, true),
            _ => true,
        }),
        _ => {
            let info = simples(info);
            let todos = xmp.iter().map(|d| simples(&d.valor)).collect::<Vec<_>>();
            info.is_empty() || todos.iter().any(|x| x.is_empty() || info.contains(x.as_str()) || x.contains(info.as_str()))
        }
    }
}

fn criado_depois_do_download(laudo: &Laudo) -> Vec<Contradicao> {
    let Some(secao) = laudo.secoes.iter().find(|s| s.tipo == TipoSecao::Origem) else { return Vec::new() };
    // Só vale o download do próprio caminho: por nome e tamanho pode ser outro arquivo.
    let fortes: Vec<&str> = secao
        .dados
        .iter()
        .filter(|d| d.campo.starts_with("Download ") && d.campo.ends_with(": correspondência") && d.valor.to_string().contains("forte"))
        .filter_map(|d| d.campo.split_once(':').map(|(numero, _)| numero))
        .collect();
    let inicio = secao.dados.iter().find_map(|d| match d.valor {
        Valor::Data { data } if fortes.iter().any(|n| *d.campo == format!("{n}: início")) => Some((d, data)),
        _ => None,
    });
    let (Some((baixado, quando)), Some((criado, data))) = (inicio, criacao(laudo)) else { return Vec::new() };
    if !antes(quando, data, FOLGA, false) {
        return Vec::new();
    }
    vec![contradicao(
        "criado_depois_do_download",
        Forca::Media,
        "A criação declarada é posterior ao download",
        "O relógio do servidor ou do programa que gerou o arquivo está adiantado, ou o arquivo foi gravado de novo \
         no mesmo lugar depois de baixado.",
        &[baixado, criado],
    )]
}

fn disco_anterior_ao_conteudo(laudo: &Laudo) -> Vec<Contradicao> {
    let disco = laudo.secoes.iter().filter(|s| s.tipo == TipoSecao::Sistema).flat_map(|s| &s.dados).find_map(|d| match d.valor {
        Valor::Data { data } if d.campo == "Modificado em" => Some((d, data)),
        _ => None,
    });
    let (Some((no_disco, gravado)), Some((criado, data))) = (disco, criacao(laudo)) else { return Vec::new() };
    if !antes(gravado, data, FOLGA, false) {
        return Vec::new();
    }
    vec![contradicao(
        "disco_anterior_ao_conteudo",
        Forca::Fraca,
        "O arquivo no disco é mais velho que o conteúdo",
        "Arquivos extraídos de compactados ou copiados de outro aparelho levam a data de lá, e relógios erram.",
        &[no_disco, criado],
    )]
}

fn assinatura_antes_da_criacao(laudo: &Laudo) -> Vec<Contradicao> {
    let assinaturas = metadados(laudo).filter_map(|(_, d)| match d.valor {
        Valor::Data { data } if d.campo.starts_with("Assinatura ") && d.campo.ends_with(": data") => Some((d, data)),
        _ => None,
    });
    let Some((criado, data)) = criacao(laudo) else { return Vec::new() };
    assinaturas
        .filter(|(_, assinado)| antes(*assinado, data, FOLGA, false))
        .take(1)
        .map(|(assinatura, _)| {
            contradicao(
                "assinatura_antes_da_criacao",
                Forca::Media,
                "A assinatura é anterior à criação do documento",
                "Relógio errado em quem assinou ou em quem gerou o documento.",
                &[assinatura, criado],
            )
        })
        .collect()
}

/// Programas que se identificam pela versão no texto, com a data de lançamento.
const LANCAMENTOS: &[(&str, Date)] = &[
    ("Word 2013", date(2013, 1, 29)),
    ("Word 2016", date(2015, 9, 22)),
    ("Word 2019", date(2018, 9, 24)),
    ("Word LTSC", date(2021, 10, 5)),
    ("for Microsoft 365", date(2020, 4, 21)),
    ("para Microsoft 365", date(2020, 4, 21)),
    ("macOS Version 11", date(2020, 11, 12)),
    ("macOS Version 12", date(2021, 10, 25)),
    ("macOS Version 13", date(2022, 10, 24)),
    ("macOS Version 14", date(2023, 9, 26)),
    ("macOS Version 15", date(2024, 9, 16)),
    ("LibreOffice 7.0", date(2020, 8, 5)),
    ("LibreOffice 7.6", date(2023, 8, 21)),
    ("LibreOffice 24.2", date(2024, 1, 31)),
    ("LibreOffice 24.8", date(2024, 8, 22)),
    ("LibreOffice 25.2", date(2025, 2, 6)),
    ("pdfTeX-1.40.25", date(2023, 3, 1)),
    ("pdfTeX-1.40.26", date(2024, 3, 1)),
];
/// Versões de teste circulam antes do lançamento.
const ANTECEDENCIA: i64 = 180 * DIA;

fn programa_mais_novo_que_a_data(laudo: &Laudo) -> Vec<Contradicao> {
    // Quem escreveu o programa por último pode ter sido a última gravação: vale a data
    // declarada mais recente.
    let ultima = datas(laudo, &["Data de criação", "Data de modificação", "Capturado em"])
        .map(|(_, d, data)| (d, data))
        .max_by_key(|(_, data)| faixa(*data));
    let Some((declarado, quando)) = ultima else { return Vec::new() };
    metadados(laudo)
        .filter(|(_, d)| matches!(&*d.campo, "Produtor" | "Programa" | "Programa de origem"))
        .find_map(|(_, dado)| {
            let texto = dado.valor.to_string();
            let (_, lancamento) = LANCAMENTOS.iter().find(|(nome, _)| texto.contains(nome))?;
            let lancado = Data { local: lancamento.at(0, 0, 0, 0), fuso: None };
            antes(quando, lancado, ANTECEDENCIA, false).then(|| {
                contradicao(
                    "programa_mais_novo_que_a_data",
                    Forca::Media,
                    "O programa citado é mais novo que a data do documento",
                    "O documento pode ter sido aberto e salvo de novo por um programa novo sem atualizar as datas.",
                    &[dado, declarado],
                )
            })
        })
        .into_iter()
        .collect()
}

/// Horas entre o fuso anotado e o esperado pela longitude. Fusos políticos e horário de
/// verão explicam até três.
const DESVIO_DE_FUSO: f64 = 3.5;

fn fuso_contra_gps(laudo: &Laudo) -> Vec<Contradicao> {
    let posicao = metadados(laudo).find(|(_, d)| d.campo == "Localização (GPS)");
    let longitude = posicao.and_then(|(_, d)| d.valor.to_string().split(',').nth(1)?.trim().parse::<f64>().ok().map(|l| (d, l)));
    let captura = datas(laudo, &["Capturado em"]).find_map(|(_, d, data)| Some((d, data.fuso?)));
    let (Some((gps, longitude)), Some((capturado, fuso))) = (longitude, captura) else { return Vec::new() };
    let horas = f64::from(fuso.seconds()) / 3600.0;
    let diferenca = (horas - longitude / 15.0).rem_euclid(24.0);
    if diferenca.min(24.0 - diferenca) <= DESVIO_DE_FUSO {
        return Vec::new();
    }
    vec![contradicao(
        "fuso_contra_gps",
        Forca::Media,
        "O fuso da captura não combina com o lugar do GPS",
        "A câmera ficou no fuso de casa numa viagem, ou alguém ajustou o relógio à mão.",
        &[capturado, gps],
    )]
}

fn gps_contra_captura(laudo: &Laudo) -> Vec<Contradicao> {
    let gps = datas(laudo, &["Data do GPS"]).next();
    let captura = datas(laudo, &["Capturado em"]).next();
    let (Some((_, satelite, do_gps)), Some((_, capturado, quando))) = (gps, captura) else { return Vec::new() };
    // O GPS pode guardar a posição de minutos atrás.
    let margem = 2 * 3600;
    if !antes(do_gps, quando, margem, false) && !antes(quando, do_gps, margem, false) {
        return Vec::new();
    }
    vec![contradicao(
        "gps_contra_captura",
        Forca::Media,
        "A hora do GPS não combina com a da captura",
        "O relógio da câmera está errado, ou o aparelho usou uma posição guardada de antes.",
        &[capturado, satelite],
    )]
}

/// A data em nomes que câmeras e capturas de tela dão. Os do WhatsApp ficam de fora: lá a
/// data é a do envio.
fn data_do_nome(nome: &str) -> Option<Date> {
    let resto =
        ["IMG_", "VID_", "PXL_", "Screenshot_", "Screenshot ", "Captura de tela "].iter().find_map(|prefixo| nome.strip_prefix(prefixo))?;
    let algarismos: String = resto.chars().filter(|&c| c != '-').take(8).collect();
    let numero = |de: usize, ate: usize| algarismos.get(de..ate)?.parse::<i16>().ok();
    let (ano, mes, dia) = (numero(0, 4)?, numero(4, 6)?, numero(6, 8)?);
    Date::new(ano, i8::try_from(mes).ok()?, i8::try_from(dia).ok()?).ok().filter(|d| d.year() >= 2000)
}

fn data_no_nome(laudo: &Laudo) -> Vec<Contradicao> {
    let (Some(do_nome), Some((criado, data))) = (data_do_nome(&laudo.nome), criacao(laudo)) else { return Vec::new() };
    let dias = data.local.date().since(do_nome).map_or(0, |s| s.get_days().abs());
    if dias <= 2 {
        return Vec::new();
    }
    let data = do_nome.strftime("%d/%m/%Y").to_string();
    let nome = Dado::indicio("Data no nome do arquivo", data, "Nome do arquivo").liberar();
    vec![contradicao(
        "data_no_nome",
        Forca::Fraca,
        "A data no nome do arquivo não é a de dentro",
        "O arquivo foi renomeado, editado depois, ou o aparelho estava com a data errada.",
        &[&nome, criado],
    )]
}

fn sem_tempo_de_edicao(laudo: &Laudo) -> Vec<Contradicao> {
    let numero = |campo: &str| {
        metadados(laudo).find_map(|(grupo, d)| match d.valor {
            Valor::Numero { numero } if grupo == "Office" && d.campo == campo => Some((d, numero)),
            _ => None,
        })
    };
    match (numero("Tempo de edição (minutos)"), numero("Palavras")) {
        (Some((tempo, 0)), Some((palavras, n))) if n >= 2000 => vec![contradicao(
            "sem_tempo_de_edicao",
            Forca::Fraca,
            "Muito texto e nenhum tempo de edição",
            "O documento foi gerado por um sistema, convertido de outro formato ou teve o texto colado de uma vez \
             (vários programas não contam o tempo).",
            &[tempo, palavras],
        )],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod testes;
