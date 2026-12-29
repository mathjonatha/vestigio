//! Credenciais de conteúdo (C2PA): quem assinou, com que programa, o que declarou ter
//! feito e se a assinatura confere com o conteúdo. Nada é buscado na rede.

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use c2pa::{Context, Reader};
use lopdf::{Dictionary, Document, Object};
use serde_json::{Value, json};

use super::{Achados, Analisador, pdf_documento};
use crate::amostra::Amostra;
use crate::{Alerta, CampoBruto, Dado, Erro, TipoSecao, Valor, datas, formatos};

pub(crate) struct C2pa;

const FONTE: &str = "Manifesto C2PA";
/// Rótulo que toda caixa de credenciais tem, e a propriedade XMP que aponta para uma
/// guardada num servidor.
const MARCA: &[u8] = b"c2pa";
const MARCA_REMOTA: &[u8] = b"dcterms:provenance";
const CONFERENCIA: &str = "Conferência da assinatura C2PA";

impl Analisador for C2pa {
    fn nome(&self) -> &'static str {
        "C2PA"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("C2PA")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        if pdf_documento::cabecalho(&amostra.inicio).is_some() {
            return em_pdf(amostra);
        }
        let Some(formato) = formato(&amostra.inicio) else { return Ok(Achados::nao_se_aplica()) };
        let leitura = |_: io::Error| Erro::analise("o arquivo não pôde ser lido");
        // Sem marca de credenciais, a biblioteca nem é chamada: há arquivos montados que a
        // prendem por minutos sem terem credencial nenhuma.
        let credenciais = contem(&amostra.caminho, MARCA).map_err(leitura)?;
        if !credenciais && !contem(&amostra.caminho, MARCA_REMOTA).map_err(leitura)? {
            return Ok(Achados::default());
        }
        let caminho = amostra.caminho.clone();
        let resultado = com_prazo(prazo(amostra.tamanho), move || ler(&caminho, formato));
        concluir(resultado, credenciais)
    }
}

/// Traduz o que a biblioteca respondeu. `credenciais`: o arquivo tem sinais delas.
fn concluir(resultado: Option<Result<Option<Value>, Box<c2pa::Error>>>, credenciais: bool) -> Result<Achados, Erro> {
    let Some(resultado) = resultado else {
        return Err(Erro::analise("a conferência das credenciais C2PA passou do tempo limite"));
    };
    match resultado.map_err(|e| *e) {
        Ok(Some(relatorio)) => Ok(mapear(&relatorio)),
        Ok(None) => Ok(Achados::default()),
        Err(c2pa::Error::JumbfNotFound | c2pa::Error::JumbfBoxNotFound) => Ok(Achados::default()),
        Err(c2pa::Error::RemoteManifestUrl(endereco)) => Ok(remoto(&endereco)),
        // Um arquivo quebrado sem credenciais não é problema deste leitor.
        Err(_) if credenciais => {
            Err(Erro::analise("o arquivo tem sinais de credenciais C2PA, mas elas estão quebradas e não puderam ser conferidas"))
        }
        Err(_) => Ok(Achados::default()),
    }
}

/// Manifesto maior que isto não é lido.
const MAX_MANIFESTO: usize = 16 * 1024 * 1024;

