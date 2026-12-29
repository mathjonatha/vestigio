//! A ficha de um arquivo para comparação: o que ele contém, separado do que só diz quem o
//! gravou. É extraída no processo isolado; quem compara trabalha só com a ficha, sem
//! abrir formato nenhum.

use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::amostra::Amostra;
use crate::analisadores::leitura;
use crate::{Erro, Fixo, prazo};

/// Versão do formato da ficha: um índice gravado com outra precisa ser refeito.
pub const VERSAO_IMPRESSAO: u32 = 2;
/// Letras de texto guardadas por página.
const MAX_TEXTO: usize = 20_000;
const MAX_PARTES: usize = 2000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoImpresso {
    Pdf,
    Documento,
    Imagem,
    Texto,
    Outro,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Classe {
    Conteudo,
    Figura,
    Fonte,
    Anexo,
    /// Peça de montagem do formato (tipos, relações, tema, estilos): todo documento do
    /// mesmo programa tem uma igual.
    Formato,
    /// Diz quem gravou, quando e com o quê: não é conteúdo.
    Metadado,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peca {
    /// Nome dentro do arquivo. É texto do arquivo: só no app.
    pub nome: String,
    pub classe: Classe,
    pub sha256: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pagina {
    pub texto: String,
    /// Resumo das instruções que desenham a página: muda com posição, espaçamento e cor.
    pub desenho: String,
    /// Resumo dos pontos de cada figura usada.
    pub figuras: Vec<String>,
}

/// Uma gravação anterior que continua dentro do arquivo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gravacao {
    pub numero: u32,
    pub tamanho: u64,
    pub sha256: String,
    pub paginas: Vec<Pagina>,
}

/// A imagem reduzida a uma grade de cinza, para medir semelhança.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grade {
    pub largura: usize,
    pub altura: usize,
    pub pontos: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Impressao {
    pub versao: u32,
    pub sha256: String,
    pub tamanho: u64,
    pub tipo: TipoImpresso,
    /// Páginas, slides ou, num documento sem páginas, o texto inteiro.
    pub paginas: Vec<Pagina>,
    #[serde(default)]
    pub anteriores: Vec<Gravacao>,
    #[serde(default)]
    pub partes: Vec<Peca>,
    #[serde(default)]
    pub grade: Option<Grade>,
    /// Largura e altura de uma imagem.
    #[serde(default)]
    pub dimensoes: Option<(usize, usize)>,
    /// O que o arquivo declara de si (autor, título, programa, datas), campo e valor. É
    /// texto do arquivo: só no app.
    #[serde(default)]
    pub declarados: Vec<(String, String)>,
    /// Resumo dos pontos de uma imagem.
    #[serde(default)]
    pub pontos: Option<String>,
    /// O que não foi lido: a comparação que depender disso não conclui.
    #[serde(default)]
    pub incompleto: Vec<Fixo>,
}

impl Impressao {
    pub fn para_json(&self) -> Result<String, Erro> {
        Ok(serde_json::to_string(self)?)
    }

    pub fn de_json(json: &str) -> Result<Self, Erro> {
        Ok(serde_json::from_str(json)?)
    }
}

/// Extrai a ficha de um arquivo, sem alterá-lo. O arquivo é hostil: quem chama roda isto
/// no processo isolado.
pub fn extrair(caminho: &Path) -> Result<Impressao, Erro> {
    let amostra = Amostra::abrir(caminho)?;
    prazo::iniciar(amostra.tamanho);
    let mut ficha = Impressao {
        versao: VERSAO_IMPRESSAO,
        sha256: amostra.sha256.clone(),
        tamanho: amostra.tamanho,
        tipo: TipoImpresso::Outro,
        paginas: Vec::new(),
        anteriores: Vec::new(),
        partes: Vec::new(),
        grade: None,
        pontos: None,
        dimensoes: None,
        declarados: Vec::new(),
        incompleto: Vec::new(),
    };
    leitura::preencher(&amostra, &mut ficha);
    for pagina in ficha.paginas.iter_mut().chain(ficha.anteriores.iter_mut().flat_map(|g| &mut g.paginas)) {
        if let Some((fim, _)) = pagina.texto.char_indices().nth(MAX_TEXTO) {
            pagina.texto.truncate(fim);
        }
    }
    ficha.partes.truncate(MAX_PARTES);
    ficha.declarados.truncate(40);
    for (_, valor) in &mut ficha.declarados {
        if let Some((fim, _)) = valor.char_indices().nth(200) {
            valor.truncate(fim);
        }
    }
    Ok(ficha)
}

pub(crate) fn resumo(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}
