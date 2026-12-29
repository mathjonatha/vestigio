//! A marca que o Windows deixa no arquivo baixado: o fluxo alternativo `Zone.Identifier`.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read};

use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::{CampoBruto, Dado, Erro, TipoSecao, xml};

pub(crate) struct Zona;

/// A marca tem poucas linhas; o fluxo é tão hostil quanto o arquivo.
const MAX_MARCA: u64 = 64 * 1024;
const FONTE: &str = "Fluxo Zone.Identifier do NTFS";
const CAMPO: &str = "Marca de download (Zone.Identifier)";

impl Analisador for Zona {
    fn nome(&self) -> &'static str {
        "origem"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Origem
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        let falha = |_: io::Error| Erro::analise("a marca de download existe, mas não pôde ser lida");
        // Com o caminho completo, um nome de uma letra não vira letra de unidade.
        let mut caminho = OsString::from(std::path::absolute(&amostra.caminho).map_err(falha)?);
        caminho.push(":Zone.Identifier");

        let mut bytes = Vec::new();
        match File::open(caminho) {
            Ok(fluxo) => {
                fluxo.take(MAX_MARCA + 1).read_to_end(&mut bytes).map_err(falha)?;
            }
            // Sem a marca, ou num disco que não guarda fluxos alternativos.
            Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::InvalidFilename) => {
                return Ok(ausente());
            }
            Err(e) => return Err(falha(e)),
        }
        if bytes.len() as u64 > MAX_MARCA {
            return Err(Erro::analise("a marca de download é grande demais para ser verdadeira e não foi lida"));
        }
        Ok(ler(&xml::decodificar(&bytes)))
    }
}

fn ausente() -> Achados {
    let valor = "Não encontrada. Isso não prova que o arquivo não foi baixado: copiar para um pendrive, \
                 extrair de um compactado ou um simples comando apagam a marca";
    Achados { dados: vec![Dado::fato(CAMPO, valor, FONTE)], ..Default::default() }
}

/// O formato é o de um arquivo INI, com a seção `[ZoneTransfer]`.
fn ler(texto: &str) -> Achados {
    let mut achados = Achados::default();
    achados.dados.push(Dado::fato(CAMPO, "Presente. Qualquer programa pode criar ou editar o conteúdo dela", FONTE));
    for (chave, valor) in texto.lines().filter_map(|linha| linha.trim().split_once('=')) {
        let (chave, valor) = (chave.trim(), valor.trim());
        match chave {
            "ZoneId" => {
                let zona = zona(valor);
                achados.dados.push(Dado::indicio("Zona de origem", zona.unwrap_or("desconhecida"), FONTE));
                if zona.is_none() {
                    achados.dados.push(Dado::indicio("Zona de origem (texto na marca)", valor.to_owned(), FONTE));
                }
            }
            "HostUrl" => achados.dados.push(Dado::indicio("Endereço de onde veio", valor.to_owned(), FONTE)),
            "ReferrerUrl" => achados.dados.push(Dado::indicio("Página que indicou o endereço", valor.to_owned(), FONTE)),
            _ => achados.brutos.push(CampoBruto { grupo: "Zone.Identifier".into(), campo: chave.into(), valor: valor.into() }),
        }
    }
    achados
}

/// Só as cinco zonas do Windows; qualquer outra coisa é texto de quem escreveu a marca.
fn zona(numero: &str) -> Option<&'static str> {
    match numero {
        "0" => Some("0 (este computador)"),
        "1" => Some("1 (rede local)"),
        "2" => Some("2 (site confiável)"),
        "3" => Some("3 (internet)"),
        "4" => Some("4 (site restrito)"),
        _ => None,
    }
}
