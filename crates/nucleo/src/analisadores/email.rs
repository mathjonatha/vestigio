//! E-mail salvo em arquivo (EML e MSG): quem o cabeçalho diz que mandou, por onde a
//! mensagem passou, o cliente usado e os anexos com o resumo de cada um. O corpo não vai
//! para o laudo, e nada é buscado: sem DNS, a assinatura DKIM não se confere.

use std::io::Read;
use std::net::IpAddr;

use mail_parser::decoders::base64::base64_decode;
use mail_parser::decoders::quoted_printable::quoted_printable_decode;
use mail_parser::{Address, Encoding, HeaderValue, Host, Message, MessageParser, MessagePart, MimeHeaders};
use sha2::{Digest, Sha256};

use super::{Achados, Analisador, email_msg};
use crate::amostra::Amostra;
use crate::ole::{self, Ole};
use crate::{Alerta, Dado, Data, Erro, Fixo, TipoSecao, Valor, datas};

pub(crate) struct Email;

const CABECALHO: &str = "E-mail, cabeçalhos";
const TRANSPORTE: &str = "E-mail, registro dos servidores (Received)";
const MAX_ARQUIVO: u64 = 64 * 1024 * 1024;
const MAX_SALTOS: usize = 40;
const MAX_ANEXOS: usize = 50;
const MAX_DESTINOS: usize = 50;

/// Um anexo com os bytes originais, já sem a codificação de transporte.
pub(super) struct Anexo {
    pub nome: Option<String>,
    pub bytes: Vec<u8>,
}

impl Analisador for Email {
    fn nome(&self) -> &'static str {
        "e-mail"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("E-mail")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        if ole::e_ole(&amostra.inicio) {
            if ole::classificar(amostra) != Ole::Mensagem {
                return Ok(Achados::nao_se_aplica());
            }
            return email_msg::analisar(amostra);
        }
        let extensao = amostra.extensao().is_some_and(|e| e == "eml");
        if !extensao && !parece_eml(&amostra.inicio) {
            return Ok(Achados::nao_se_aplica());
        }
        let bytes = ler_arquivo(amostra)?;
        let mensagem = MessageParser::default().parse(&bytes[..]);
        let Some(mensagem) = mensagem.filter(|m| m.from().is_some() || m.date().is_some() || m.received().is_some()) else {
            return Err(Erro::analise("o arquivo tem extensão de e-mail, mas não tem cabeçalhos de e-mail"));
        };
        let mut achados = Achados::default();
        achados.dados.push(Dado::fato("Formato da mensagem", "EML", CABECALHO));
        cabecalhos(&mensagem, &mut achados);
        publicar_anexos(anexos(&mensagem), &mut achados);
        Ok(achados)
    }
}

pub(super) fn ler_arquivo(amostra: &Amostra) -> Result<Vec<u8>, Erro> {
    if amostra.tamanho > MAX_ARQUIVO {
        return Err(Erro::analise("o e-mail é grande demais para ser lido por dentro"));
    }
    let mut bytes = Vec::new();
    amostra
        .abrir_leitura()
        .and_then(|f| f.take(MAX_ARQUIVO).read_to_end(&mut bytes))
        .map_err(|e| Erro::analise("o e-mail não pôde ser lido").em(e.to_string()))?;
    Ok(bytes)
}

/// Sem a extensão, só um começo de cabeçalho com remetente e transporte vale: um texto
/// qualquer com "De:" não é e-mail.
pub(super) fn parece_eml(inicio: &[u8]) -> bool {
    const PRIMEIROS: &[&str] = &["received:", "return-path:", "delivered-to:", "mime-version:", "from:", "message-id:", "x-"];
    let texto = String::from_utf8_lossy(inicio).to_ascii_lowercase();
    let linhas = || texto.lines().take_while(|l| !l.is_empty());
    let tem = |nome: &str| linhas().any(|l| l.starts_with(nome));
    PRIMEIROS.iter().any(|p| texto.starts_with(p)) && tem("from:") && (tem("received:") || tem("message-id:"))
}

/// Os valores de um cabeçalho, na ordem do arquivo (o de cima foi o último escrito).
fn valores<'a>(mensagem: &'a Message, nome: &'static str) -> impl Iterator<Item = &'a HeaderValue<'a>> {
    mensagem.headers().iter().filter(move |h| h.name().eq_ignore_ascii_case(nome)).map(|h| &h.value)
}

/// O texto de um cabeçalho como está no arquivo, sem as quebras de linha.
fn cru(mensagem: &Message, nome: &'static str) -> Option<String> {
    let cabecalho = mensagem.headers().iter().find(|h| h.name().eq_ignore_ascii_case(nome))?;
    let bytes = mensagem.raw_message.get(cabecalho.offset_start as usize..cabecalho.offset_end as usize)?;
    let texto = String::from_utf8_lossy(bytes).split_whitespace().collect::<Vec<_>>().join(" ");
    (!texto.is_empty()).then_some(texto)
}

