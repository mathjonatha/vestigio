//! MSG, a mensagem salva pelo Outlook: um contêiner OLE com uma entrada por propriedade
//! MAPI. Quando o Outlook guardou os cabeçalhos de transporte, eles são lidos como os de
//! um EML.

use std::io::{Read, Seek};

use cfb::CompoundFile;
use mail_parser::MessageParser;

use super::Achados;
use super::email::{self, Anexo};
use crate::amostra::Amostra;
use crate::{Dado, Data, Erro, Valor};

const FONTE: &str = "E-mail, propriedades do Outlook";
const MAX_PROPRIEDADE: u64 = 1024 * 1024;
const MAX_ANEXO: u64 = 16 * 1024 * 1024;
const MAX_ANEXOS_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ENTRADAS: usize = 2000;

fn ler(contêiner: &mut CompoundFile<impl Read + Seek>, caminho: &str, teto: u64) -> Option<Vec<u8>> {
    let fluxo = contêiner.open_stream(caminho).ok()?;
    let mut bytes = Vec::new();
    fluxo.take(teto).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// Uma propriedade de texto, em UTF-16 (001F) ou 8 bits (001E).
fn texto<F: Read + Seek>(contêiner: &mut CompoundFile<F>, pasta: &str, id: &str) -> Option<String> {
    for (tipo, largo) in [("001F", true), ("001E", false)] {
        let Ok(fluxo) = contêiner.open_stream(format!("{pasta}__substg1.0_{id}{tipo}")) else { continue };
        let mut bytes = Vec::new();
        fluxo.take(MAX_PROPRIEDADE).read_to_end(&mut bytes).ok()?;
        let lido = if largo {
            let unidades = bytes.as_chunks::<2>().0.iter().map(|p| u16::from_le_bytes(*p));
            char::decode_utf16(unidades).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect()
        } else {
            String::from_utf8_lossy(&bytes).into_owned()
        };
        let lido = lido.trim_end_matches('\0').trim();
        return (!lido.is_empty()).then(|| lido.to_owned());
    }
    None
}

/// Data de tamanho fixo, na tabela de propriedades: 100 ns desde 1601, em UTC.
fn data(propriedades: &[u8], id: u16) -> Option<Data> {
    // Depois do cabeçalho de 32 bytes, entradas de 16: etiqueta, marcas e valor.
    let entrada = propriedades.get(32..)?.as_chunks::<16>().0.iter().find(|e| e[..4] == [0x40, 0, id as u8, (id >> 8) as u8])?;
    let valor = u64::from_le_bytes(entrada[8..].try_into().ok()?);
    let segundos = i64::try_from(valor / 10_000_000).ok()?.checked_sub(11_644_473_600)?;
    let instante = jiff::Timestamp::from_second(segundos).ok()?;
    let utc = jiff::tz::Offset::UTC;
    (valor > 0).then(|| Data { local: utc.to_datetime(instante), fuso: Some(utc) })
}

pub(super) fn analisar(amostra: &Amostra) -> Result<Achados, Erro> {
    let ilegivel = || Erro::analise("a mensagem do Outlook está corrompida ou incompleta");
    let arquivo = amostra.abrir_leitura().map_err(|_| ilegivel())?;
    let mut mensagem = CompoundFile::open(arquivo).map_err(|_| ilegivel())?;
    let mut achados = Achados::default();
    achados.dados.push(Dado::fato("Formato da mensagem", "MSG (Outlook)", FONTE));
    cabecalhos(&mut mensagem, &mut achados);
    let (anexos, cortado) = anexos(&mut mensagem);
    if cortado {
        achados.falhas.push(Erro::analise("há anexos grandes demais, que não foram lidos"));
    }
    email::publicar_anexos(anexos, &mut achados);
    Ok(achados)
}

/// Datas, remetente, assunto e caminho.
pub(super) fn cabecalhos<F: Read + Seek>(mensagem: &mut CompoundFile<F>, achados: &mut Achados) {
    let propriedades = ler(mensagem, "/__properties_version1.0", MAX_PROPRIEDADE).unwrap_or_default();
    for (id, campo) in [(0x0039, "Envio registrado pelo Outlook"), (0x0E06, "Entrega registrada pelo Outlook")] {
        if let Some(quando) = data(&propriedades, id) {
            achados.dados.push(Dado::indicio(campo, Valor::Data { data: quando }, FONTE));
        }
    }

    let transporte = texto(mensagem, "/", "007D");
    match transporte.as_deref().and_then(|t| MessageParser::default().parse(t.as_bytes())) {
        Some(cabecalhos) => email::cabecalhos(&cabecalhos, achados),
        // Rascunho ou item enviado: o caminho não foi guardado.
        None => {
            let nome = texto(mensagem, "/", "0C1A");
            let endereco = texto(mensagem, "/", "5D01").or_else(|| texto(mensagem, "/", "0C1F"));
            let remetente = match (nome, endereco) {
                (Some(nome), Some(endereco)) => Some(format!("{nome} <{endereco}>")),
                (um, outro) => um.or(outro),
            };
            let campos = [
                ("Remetente declarado", remetente),
                ("Destinatários", texto(mensagem, "/", "0E04")),
                ("Cópia", texto(mensagem, "/", "0E03")),
                ("Cópia oculta", texto(mensagem, "/", "0E02")),
                ("Assunto do e-mail", texto(mensagem, "/", "0037")),
                ("ID da mensagem", texto(mensagem, "/", "1035")),
            ];
            for (campo, valor) in campos {
                if let Some(valor) = valor {
                    achados.dados.push(Dado::indicio(campo, valor, FONTE));
                }
            }
            let sem = "O arquivo não guarda os cabeçalhos de transporte: o caminho da mensagem não pode ser mostrado";
            achados.dados.push(Dado::fato("Caminho da mensagem", sem, FONTE));
        }
    }
}

/// Os anexos que são arquivos. Uma mensagem anexada a outra é uma pasta, sem bytes.
pub(super) fn anexos<F: Read + Seek>(mensagem: &mut CompoundFile<F>) -> (Vec<Anexo>, bool) {
    let pastas: Vec<String> = mensagem
        .read_storage("/")
        .map(|entradas| {
            entradas.filter(|e| e.name().starts_with("__attach_version1.0_")).take(MAX_ENTRADAS).map(|e| e.name().to_owned()).collect()
        })
        .unwrap_or_default();
    let (mut lidos, mut restante, mut cortado) = (Vec::new(), MAX_ANEXOS_BYTES, false);
    for pasta in pastas {
        let pasta = format!("/{pasta}/");
        let nome = texto(mensagem, &pasta, "3707").or_else(|| texto(mensagem, &pasta, "3704")).or_else(|| texto(mensagem, &pasta, "3001"));
        let teto = restante.min(MAX_ANEXO);
        let bytes = ler(mensagem, &format!("{pasta}__substg1.0_37010102"), teto + 1).unwrap_or_default();
        if bytes.len() as u64 > teto {
            cortado = true;
            continue;
        }
        restante -= bytes.len() as u64;
        lidos.push(Anexo { nome, bytes });
    }
    (lidos, cortado)
}
