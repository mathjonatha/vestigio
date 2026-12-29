//! Lista o que há num ZIP, só pelo índice: nada é extraído nem descompactado.

use jiff::civil::DateTime;

use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::pacote::{Pacote, motivo, office_no_padrao, parece_zip};
use crate::valor::com_milhares;
use crate::{Alerta, Dado, Data, Erro, Fixo, TipoSecao, Valor};

pub(crate) struct Zip;

const MAX_EXAMINADAS: usize = 100_000;
const MAX_LISTADAS: usize = 200;
/// Compactação normal de texto fica abaixo de 20 para 1.
const RAZAO_ANORMAL: u64 = 100;
const TAMANHO_MINIMO_DA_BOMBA: u64 = 1024 * 1024;
const INDICE: &str = "Índice do ZIP";

struct Entrada {
    nome: String,
    tamanho: u64,
    compactado: u64,
    data: Option<Data>,
    cifrada: bool,
}

impl Analisador for Zip {
    fn nome(&self) -> &'static str {
        "ZIP"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("ZIP")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        if !parece_zip(&amostra.inicio) {
            return Ok(Achados::nao_se_aplica());
        }
        let mut pacote = Pacote::abrir(amostra)?;
        let mut achados = Achados::default();
        let total = pacote.zip.len();
        let mut entradas = Vec::new();
        for i in 0..total.min(MAX_EXAMINADAS) {
            match pacote.zip.by_index_raw(i) {
                Ok(e) => entradas.push(Entrada {
                    nome: String::from_utf8_lossy(e.name_raw()).into_owned(),
                    tamanho: e.size(),
                    compactado: e.compressed_size(),
                    data: e.last_modified().and_then(data),
                    cifrada: e.encrypted(),
                }),
                Err(e) => {
                    let motivo = Fixo::compor(&[&"a entrada ", &(i + 1), &" do ZIP não pôde ser lida: ", &motivo(&e)]);
                    achados.falhas.push(Erro::analise(motivo));
                    break;
                }
            }
        }
        if total > MAX_EXAMINADAS {
            let motivo = Fixo::compor(&[&"só as primeiras ", &MAX_EXAMINADAS, &" de ", &total, &" entradas foram examinadas"]);
            achados.falhas.push(Erro::analise(motivo));
        }

        alertas(&entradas, &mut achados);
        if pacote.zip.has_duplicate_names() {
            let descricao = "Programas diferentes podem extrair conteúdos diferentes deste arquivo: o que um mostra, \
                            outro não vê. Pode ser montagem proposital ou defeito do programa que gerou o arquivo.";
            achados.alertas.push(Alerta::novo("O ZIP tem entradas com o mesmo nome", descricao));
        }
        // Num documento do Office a lista é só a montagem interna; os alertas continuam valendo.
        let nomes: Vec<String> = entradas.iter().map(|e| e.nome.clone()).collect();
        if !office_no_padrao(&nomes) {
            listar(&entradas, total, &mut achados);
        }
        Ok(achados)
    }
}

/// O ZIP guarda a data local de quem o criou, sem dizer o fuso.
fn data(d: zip::DateTime) -> Option<Data> {
    let curta = |n: u8| i8::try_from(n).ok();
    let local = DateTime::new(
        i16::try_from(d.year()).ok()?,
        curta(d.month())?,
        curta(d.day())?,
        curta(d.hour())?,
        curta(d.minute())?,
        curta(d.second())?,
        0,
    )
    .ok()?;
    Some(Data { local, fuso: None })
}

