//! O manifesto: os hashes do que entrou e do que saiu, para conferir depois.

use std::io::{self, Read};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{Relatorio, conteudo};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arquivo {
    /// Nas entradas, o caminho analisado; nas saídas, só o nome, ao lado do manifesto.
    pub caminho: String,
    pub sha256: String,
}

/// Sem assinatura nem carimbo do tempo: prova que os arquivos são os mesmos, não quando
/// foram feitos nem por quem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifesto {
    pub versao_manifesto: u32,
    pub app: String,
    pub versao_app: String,
    pub versao_formato_laudo: u32,
    pub gerado_em: String,
    pub entradas: Vec<Arquivo>,
    pub saidas: Vec<Arquivo>,
}

/// O resultado de conferir um arquivo do manifesto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Situacao {
    Igual,
    Mudou,
    Ausente,
}

pub fn sha256(bytes: &[u8]) -> String {
    hexadecimal(&Sha256::digest(bytes))
}

/// O SHA-256 do que vier de `origem`, lido em blocos.
pub fn sha256_de(mut origem: impl Read) -> io::Result<String> {
    let mut hash = Sha256::new();
    let mut bloco = vec![0; 64 * 1024];
    loop {
        match origem.read(&mut bloco) {
            Ok(0) => return Ok(hexadecimal(&hash.finalize())),
            Ok(n) => hash.update(&bloco[..n]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl Manifesto {
    /// `saidas`: o nome e o conteúdo de cada documento gravado.
    pub fn novo(relatorio: &Relatorio, saidas: &[(&str, &[u8])]) -> Self {
        Self {
            versao_manifesto: 1,
            app: crate::APP.into(),
            versao_app: relatorio.versao_app.into(),
            versao_formato_laudo: nucleo::VERSAO_FORMATO,
            gerado_em: relatorio.quando.to_string(),
            entradas: relatorio
                .laudos
                .iter()
                .filter_map(|l| Some(Arquivo { caminho: l.caminho.clone(), sha256: conteudo::hash(l)? }))
                .collect(),
            saidas: saidas.iter().map(|(nome, bytes)| Arquivo { caminho: (*nome).into(), sha256: sha256(bytes) }).collect(),
        }
    }

    pub fn para_json(&self) -> String {
        // Só textos e números: a conversão não tem como falhar.
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn de_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("o manifesto não pôde ser lido: {e}"))
    }

    /// `ler` devolve o SHA-256 do arquivo no caminho dado, ou `None` se não der para ler.
    pub fn conferir(&self, ler: impl Fn(&Arquivo, bool) -> Option<String>) -> Vec<(&Arquivo, Situacao)> {
        let um = |arquivo, saida| {
            let situacao = match ler(arquivo, saida) {
                Some(agora) if agora == arquivo.sha256 => Situacao::Igual,
                Some(_) => Situacao::Mudou,
                None => Situacao::Ausente,
            };
            (arquivo, situacao)
        };
        self.entradas.iter().map(|a| um(a, false)).chain(self.saidas.iter().map(|a| um(a, true))).collect()
    }
}