/// Num PDF o manifesto é um anexo. Quem abre o documento é o leitor do app, com os seus
/// tetos; a biblioteca só recebe o manifesto e os bytes, para conferir.
fn em_pdf(amostra: &Amostra) -> Result<Achados, Erro> {
    // PDF de dentro de outro arquivo não tem cópia em disco; o leitor de PDF acusa.
    if amostra.metadados.is_none() {
        return Ok(Achados::nao_se_aplica());
    }
    let Some(documento) = pdf_documento::do_arquivo(amostra).and_then(pdf_documento::Carregado::legivel) else {
        return Ok(Achados::default());
    };
    let Some(anexo) = anexo_do_manifesto(documento) else { return Ok(Achados::default()) };
    let Some(manifesto) = conteudo_do_anexo(documento, anexo) else {
        return Err(Erro::analise("o PDF anuncia credenciais C2PA, mas o manifesto não pôde ser lido"));
    };
    let caminho = amostra.caminho.clone();
    let resultado = com_prazo(prazo(amostra.tamanho), move || {
        let arquivo = BufReader::new(File::open(&caminho).map_err(c2pa::Error::IoError)?);
        let leitor = Reader::from_context(contexto()?).with_manifest_data_and_stream(&manifesto, "application/pdf", arquivo)?;
        Ok(serde_json::from_str(&leitor.json()).ok())
    });
    concluir(resultado, true)
}

/// O anexo é mesmo um manifesto: uma caixa JUMBF de C2PA. O rótulo sozinho qualquer um põe.
pub(super) fn e_manifesto(bytes: &[u8]) -> bool {
    bytes.get(4..8) == Some(b"jumb") && bytes[..bytes.len().min(64)].windows(4).any(|j| j == b"c2pa")
}

/// A especificação de arquivo marcada como manifesto; havendo várias, a gravada por último.
fn anexo_do_manifesto(documento: &Document) -> Option<&Dictionary> {
    let e_o_manifesto = |d: &&Dictionary| d.get(b"AFRelationship").and_then(Object::as_name).is_ok_and(|n| n == b"C2PA_Manifest");
    documento
        .objects
        .values()
        .rev()
        .filter_map(|o| o.as_dict().ok())
        .find_map(|d| std::iter::once(d).chain(d.iter().filter_map(|(_, v)| v.as_dict().ok())).find(e_o_manifesto))
}

pub(super) fn conteudo_do_anexo(documento: &Document, especificacao: &Dictionary) -> Option<Vec<u8>> {
    let ef = documento.dereference(especificacao.get(b"EF").ok()?).ok()?.1.as_dict().ok()?;
    let referencia = ef.get(b"F").or_else(|_| ef.get(b"UF")).ok()?;
    let fluxo = documento.dereference(referencia).ok()?.1.as_stream().ok()?;
    if fluxo.dict.has(b"Filter") {
        fluxo.get_plain_content_with_limit(MAX_MANIFESTO).ok()
    } else {
        (fluxo.content.len() <= MAX_MANIFESTO).then(|| fluxo.content.clone())
    }
}

/// A busca de manifesto remoto e de revogação fica desligada, além de o app não compilar
/// nenhum cliente de rede.
fn contexto() -> Result<Context, Box<c2pa::Error>> {
    let opcoes = json!({ "verify": { "remote_manifest_fetch": false, "ocsp_fetch": false } });
    Context::new().with_settings(opcoes).map_err(Box::new)
}

/// O relatório do leitor de C2PA; `None` quando ele não pôde ser interpretado.
fn ler(caminho: &Path, formato: &str) -> Result<Option<Value>, Box<c2pa::Error>> {
    let arquivo = BufReader::new(File::open(caminho).map_err(c2pa::Error::IoError)?);
    let leitor = Reader::from_context(contexto()?).with_stream(formato, arquivo)?;
    Ok(serde_json::from_str(&leitor.json()).ok())
}

/// Conferir inclui passar o hash no arquivo todo, então o prazo cresce com ele.
fn prazo(tamanho: u64) -> Duration {
    Duration::from_secs((tamanho / (100 * 1024 * 1024)).saturating_mul(20).saturating_add(20).min(300))
}

/// Roda em outra thread e desiste depois do prazo. A thread abandonada morre com o
/// processo de análise, que termina logo depois. `None` também cobre um panic nela.
fn com_prazo<T: Send + 'static>(limite: Duration, trabalho: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (envio, chegada) = mpsc::channel();
    std::thread::spawn(move || {
        // Se ninguém mais espera, o resultado é descartado.
        let _ = envio.send(trabalho());
    });
    chegada.recv_timeout(limite).ok()
}