fn enderecos(lista: &Address) -> String {
    let um = |nome: Option<&str>, endereco: Option<&str>| match (nome, endereco) {
        (Some(nome), Some(endereco)) => format!("{nome} <{endereco}>"),
        (Some(um), None) | (None, Some(um)) => um.to_owned(),
        (None, None) => String::new(),
    };
    let todos: Vec<String> = lista.iter().take(MAX_DESTINOS).map(|a| um(a.name(), a.address())).collect();
    todos.join(", ")
}

/// O fuso só existe quando o texto o diz: "-0000" quer dizer "não informado".
fn data(lida: &mail_parser::DateTime, texto: &str) -> Option<Data> {
    let mut data = datas::iso8601(&lida.to_rfc3339())?;
    let informado = texto
        .split_whitespace()
        .any(|p| (p.len() == 5 && p.starts_with(['+', '-']) && p != "-0000") || matches!(p.trim_end_matches(';'), "GMT" | "UTC" | "UT"));
    if !informado {
        data.fuso = None;
    }
    Some(data)
}

/// Os cabeçalhos, de um EML ou dos que o Outlook guarda dentro do MSG.
pub(super) fn cabecalhos(mensagem: &Message, achados: &mut Achados) {
    let dado = |campo: &'static str, valor: Valor| Dado::indicio(campo, valor, CABECALHO);
    let listas = [
        ("Remetente declarado", mensagem.from()),
        ("Destinatários", mensagem.to()),
        ("Cópia", mensagem.cc()),
        ("Cópia oculta", mensagem.bcc()),
        ("Responder para", mensagem.reply_to()),
    ];
    for (campo, lista) in listas {
        if let Some(texto) = lista.map(enderecos).filter(|t| !t.is_empty()) {
            achados.dados.push(dado(campo, texto.into()));
        }
    }
    let textos = [
        ("Endereço de retorno (Return-Path)", cru(mensagem, "Return-Path")),
        ("Assunto do e-mail", mensagem.subject().map(str::to_owned)),
        ("ID da mensagem", mensagem.message_id().map(str::to_owned)),
        ("Cliente de e-mail", cru(mensagem, "X-Mailer").or_else(|| cru(mensagem, "User-Agent"))),
        ("IP de origem declarado", cru(mensagem, "X-Originating-IP").or_else(|| cru(mensagem, "X-Sender-IP"))),
    ];
    for (campo, texto) in textos {
        if let Some(texto) = texto.filter(|t| !t.is_empty()) {
            achados.dados.push(dado(campo, texto.into()));
        }
    }
    if let Some(lida) = mensagem.date()
        && let Some(quando) = data(lida, &cru(mensagem, "Date").unwrap_or_default())
    {
        achados.dados.push(dado("Data declarada pelo remetente", Valor::Data { data: quando }));
    }
    caminho(mensagem, achados);
    autenticacao(mensagem, achados);
}

fn servidor(host: Option<&Host>, ip: Option<IpAddr>) -> String {
    let nome = match host {
        Some(Host::Name(nome)) => Some(nome.to_string()),
        Some(Host::IpAddr(ip)) => Some(ip.to_string()),
        None => None,
    };
    match (nome, ip) {
        (Some(nome), Some(ip)) if nome != ip.to_string() => format!("{nome} [{ip}]"),
        (Some(nome), _) => nome,
        (None, Some(ip)) => ip.to_string(),
        (None, None) => "não informado".to_owned(),
    }
}

/// Cada servidor acrescenta o seu registro em cima: lidos de baixo para cima, são o
/// caminho. Só o de cima foi escrito por quem entregou a quem recebeu o arquivo.
fn caminho(mensagem: &Message, achados: &mut Achados) {
    let registros: Vec<_> = mensagem.headers().iter().filter(|h| h.name().eq_ignore_ascii_case("Received")).collect();
    let total = registros.len();
    let numero = Valor::Numero { numero: total as i64 };
    achados.dados.push(Dado::fato("Saltos registrados entre servidores", numero, TRANSPORTE));
    if total > MAX_SALTOS {
        achados.falhas.push(Erro::analise(Fixo::compor(&[&"só ", &MAX_SALTOS, &" dos ", &total, &" saltos estão no laudo"])));
    }
    // Do mais antigo para o mais novo; os cortados são os do meio.
    let escolhidos = registros.iter().rev().enumerate().filter(|(i, _)| *i < MAX_SALTOS - 1 || *i == total - 1);
    for (i, registro) in escolhidos {
        let HeaderValue::Received(salto) = &registro.value else { continue };
        let bruto = mensagem.raw_message.get(registro.offset_start as usize..registro.offset_end as usize);
        let texto = String::from_utf8_lossy(bruto.unwrap_or_default()).split_whitespace().collect::<Vec<_>>().join(" ");
        let quando = salto.date.as_ref().and_then(|d| data(d, texto.rsplit(';').next().unwrap_or_default()));
        let de = servidor(salto.from.as_ref(), salto.from_ip);
        let para = servidor(salto.by.as_ref(), None);
        let hora = quando.map_or_else(String::new, |d| format!(", em {}", Valor::Data { data: d }));
        let ultimo = i == total - 1;
        let confianca = if ultimo {
            "registro do último servidor, o mais confiável"
        } else {
            "registro anterior: pode ter sido inventado por quem enviou"
        };
        let valor = format!("de {de} para {para}{hora} ({confianca})");
        achados.dados.push(Dado::indicio(Fixo::compor(&[&"Salto ", &(i + 1), &" de ", &total]), valor, TRANSPORTE));
        if ultimo && let Some(quando) = quando {
            let valor = Valor::Data { data: quando };
            achados.dados.push(Dado::indicio("Entrega registrada pelo servidor", valor, TRANSPORTE));
        }
    }
}

