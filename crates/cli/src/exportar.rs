//! Grava o PDF, a planilha e o manifesto nos destinos pedidos.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use relatorio::{Manifesto, Relatorio, sha256};

use crate::Pedido;

pub fn exportar(pedido: &Pedido) -> Result<(), String> {
    // Confere os destinos antes de analisar: nada é sobrescrito, nem o arquivo analisado.
    let destinos = [&pedido.pdf, &pedido.xlsx, &pedido.manifesto];
    for destino in destinos.into_iter().flatten() {
        if destino.exists() {
            return Err(format!("{} já existe; escolha outro nome", destino.display()));
        }
    }
    let pasta = |p: &Path| p.parent().map(Path::to_owned);
    if let Some(manifesto) = &pedido.manifesto
        && [&pedido.pdf, &pedido.xlsx].into_iter().flatten().any(|d| pasta(d) != pasta(manifesto))
    {
        return Err("o manifesto precisa ficar na mesma pasta dos documentos".into());
    }

    let laudos = pedido.arquivos.iter().map(|a| crate::analisar(a, pedido.navegadores)).collect::<Result<Vec<_>, _>>()?;
    let relatorio = Relatorio {
        laudos: &laudos,
        quando: jiff::Zoned::now(),
        versao_app: env!("CARGO_PKG_VERSION"),
        responsavel: pedido.responsavel.as_deref(),
        caso: pedido.caso.as_deref(),
        pedido_por_ia: false,
    };
    let mut documentos = Vec::new();
    if let Some(destino) = &pedido.pdf {
        documentos.push((destino, relatorio::pdf(&relatorio).map_err(|e| e.to_string())?));
    }
    if let Some(destino) = &pedido.xlsx {
        documentos.push((destino, relatorio::xlsx(&relatorio).map_err(|e| e.to_string())?));
    }
    for (destino, bytes) in &documentos {
        gravar(destino, bytes)?;
        println!("{}  {}", sha256(bytes), destino.display());
    }
    if let Some(destino) = &pedido.manifesto {
        let nomes: Vec<(String, &[u8])> =
            documentos.iter().map(|(d, b)| (d.file_name().unwrap_or_default().to_string_lossy().into_owned(), b.as_slice())).collect();
        let saidas: Vec<(&str, &[u8])> = nomes.iter().map(|(n, b)| (n.as_str(), *b)).collect();
        let json = Manifesto::novo(&relatorio, &saidas).para_json();
        gravar(destino, json.as_bytes())?;
        println!("{}  {}", sha256(json.as_bytes()), destino.display());
    }
    Ok(())
}

fn gravar(destino: &Path, bytes: &[u8]) -> Result<(), String> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destino)
        .and_then(|mut f| f.write_all(bytes))
        .map_err(|e| format!("{} não pôde ser gravado: {e}", destino.display()))
}