/// Os formatos de mídia em que o app procura credenciais. O PDF tem caminho próprio.
fn formato(inicio: &[u8]) -> Option<&'static str> {
    let aceitos = ["image/jpeg", "image/png", "image/gif", "image/webp", "image/tiff", "image/avif", "image/heif"];
    let outros = ["video/mp4", "video/quicktime", "video/x-msvideo", "audio/mpeg", "audio/x-wav", "audio/m4a"];
    match infer::get(inicio) {
        Some(tipo) => aceitos.iter().chain(&outros).find(|m| **m == tipo.mime_type()).copied(),
        None if formatos::e_heif(inicio) => Some("image/heif"),
        None if formatos::e_mp3(inicio) => Some("audio/mpeg"),
        None => None,
    }
}

/// Há a marca em algum ponto do arquivo.
fn contem(caminho: &Path, marca: &[u8]) -> io::Result<bool> {
    let mut arquivo = File::open(caminho)?;
    let mut bloco = vec![0; 1024 * 1024];
    let mut guardado = 0;
    loop {
        let lido = arquivo.read(&mut bloco[guardado..])?;
        if lido == 0 {
            return Ok(false);
        }
        let total = guardado + lido;
        if bloco[..total].windows(marca.len()).any(|j| j == marca) {
            return Ok(true);
        }
        guardado = total.min(marca.len() - 1);
        bloco.copy_within(total - guardado..total, 0);
    }
}

fn remoto(endereco: &str) -> Achados {
    let mut achados = Achados::default();
    achados.dados.push(Dado::indicio("Credenciais de conteúdo (C2PA)", "Guardadas num servidor externo", FONTE));
    achados.dados.push(Dado::indicio("Endereço das credenciais", endereco.to_owned(), FONTE));
    achados.falhas.push(Erro::analise("as credenciais C2PA ficam num servidor: o app não acessa a rede e não as conferiu"));
    achados
}

fn texto<'a>(valor: &'a Value, chave: &str) -> Option<&'a str> {
    valor.get(chave)?.as_str().filter(|t| !t.is_empty())
}

fn lista<'a>(valor: &'a Value, chave: &str) -> &'a [Value] {
    valor.get(chave).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// Traduz o relatório do leitor de C2PA.