/// O que o servidor que recebeu anotou sobre SPF, DKIM e DMARC.
fn autenticacao(mensagem: &Message, achados: &mut Achados) {
    if valores(mensagem, "DKIM-Signature").next().is_some() {
        let texto = "Há assinatura DKIM, que o app não confere: exigiria consultar o DNS, e o app não usa a rede";
        achados.dados.push(Dado::fato("Assinatura do domínio (DKIM)", texto, CABECALHO));
    }
    let Some(texto) = cru(mensagem, "Authentication-Results").map(|t| t.to_ascii_lowercase()) else { return };
    let mut resumo: Option<Fixo> = None;
    let mut dmarc_falhou = false;
    for (metodo, rotulo) in [("spf=", "SPF"), ("dkim=", "DKIM"), ("dmarc=", "DMARC")] {
        let Some(resto) = texto.split(metodo).nth(1) else { continue };
        let palavra: String = resto.chars().take_while(char::is_ascii_alphabetic).collect();
        let resultado = match palavra.as_str() {
            "pass" => "passou",
            "fail" => "falhou",
            "softfail" => "falhou parcialmente",
            "none" => "sem registro",
            "neutral" => "neutro",
            _ => "não concluído",
        };
        dmarc_falhou |= rotulo == "DMARC" && palavra == "fail";
        let parte = Fixo::compor(&[&rotulo, &": ", &resultado]);
        resumo = Some(match resumo {
            Some(antes) => Fixo::compor(&[&antes, &"; ", &parte]),
            None => parte,
        });
    }
    if let Some(resumo) = resumo {
        achados.dados.push(Dado::indicio("Conferências anotadas pelo servidor", resumo, "E-mail, Authentication-Results"));
    }
    if dmarc_falhou {
        let descricao = "O cabeçalho do servidor de destino diz que o domínio do remetente não passou na conferência \
                         DMARC. Listas de discussão e reencaminhamentos causam isso: não prova falsificação, e o app não \
                         tem como repetir a conferência.";
        achados.alertas.push(Alerta::novo("O servidor registrou falha na autenticação do remetente", descricao));
    }
}

fn original(mensagem: &Message, parte: &MessagePart) -> Vec<u8> {
    let cru = mensagem.raw_message.get(parte.offset_body as usize..parte.offset_end as usize).unwrap_or_default();
    let decodificado = match parte.encoding {
        Encoding::Base64 => base64_decode(cru),
        Encoding::QuotedPrintable => quoted_printable_decode(cru),
        Encoding::None => Some(cru.to_vec()),
    };
    decodificado.unwrap_or_else(|| parte.contents().to_vec())
}

pub(super) fn anexos(mensagem: &Message) -> Vec<Anexo> {
    mensagem
        .attachments()
        .take(MAX_ANEXOS + 1)
        .map(|parte| Anexo { nome: parte.attachment_name().map(str::to_owned), bytes: original(mensagem, parte) })
        .collect()
}

pub(super) fn publicar_anexos(mut anexos: Vec<Anexo>, achados: &mut Achados) {
    const FONTE: &str = "E-mail, anexos";
    let numero = |n: usize| Valor::Numero { numero: n as i64 };
    if anexos.len() > MAX_ANEXOS {
        achados.falhas.push(Erro::analise(Fixo::compor(&[&"só os primeiros ", &MAX_ANEXOS, &" anexos estão no laudo"])));
        anexos.truncate(MAX_ANEXOS);
    }
    achados.dados.push(Dado::fato("Anexos", numero(anexos.len()), FONTE));
    for (i, anexo) in anexos.iter().enumerate() {
        let campo = |sufixo: &'static str| Fixo::compor(&[&"Anexo ", &(i + 1), &sufixo]);
        let nome = anexo.nome.clone().unwrap_or_else(|| "(sem nome)".to_owned());
        achados.dados.push(Dado::fato(campo(""), nome, FONTE));
        achados.dados.push(Dado::fato(campo(": tamanho em bytes"), numero(anexo.bytes.len()), FONTE));
        let resumo: String = Sha256::digest(&anexo.bytes).iter().map(|b| format!("{b:02x}")).collect();
        achados.dados.push(Dado::fato(campo(": SHA-256"), resumo, FONTE).liberar());
    }
}
