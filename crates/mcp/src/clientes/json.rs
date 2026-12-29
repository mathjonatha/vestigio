//! Edição cirúrgica de JSON: só a nossa entrada muda; o resto fica byte a byte.

use std::ops::Range;

use serde_json::{Map, Value, json};

use super::Entrada;

const BOM: &[u8] = b"\xef\xbb\xbf";

/// Um membro de um objeto: onde começa o nome e onde está o valor.
struct Membro {
    nome: String,
    inicio: usize,
    valor: Range<usize>,
}

/// O texto sem BOM, depois de conferir que é JSON válido com um objeto no topo.
fn conferir<'a>(bytes: &'a [u8], mapa: &str) -> Result<&'a str, String> {
    let texto = std::str::from_utf8(bytes.strip_prefix(BOM).unwrap_or(bytes)).map_err(|_| "não é texto UTF-8")?;
    if texto.trim().is_empty() {
        return Ok(texto);
    }
    let valor: Value = serde_json::from_str(texto).map_err(|_| "não é um JSON válido (pode ter comentários)")?;
    let topo = valor.as_object().ok_or("o topo do JSON não é um objeto")?;
    match topo.get(mapa) {
        Some(Value::Object(_)) | None => Ok(texto),
        Some(_) => Err(format!("\"{mapa}\" não é um objeto")),
    }
}

fn entrada_de(valor: &Value, mapa: &str) -> Entrada {
    match valor.get(mapa).and_then(|m| m.get(super::CHAVE)) {
        Some(nossa) => Entrada::Presente { comando: nossa.get("command").and_then(Value::as_str).unwrap_or_default().to_owned() },
        None => Entrada::Ausente,
    }
}

pub(super) fn ler(bytes: &[u8], mapa: &str) -> Result<Entrada, String> {
    let texto = conferir(bytes, mapa)?;
    Ok(serde_json::from_str(texto).map_or(Entrada::Ausente, |v| entrada_de(&v, mapa)))
}

/// Para JSONC: ignora comentários e vírgulas sobrando. Serve só para olhar, nunca para gravar.
pub(super) fn ler_com_comentarios(bytes: &[u8], mapa: &str) -> Entrada {
    let texto = String::from_utf8_lossy(bytes.strip_prefix(BOM).unwrap_or(bytes));
    serde_json::from_str(&limpar(&texto)).map_or(Entrada::Ausente, |v| entrada_de(&v, mapa))
}

fn limpar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut resto = texto.chars().peekable();
    let mut em_texto = false;
    while let Some(c) = resto.next() {
        if em_texto {
            saida.push(c);
            if c == '\\' {
                saida.extend(resto.next());
            } else if c == '"' {
                em_texto = false;
            }
        } else if c == '/' && resto.peek() == Some(&'/') {
            while resto.next_if(|&c| c != '\n').is_some() {}
        } else if c == '/' && resto.peek() == Some(&'*') {
            resto.next();
            let mut anterior = ' ';
            for c in resto.by_ref() {
                if anterior == '*' && c == '/' {
                    break;
                }
                anterior = c;
            }
        } else {
            if matches!(c, '}' | ']') && saida.trim_end().ends_with(',') {
                saida.truncate(saida.trim_end().len() - 1);
            }
            em_texto = c == '"';
            saida.push(c);
        }
    }
    saida
}

fn nova_entrada(com_tipo: bool, comando: &str, argumentos: &[&str]) -> Value {
    let mut entrada = Map::new();
    if com_tipo {
        entrada.insert("type".into(), json!("stdio"));
    }
    entrada.insert("command".into(), json!(comando));
    entrada.insert("args".into(), json!(argumentos));
    Value::Object(entrada)
}

pub(super) fn trecho(mapa: &str, chave: &str, com_tipo: bool, comando: &str, argumentos: &[&str]) -> String {
    format!("{:#}", json!({ mapa: { chave: nova_entrada(com_tipo, comando, argumentos) } }))
}

/// O arquivo com a nossa entrada em `mapa.chave`.
pub(super) fn por(bytes: &[u8], mapa: &str, chave: &str, com_tipo: bool, comando: &str, argumentos: &[&str]) -> Result<Vec<u8>, String> {
    let texto = conferir(bytes, mapa)?;
    let entrada = nova_entrada(com_tipo, comando, argumentos);
    if texto.trim().is_empty() {
        return Ok(format!("{}\n", trecho(mapa, chave, com_tipo, comando, argumentos)).into_bytes());
    }
    let topo = membros(texto, texto.len() - texto.trim_start().len());
    let novo = match topo.iter().rfind(|m| m.nome == mapa) {
        Some(m) => {
            let dentro = membros(texto, m.valor.start);
            match dentro.iter().rfind(|m| m.nome == chave) {
                Some(nossa) => {
                    let atual: Value = serde_json::from_str(&texto[nossa.valor.clone()]).map_err(|e| e.to_string())?;
                    if atual == entrada {
                        return Ok(bytes.to_vec());
                    }
                    let recuo = recuo_da_linha(texto, nossa.inicio);
                    trocar(texto, nossa.valor.clone(), &formatar(&entrada, recuo, texto))
                }
                None => acrescentar(texto, m.valor.clone(), &dentro, chave, &entrada),
            }
        }
        None => {
            let inicio = texto.len() - texto.trim_start().len();
            let fim = texto.trim_end().len();
            acrescentar(texto, inicio..fim, &topo, mapa, &json!({ chave: entrada }))
        }
    };
    Ok(com_bom(bytes, novo))
}

