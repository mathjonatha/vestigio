//! Os casos guardados no app, só para leitura. A IA enxerga o laudo de um arquivo que
//! está, agora, numa pasta permitida a ela. As anotações nunca são lidas aqui.

use std::path::{Path, PathBuf};

use casos::Banco;
use serde_json::{Value, json};

use crate::{caminho, corte, resposta};

/// Tetos da listagem: cada arquivo é conferido no disco.
const MAX_CASOS: usize = 50;
const MAX_ARQUIVOS: usize = 200;
/// Caminhos conferidos no disco, contando os que já não existem.
const MAX_CONFERIDOS: usize = 2_000;

fn abrir(pasta: &Path) -> Result<Option<Banco>, String> {
    Banco::abrir_para_ler(pasta).map_err(|e| erro(&e))
}

/// Só textos fixos: a mensagem do SQLite pode repetir o que está no banco.
fn erro(erro: &casos::Erro) -> String {
    match erro {
        casos::Erro::Outro(_) => "os casos não puderam ser lidos".to_owned(),
        conhecido => conhecido.to_string(),
    }
}

/// Os casos que têm ao menos um arquivo nas pastas permitidas, e só esses arquivos.
pub(crate) fn listar(pasta: &Path, pastas: &[PathBuf]) -> Result<String, String> {
    let mut casos = Vec::new();
    let mut arquivos_vistos = 0;
    let mut conferidos = 0;
    let mut cortado = false;
    if let Some(banco) = abrir(pasta)? {
        for caso in banco.casos().map_err(|e| erro(&e))? {
            let mut arquivos = Vec::new();
            let resto = MAX_CONFERIDOS.saturating_sub(conferidos);
            for (arquivo, analisado_em) in banco.caminhos(caso.id, resto + 1).map_err(|e| erro(&e))? {
                if arquivos_vistos == MAX_ARQUIVOS || conferidos == MAX_CONFERIDOS {
                    cortado = true;
                    break;
                }
                conferidos += 1;
                if caminho::permitido(&arquivo, pastas).is_ok() {
                    arquivos_vistos += 1;
                    arquivos.push(json!({ "caminho": arquivo, "analisado_em": analisado_em }));
                }
            }
            if arquivos.is_empty() {
                continue;
            }
            if casos.len() == MAX_CASOS {
                cortado = true;
                break;
            }
            // O nome é texto de quem investiga, como as anotações: fica no app.
            casos.push(json!({ "caso": caso.id, "arquivos": arquivos }));
        }
    }
    Ok(caber(casos, cortado))
}

/// Tira casos do fim até a resposta caber no teto.
fn caber(mut casos: Vec<Value>, mut cortado: bool) -> String {
    loop {
        let mut valor = json!({ "casos": casos });
        if cortado {
            valor["cortes"] = json!("há mais casos ou arquivos do que cabe aqui; veja no app");
        }
        let texto = resposta::nao_confiavel(&valor.to_string());
        if texto.len() <= corte::TETO || casos.is_empty() {
            return texto;
        }
        casos.pop();
        cortado = true;
    }
}

/// O laudo guardado de um arquivo, como `analisar_arquivo` o entregaria, com a data dele
/// dentro. `real` é o caminho já conferido nas pastas permitidas. `Ok(None)`: não há.
pub(crate) fn ler(pasta: &Path, caso: i64, pedido: &str, real: &Path) -> Result<Option<String>, String> {
    let Some(banco) = abrir(pasta)? else { return Ok(None) };
    let procurar = |c: &str| banco.arquivo(caso, c).map_err(|e| erro(&e));
    let salvo = match procurar(pedido)? {
        Some(salvo) => Some(salvo),
        None => procurar(&real.to_string_lossy())?,
    };
    let Some(salvo) = salvo else { return Ok(None) };
    let mut laudo = salvo.laudo?;
    // O `liberado` de cada dado é o do dia da análise: se a regra mudou, ele não vale mais.
    if laudo.regras_de_saida != nucleo::REGRAS_DE_SAIDA {
        return Err("este laudo foi guardado com regras de saída antigas; analise o arquivo de novo".into());
    }
    // O laudo tem de ser do arquivo pedido, e o nome sai do caminho conferido.
    if laudo.caminho != salvo.caminho {
        return Err("o laudo guardado não é desse arquivo; analise o arquivo de novo".into());
    }
    laudo.nome = real.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let nota = format!("Guardado em {}: o arquivo pode ter mudado desde então.", salvo.analisado_em);
    corte::para_ia_com(laudo, Some(&nota)).map(Some).map_err(|_| "o laudo guardado não pôde ser preparado".to_owned())
}