fn mapear(relatorio: &Value) -> Achados {
    let mut achados = Achados::default();
    achados.dados.push(Dado::fato("Credenciais de conteúdo (C2PA)", "Presentes", FONTE));
    conferencia(relatorio, &mut achados);

    let ativo = texto(relatorio, "active_manifest").and_then(|nome| relatorio.get("manifests")?.get(nome));
    let Some(manifesto) = ativo else { return achados };
    let mut declarar = |dado: Dado| achados.dados.push(dado);
    let novo = |campo: &'static str, valor: Valor| Dado::indicio(campo, valor, FONTE);
    if let Some(assinatura) = manifesto.get("signature_info") {
        if let Some(nome) = texto(assinatura, "common_name") {
            declarar(novo("Assinado por (nome no certificado)", nome.into()));
        }
        if let Some(organizacao) = texto(assinatura, "issuer") {
            declarar(novo("Organização no certificado", organizacao.into()));
        }
        if let Some(algoritmo) = texto(assinatura, "alg") {
            let dado = novo("Algoritmo da assinatura", algoritmo.into());
            const ALGORITMOS: &[&str] = &["es256", "es384", "es512", "ps256", "ps384", "ps512", "ed25519"];
            let conhecido = ALGORITMOS.iter().any(|a| a.eq_ignore_ascii_case(algoritmo));
            declarar(if conhecido { dado.liberar() } else { dado });
        }
        if let Some(data) = texto(assinatura, "time") {
            declarar(novo("Data da assinatura", datas::ou_texto(data, datas::iso8601)));
        }
    }
    for programa in lista(manifesto, "claim_generator_info") {
        if let Some(nome) = texto(programa, "name") {
            let versao = texto(programa, "version").map_or_else(String::new, |v| format!(" {v}"));
            declarar(novo("Programa que gerou as credenciais", format!("{nome}{versao}").into()).liberar());
        }
    }
    if let Some(titulo) = texto(manifesto, "title") {
        declarar(novo("Título declarado", titulo.into()));
    }
    let mut gerado_por_ia = false;
    for afirmacao in lista(manifesto, "assertions") {
        let rotulo = texto(afirmacao, "label").unwrap_or_default();
        let dados = afirmacao.get("data").cloned().unwrap_or_default();
        if rotulo.starts_with("c2pa.actions") {
            for acao in lista(&dados, "actions") {
                let Some(nome) = texto(acao, "action") else { continue };
                gerado_por_ia |= texto(acao, "digitalSourceType").is_some_and(|t| t.ends_with("rainedAlgorithmicMedia"));
                let dado = novo("Ação declarada", nome.into());
                declarar(if ACOES.contains(&nome) { dado.liberar() } else { dado });
            }
        }
        achados.brutos.push(CampoBruto { grupo: "C2PA".into(), campo: rotulo.into(), valor: dados.to_string() });
    }
    for ingrediente in lista(manifesto, "ingredients") {
        if let Some(titulo) = texto(ingrediente, "title") {
            achados.dados.push(Dado::indicio("Arquivo de origem declarado", titulo.to_owned(), FONTE));
        }
    }
    if gerado_por_ia {
        let descricao = "As credenciais C2PA dizem que um modelo de IA produziu o conteúdo, ou parte dele.";
        achados.alertas.push(Alerta::novo("O arquivo declara ter conteúdo gerado por IA", descricao));
    }
    achados
}

/// O que a matemática confirma, sem dizer que o conteúdo é verdadeiro.
fn conferencia(relatorio: &Value, achados: &mut Achados) {
    let estado = texto(relatorio, "validation_state").unwrap_or("Invalid");
    let resultado = match estado {
        "Trusted" => "A assinatura confere com o conteúdo, e o certificado é de um emissor da lista de confiança",
        "Valid" => "A assinatura confere com o conteúdo, mas o emissor do certificado não é reconhecido: não se sabe quem assinou de fato",
        _ => "A assinatura NÃO confere",
    };
    achados.dados.push(Dado::fato("Assinatura C2PA", resultado, CONFERENCIA));
    if estado == "Trusted" || estado == "Valid" {
        return;
    }
    let falhas = relatorio.pointer("/validation_results/activeManifest/failure").and_then(Value::as_array);
    let mut motivos: Vec<&str> = falhas
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .chain(lista(relatorio, "validation_status"))
        .filter_map(|s| texto(s, "code"))
        // O emissor desconhecido já é dito no caso acima e não invalida nada sozinho.
        .filter(|c| *c != "signingCredential.untrusted")
        .map(explicar)
        .collect();
    motivos.sort_unstable();
    motivos.dedup();
    for motivo in &motivos {
        achados.dados.push(Dado::fato("Problema encontrado", *motivo, CONFERENCIA));
    }
    // Só um hash ou uma assinatura que não batem indicam alteração; os outros problemas
    // podem ser do programa que gravou as credenciais.
    let alterado = motivos.iter().any(|m| [HASH, ASSINATURA, DECLARACAO].contains(m));
    let descricao = if alterado {
        "Há indício de que o arquivo foi alterado depois de assinado, ou de que as credenciais foram copiadas de outro arquivo."
    } else {
        "As credenciais têm problemas e não podem ser usadas como garantia; isso não mostra, sozinho, que o conteúdo foi alterado."
    };
    achados.alertas.push(Alerta::novo("As credenciais de conteúdo não conferem", descricao));
}