/// O arquivo sem a nossa entrada.
pub(super) fn tirar(bytes: &[u8], mapa: &str, chave: &str) -> Result<Vec<u8>, String> {
    let mut texto = conferir(bytes, mapa)?.to_owned();
    // Repetida, a chave sairia uma por vez.
    loop {
        let topo = membros(&texto, texto.len() - texto.trim_start().len());
        let Some(m) = topo.iter().rfind(|m| m.nome == mapa) else { break };
        let dentro = membros(&texto, m.valor.start);
        let Some(i) = dentro.iter().rposition(|m| m.nome == chave) else { break };
        // Sai o membro e a vírgula que o separava do vizinho.
        let trecho = match (i.checked_sub(1), dentro.get(i + 1)) {
            (Some(anterior), _) => dentro[anterior].valor.end..dentro[i].valor.end,
            (None, Some(proximo)) => dentro[i].inicio..proximo.inicio,
            (None, None) => m.valor.start + 1..m.valor.end - 1,
        };
        texto.replace_range(trecho, "");
    }
    Ok(com_bom(bytes, texto))
}

fn com_bom(original: &[u8], texto: String) -> Vec<u8> {
    let mut saida = if original.starts_with(BOM) { BOM.to_vec() } else { Vec::new() };
    saida.extend(texto.into_bytes());
    saida
}

fn trocar(texto: &str, trecho: Range<usize>, novo: &str) -> String {
    format!("{}{novo}{}", &texto[..trecho.start], &texto[trecho.end..])
}

/// Acrescenta um membro no fim do objeto que ocupa `objeto`, no recuo dos vizinhos.
fn acrescentar(texto: &str, objeto: Range<usize>, membros: &[Membro], nome: &str, valor: &Value) -> String {
    let numa_linha = !texto.trim().contains('\n') && !membros.is_empty();
    let fora = recuo_da_linha(texto, objeto.start);
    let dentro = membros.first().map_or_else(|| format!("{fora}{}", unidade(texto)), |m| recuo_da_linha(texto, m.inicio).to_owned());
    let quebra = if texto.contains("\r\n") { "\r\n" } else { "\n" };
    let membro =
        if numa_linha { format!("{}:{valor}", json!(nome)) } else { format!("{}: {}", json!(nome), formatar(valor, &dentro, texto)) };
    match membros.last() {
        Some(ultimo) if numa_linha => trocar(texto, ultimo.valor.end..ultimo.valor.end, &format!(",{membro}")),
        Some(ultimo) => trocar(texto, ultimo.valor.end..ultimo.valor.end, &format!(",{quebra}{dentro}{membro}")),
        None => trocar(texto, objeto, &format!("{{{quebra}{dentro}{membro}{quebra}{fora}}}")),
    }
}

/// O valor com várias linhas, continuando no recuo dado.
fn formatar(valor: &Value, recuo: &str, texto: &str) -> String {
    let quebra = if texto.contains("\r\n") { "\r\n" } else { "\n" };
    let unidade = unidade(texto);
    // `{:#}` recua com dois espaços; cada par vira a unidade do arquivo.
    let linhas: Vec<String> = format!("{valor:#}")
        .lines()
        .map(|linha| {
            let sem = linha.trim_start_matches(' ');
            format!("{}{sem}", unidade.repeat((linha.len() - sem.len()) / 2))
        })
        .collect();
    linhas.join(&format!("{quebra}{recuo}"))
}

/// O recuo de um nível neste arquivo.
fn unidade(texto: &str) -> &str {
    texto.lines().map(|l| &l[..l.len() - l.trim_start_matches([' ', '\t']).len()]).find(|r| !r.is_empty()).unwrap_or("  ")
}

fn recuo_da_linha(texto: &str, posicao: usize) -> &str {
    let linha = &texto[texto[..posicao].rfind('\n').map_or(0, |i| i + 1)..];
    &linha[..linha.len() - linha.trim_start_matches([' ', '\t']).len()]
}

/// Os membros do objeto que começa em `inicio`. Só para JSON já validado.
fn membros(texto: &str, inicio: usize) -> Vec<Membro> {
    let b = texto.as_bytes();
    let mut lista = Vec::new();
    let mut i = pular_espacos(b, inicio + 1);
    while b.get(i) == Some(&b'"') {
        let fim_do_nome = fim_do_texto(b, i);
        let nome = serde_json::from_str(&texto[i..fim_do_nome]).unwrap_or_default();
        let dois_pontos = pular_espacos(b, fim_do_nome);
        let comeco = pular_espacos(b, dois_pontos + 1);
        let fim = fim_do_valor(b, comeco);
        lista.push(Membro { nome, inicio: i, valor: comeco..fim });
        i = pular_espacos(b, fim);
        if b.get(i) == Some(&b',') {
            i = pular_espacos(b, i + 1);
        }
    }
    lista
}

fn pular_espacos(b: &[u8], mut i: usize) -> usize {
    while b.get(i).is_some_and(u8::is_ascii_whitespace) {
        i += 1;
    }
    i
}

fn fim_do_texto(b: &[u8], mut i: usize) -> usize {
    i += 1;
    while i < b.len() && b[i] != b'"' {
        i += if b[i] == b'\\' { 2 } else { 1 };
    }
    i + 1
}

fn fim_do_valor(b: &[u8], mut i: usize) -> usize {
    let mut fundo = 0usize;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i = fim_do_texto(b, i);
                if fundo == 0 {
                    return i;
                }
                continue;
            }
            b'{' | b'[' => fundo += 1,
            b'}' | b']' => {
                if fundo == 0 {
                    return i;
                }
                fundo -= 1;
                if fundo == 0 {
                    return i + 1;
                }
            }
            b',' if fundo == 0 => return i,
            c if c.is_ascii_whitespace() && fundo == 0 => return i,
            _ => {}
        }
        i += 1;
    }
    i
}
