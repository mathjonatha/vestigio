//! A entrada no `config.toml` do Codex, com `toml_edit` para preservar o resto.

use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, value};

use super::{CHAVE, Entrada};

const MAPA: &str = "mcp_servers";

fn documento(bytes: &[u8]) -> Result<DocumentMut, String> {
    let texto = std::str::from_utf8(bytes).map_err(|_| "não é texto UTF-8")?;
    let documento: DocumentMut = texto.parse().map_err(|_| "não é um TOML válido")?;
    match documento.get(MAPA) {
        Some(item) if !item.is_table_like() => Err(format!("\"{MAPA}\" não é uma tabela")),
        _ => Ok(documento),
    }
}

/// `toml_edit` troca `\r\n` por `\n` e tira o BOM: os dois são devolvidos como estavam.
fn texto(original: &[u8], documento: &DocumentMut) -> Vec<u8> {
    let mut saida = documento.to_string();
    if original.windows(2).any(|p| p == b"\r\n") {
        saida = saida.replace("\r\n", "\n").replace('\n', "\r\n");
    }
    if original.starts_with(b"\xef\xbb\xbf") && !saida.starts_with('\u{feff}') {
        saida.insert(0, '\u{feff}');
    }
    saida.into_bytes()
}

pub(super) fn ler(bytes: &[u8]) -> Result<Entrada, String> {
    let documento = documento(bytes)?;
    Ok(match documento.get(MAPA).and_then(|m| m.get(CHAVE)) {
        Some(nossa) => Entrada::Presente { comando: nossa.get("command").and_then(Item::as_str).unwrap_or_default().to_owned() },
        None => Entrada::Ausente,
    })
}

fn nossa_tabela(comando: &str, argumentos: &[&str]) -> Table {
    let mut tabela = Table::new();
    tabela["command"] = value(comando);
    tabela["args"] = value(argumentos.iter().copied().collect::<Array>());
    tabela
}

pub(super) fn trecho(chave: &str, comando: &str, argumentos: &[&str]) -> String {
    let mut mapa = Table::new();
    mapa.set_implicit(true);
    mapa.insert(chave, Item::Table(nossa_tabela(comando, argumentos)));
    let mut documento = DocumentMut::new();
    documento.insert(MAPA, Item::Table(mapa));
    documento.to_string()
}

pub(super) fn por(bytes: &[u8], chave: &str, comando: &str, argumentos: &[&str]) -> Result<Vec<u8>, String> {
    let mut documento = documento(bytes)?;
    let mapa = documento.entry(MAPA).or_insert_with(|| {
        let mut tabela = Table::new();
        tabela.set_implicit(true);
        Item::Table(tabela)
    });
    // `mcp_servers = { ... }` numa linha só aceita outra tabela na linha.
    if let Some(linha) = mapa.as_value_mut().and_then(|v| v.as_inline_table_mut()) {
        let nossa: InlineTable = nossa_tabela(comando, argumentos).into_inline_table();
        linha.insert(chave, nossa.into());
    } else if let Some(tabela) = mapa.as_table_mut() {
        tabela.insert(chave, Item::Table(nossa_tabela(comando, argumentos)));
    }
    Ok(texto(bytes, &documento))
}

pub(super) fn tirar(bytes: &[u8], chave: &str) -> Result<Vec<u8>, String> {
    let mut documento = documento(bytes)?;
    if let Some(mapa) = documento.get_mut(MAPA).and_then(Item::as_table_like_mut) {
        mapa.remove(chave);
    }
    Ok(texto(bytes, &documento))
}
