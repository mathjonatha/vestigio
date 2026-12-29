//! Firefox: anotações `downloads/*` sobre os endereços de `moz_places`.

use std::collections::BTreeMap;

use rusqlite::Connection;
use serde_json::Value;

use super::{Download, data_de_microssegundos, exigir_tabelas};

pub(super) fn ler(conexao: &Connection, max: usize) -> rusqlite::Result<Vec<Download>> {
    exigir_tabelas(conexao, &["moz_places", "moz_annos", "moz_anno_attributes"])?;
    let mut consulta = conexao.prepare(
        "SELECT p.id, p.url, n.name, a.content, a.dateAdded \
         FROM moz_annos a \
         JOIN moz_anno_attributes n ON n.id = a.anno_attribute_id \
         JOIN moz_places p ON p.id = a.place_id \
         WHERE n.name IN ('downloads/destinationFileURI', 'downloads/metaData')",
    )?;
    let linhas = consulta.query_map([], |l| {
        Ok((l.get::<_, i64>(0)?, l.get::<_, String>(1)?, l.get::<_, String>(2)?, l.get::<_, String>(3)?, l.get::<_, Option<i64>>(4)?))
    })?;

    // Destino e detalhes são anotações separadas do mesmo endereço.
    let mut por_endereco: BTreeMap<i64, Download> = BTreeMap::new();
    for linha in linhas.take(max) {
        let (id, url, nome, conteudo, adicionado) = linha?;
        let download = por_endereco.entry(id).or_insert_with(|| Download {
            destino: String::new(),
            tamanho: None,
            enderecos: vec![url],
            pagina: None,
            inicio: None,
            fim: None,
        });
        if nome == "downloads/destinationFileURI" {
            download.destino = caminho_da_uri(&conteudo).unwrap_or_default();
            download.inicio = adicionado.and_then(data_de_microssegundos);
        } else if let Ok(detalhes) = serde_json::from_str::<Value>(&conteudo) {
            download.tamanho = detalhes.get("fileSize").and_then(Value::as_u64);
            download.fim = detalhes.get("endTime").and_then(Value::as_i64).and_then(|ms| data_de_microssegundos(ms.checked_mul(1000)?));
        }
    }
    Ok(por_endereco.into_values().filter(|d| !d.destino.is_empty()).collect())
}

/// `file:///C:/pasta/nome%20com%20espa%C3%A7o` para um caminho do Windows.
fn caminho_da_uri(uri: &str) -> Option<String> {
    let resto = uri.strip_prefix("file:///")?;
    let mut bytes = Vec::with_capacity(resto.len());
    let mut i = 0;
    while i < resto.len() {
        let codificado = resto.as_bytes()[i..].strip_prefix(b"%").and_then(|r| r.first_chunk::<2>());
        match codificado.and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()) {
            Some(byte) => {
                bytes.push(byte);
                i += 3;
            }
            None => {
                bytes.push(resto.as_bytes()[i]);
                i += 1;
            }
        }
    }
    Some(String::from_utf8_lossy(&bytes).replace('/', "\\"))
}

#[cfg(test)]
mod testes {
    use super::caminho_da_uri;

    #[test]
    fn decodifica_o_destino() {
        let caminho = caminho_da_uri("file:///C:/Baixados/prova%20de%20ci%C3%AAncias%25.pdf");
        assert_eq!(caminho.as_deref(), Some(r"C:\Baixados\prova de ciências%.pdf"));
        assert_eq!(caminho_da_uri("https://exemplo.invalid/a"), None);
    }
}
