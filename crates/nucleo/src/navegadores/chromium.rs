//! Chrome, Edge, Brave e Opera: tabelas `downloads` e `downloads_url_chains`.

use rusqlite::{Connection, Row};

use super::{Download, data_de_microssegundos, exigir_tabelas};

/// Entre 1601, a origem das datas do Chromium, e 1970.
const ATE_1970: i64 = 11_644_473_600_000_000;

pub(super) fn ler(conexao: &Connection, max: usize) -> rusqlite::Result<Vec<Download>> {
    exigir_tabelas(conexao, &["downloads", "downloads_url_chains"])?;
    let mut consulta = conexao.prepare(
        "SELECT id, target_path, total_bytes, start_time, end_time, tab_url, referrer \
         FROM downloads ORDER BY id DESC",
    )?;
    let mut enderecos = conexao.prepare("SELECT url FROM downloads_url_chains WHERE id = ?1 ORDER BY chain_index")?;
    let linhas = consulta.query_map([], |linha| {
        let id: i64 = linha.get(0)?;
        let texto = |i| Ok::<_, rusqlite::Error>(linha.get::<_, Option<String>>(i)?.filter(|t| !t.is_empty()));
        Ok((
            id,
            Download {
                destino: texto(1)?.unwrap_or_default(),
                tamanho: linha.get::<_, i64>(2).ok().and_then(|t| u64::try_from(t).ok()),
                enderecos: Vec::new(),
                pagina: texto(5)?.or(texto(6)?),
                inicio: data(linha, 3)?,
                fim: data(linha, 4)?,
            },
        ))
    })?;
    let mut downloads = Vec::new();
    for linha in linhas.take(max) {
        let (id, mut download) = linha?;
        download.enderecos = enderecos.query_map([id], |l| l.get(0))?.take(100).collect::<Result<_, _>>()?;
        downloads.push(download);
    }
    Ok(downloads)
}

/// Zero significa que o navegador não anotou a data.
fn data(linha: &Row, coluna: usize) -> rusqlite::Result<Option<crate::Data>> {
    let micros: i64 = linha.get::<_, Option<i64>>(coluna)?.unwrap_or(0);
    Ok((micros > 0).then(|| micros.checked_sub(ATE_1970)).flatten().and_then(data_de_microssegundos))
}