/// Ações da norma; outro nome é texto de quem gravou.
const ACOES: &[&str] = &[
    "c2pa.created",
    "c2pa.edited",
    "c2pa.opened",
    "c2pa.placed",
    "c2pa.converted",
    "c2pa.cropped",
    "c2pa.filtered",
    "c2pa.color_adjustments",
    "c2pa.resized",
    "c2pa.orientation",
    "c2pa.published",
    "c2pa.drawing",
    "c2pa.managed",
    "c2pa.produced",
    "c2pa.repackaged",
    "c2pa.transcoded",
    "c2pa.removed",
    "c2pa.unknown",
];

const HASH: &str = "o conteúdo não é o que foi assinado (hash diferente)";
const ASSINATURA: &str = "a assinatura não corresponde ao manifesto";
const DECLARACAO: &str = "uma das declarações foi alterada depois de assinada";

fn explicar(codigo: &str) -> &'static str {
    match codigo {
        "claimSignature.mismatch" => ASSINATURA,
        "assertion.hashedURI.mismatch" => DECLARACAO,
        c if c.ends_with("Hash.mismatch") || c.ends_with("hash.mismatch") => HASH,
        "signingCredential.expired" => "o certificado estava vencido",
        "signingCredential.revoked" => "o certificado foi revogado",
        "signingCredential.invalid" => "o certificado não serve para assinar este tipo de conteúdo",
        "assertion.missing" => "falta uma declaração que a assinatura menciona",
        _ => "o manifesto não segue a norma C2PA",
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn desiste_depois_do_prazo() {
        assert_eq!(com_prazo(Duration::from_secs(5), || 7), Some(7));
        let travado = || std::thread::sleep(Duration::from_secs(30));
        assert_eq!(com_prazo(Duration::from_millis(50), travado), None);
        assert_eq!(prazo(0).as_secs(), 20);
        assert_eq!(prazo(u64::MAX).as_secs(), 300);
    }

    #[test]
    fn traduz_o_relatorio() {
        let achados = mapear(&json!({
            "active_manifest": "m",
            "validation_state": "Invalid",
            "validation_results": { "activeManifest": { "failure": [
                { "code": "assertion.dataHash.mismatch" }, { "code": "signingCredential.untrusted" }
            ] } },
            "manifests": { "m": {
                "title": "foto.jpg",
                "claim_generator_info": [{ "name": "Gerador", "version": "2.0" }],
                "signature_info": { "common_name": "Fulano", "time": "2024-03-05T14:07:09+00:00" },
                "assertions": [{ "label": "c2pa.actions.v2", "data": { "actions": [
                    { "action": "c2pa.created", "digitalSourceType": "http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia" }
                ] } }],
                "ingredients": [{ "title": "base.png" }]
            } }
        }));
        let dados: Vec<_> = achados.dados.iter().map(|d| (&*d.campo, d.valor.to_string())).collect();
        let esperado = [
            ("Credenciais de conteúdo (C2PA)", "Presentes"),
            ("Assinatura C2PA", "A assinatura NÃO confere"),
            ("Problema encontrado", "o conteúdo não é o que foi assinado (hash diferente)"),
            ("Assinado por (nome no certificado)", "Fulano"),
            ("Data da assinatura", "05/03/2024 14:07:09 (UTC+00:00)"),
            ("Programa que gerou as credenciais", "Gerador 2.0"),
            ("Título declarado", "foto.jpg"),
            ("Ação declarada", "c2pa.created"),
            ("Arquivo de origem declarado", "base.png"),
        ];
        assert_eq!(dados, esperado.map(|(c, v)| (c, v.to_string())));
        let alertas: Vec<_> = achados.alertas.iter().map(|a| &*a.titulo).collect();
        assert_eq!(alertas, ["As credenciais de conteúdo não conferem", "O arquivo declara ter conteúdo gerado por IA"]);
    }
}