fn listar(entradas: &[Entrada], total: usize, achados: &mut Achados) {
    let numero = |n: usize| Valor::Numero { numero: n as i64 };
    achados.dados.push(Dado::fato("Entradas", numero(total), INDICE));
    let soma = entradas.iter().fold(0u64, |s, e| s.saturating_add(e.tamanho));
    achados.dados.push(Dado::indicio("Tamanho declarado sem compactação", Valor::Bytes { bytes: soma }, INDICE));
    let cifradas = entradas.iter().filter(|e| e.cifrada).count();
    if cifradas > 0 {
        achados.dados.push(Dado::fato("Entradas com senha", numero(cifradas), INDICE));
    }
    for (i, e) in entradas.iter().take(MAX_LISTADAS).enumerate() {
        let data = e.data.map_or_else(|| "sem data".to_owned(), |d| d.to_string());
        let descricao = format!("{} · {} ({} compactado) · {data}", e.nome, Valor::Bytes { bytes: e.tamanho }, com_milhares(e.compactado));
        achados.dados.push(Dado::indicio(Fixo::compor(&[&"Entrada ", &(i + 1)]), descricao, INDICE));
    }
    if total > MAX_LISTADAS {
        let descricao = Fixo::compor(&[&"O laudo lista ", &MAX_LISTADAS, &" das ", &total, &" entradas."]);
        achados.alertas.push(Alerta::novo("A lista de entradas do ZIP foi cortada", descricao));
    }
}

/// Por que um nome é suspeito: ao extrair, ele pode cair fora da pasta ou enganar quem lê.
fn suspeita(nome: &str) -> Option<&'static str> {
    if nome.split(['/', '\\']).any(|parte| parte == "..") {
        Some("sai da pasta de destino")
    } else if nome.starts_with(['/', '\\']) {
        Some("caminho absoluto")
    } else if nome.as_bytes().get(1) == Some(&b':') && nome.starts_with(|c: char| c.is_ascii_alphabetic()) {
        Some("letra de unidade")
    } else if nome.contains('\\') {
        Some("barra invertida")
    } else if nome.chars().any(|c| c.is_control() || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')) {
        Some("caracteres que escondem o nome verdadeiro")
    } else {
        None
    }
}

fn alertas(entradas: &[Entrada], achados: &mut Achados) {
    let suspeitos: Vec<_> = entradas.iter().filter_map(|e| Some((e, suspeita(&e.nome)?))).collect();
    if !suspeitos.is_empty() {
        let exemplos: Vec<_> = suspeitos.iter().take(5).map(|(e, motivo)| format!("{} ({motivo})", e.nome)).collect();
        let descricao = Fixo::compor(&[&suspeitos.len(), &" entrada(s) com nome que engana ou que sairia da pasta ao extrair."]);
        let alerta = Alerta::novo("O ZIP tem nomes suspeitos", descricao);
        achados.alertas.push(alerta.com_detalhe(exemplos.join("; ")));
    }

    let anormal = |e: &&Entrada| e.tamanho >= TAMANHO_MINIMO_DA_BOMBA && e.tamanho / e.compactado.max(1) >= RAZAO_ANORMAL;
    if let Some(pior) = entradas.iter().filter(anormal).max_by_key(|e| e.tamanho) {
        let descricao = Fixo::compor(&[
            &"Uma entrada declara ",
            &pior.tamanho,
            &" bytes a partir de ",
            &pior.compactado,
            &" bytes. Extraído, o conteúdo pode ocupar espaço demais e travar o computador: cuidado ao extrair.",
        ]);
        achados.alertas.push(Alerta::novo("Compactação anormal", descricao).com_detalhe(pior.nome.clone()));
    }
}

#[cfg(test)]
mod testes {
    use super::suspeita;

    #[test]
    fn reconhece_nomes_suspeitos() {
        for (nome, esperado) in [
            ("pasta/arquivo..txt", None),
            ("pasta/../../fora", Some("sai da pasta de destino")),
            (r"..\fora", Some("sai da pasta de destino")),
            ("/etc/passwd", Some("caminho absoluto")),
            ("C:/Windows/a.dll", Some("letra de unidade")),
            (r"pasta\arquivo", Some("barra invertida")),
            ("fatura\u{202E}fdp.exe", Some("caracteres que escondem o nome verdadeiro")),
        ] {
            assert_eq!(suspeita(nome), esperado, "{nome}");
        }
    }
}
