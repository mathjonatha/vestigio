use std::cell::OnceCell;
use std::fs::{File, Metadata};
use std::io::{self, BufReader, Cursor, Read, Seek};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use sha2::{Digest, Sha256};

use crate::Erro;
use crate::analisadores::Carregado;

/// Bytes do início guardados para identificar o formato.
const INICIO: usize = 8 * 1024;
const BLOCO: usize = 1024 * 1024;

/// O que os leitores precisam para ler um conteúdo: do disco ou da memória.
pub(crate) trait Fonte: Read + Seek {}

impl<T: Read + Seek> Fonte for T {}

/// O arquivo em análise, ou um arquivo de dentro dele, que só existe na memória. Só é
/// aberto para leitura.
pub(crate) struct Amostra {
    pub caminho: PathBuf,
    /// Lidos antes da abertura, para a data de acesso não ser a nossa.
    /// `None` para o que está dentro de outro arquivo: não há cópia em disco.
    pub metadados: Option<Metadata>,
    pub tamanho: u64,
    memoria: Option<Rc<[u8]>>,
    pub inicio: Vec<u8>,
    pub sha256: String,
    pub blake3: String,
    /// Preenchido pelo primeiro analisador que precisar do PDF.
    pub pdf: OnceCell<Option<Carregado>>,
}

impl Amostra {
    pub fn abrir(caminho: &Path) -> Result<Self, Erro> {
        let erro = |causa| Erro::Leitura { caminho: caminho.to_owned(), causa };
        let metadados = std::fs::metadata(caminho).map_err(erro)?;
        if !metadados.is_file() {
            return Err(Erro::NaoEArquivo(caminho.to_owned()));
        }
        let mut inicio = Vec::new();
        let mut blake3 = blake3::Hasher::new();
        let sha256 = ler(caminho, |bloco| {
            let falta = INICIO.saturating_sub(inicio.len()).min(bloco.len());
            inicio.extend_from_slice(&bloco[..falta]);
            blake3.update(bloco);
        })
        .map_err(erro)?;
        Ok(Self {
            caminho: caminho.to_owned(),
            tamanho: metadados.len(),
            metadados: Some(metadados),
            memoria: None,
            inicio,
            sha256,
            blake3: blake3.finalize().to_hex().to_string(),
            pdf: OnceCell::new(),
        })
    }

    /// Um arquivo de dentro. O nome só serve para a extensão: nada é gravado.
    pub fn da_memoria(nome: &str, bytes: Rc<[u8]>) -> Self {
        Self {
            caminho: PathBuf::from(nome),
            metadados: None,
            tamanho: bytes.len() as u64,
            inicio: bytes[..bytes.len().min(INICIO)].to_vec(),
            sha256: String::new(),
            blake3: String::new(),
            memoria: Some(bytes),
            pdf: OnceCell::new(),
        }
    }

    pub fn abrir_leitura(&self) -> io::Result<Box<dyn Fonte>> {
        Ok(match &self.memoria {
            Some(bytes) => Box::new(Cursor::new(Rc::clone(bytes))),
            None => Box::new(BufReader::new(File::open(&self.caminho)?)),
        })
    }

    /// Lê o arquivo de novo e confere se o conteúdo ainda é o mesmo.
    pub fn continua_igual(&self) -> Result<bool, Erro> {
        let agora = ler(&self.caminho, |_| {}).map_err(|causa| Erro::Leitura { caminho: self.caminho.clone(), causa })?;
        Ok(agora == self.sha256)
    }

    pub fn nome(&self) -> String {
        self.caminho.file_name().unwrap_or_default().to_string_lossy().into_owned()
    }

    pub fn extensao(&self) -> Option<String> {
        self.caminho.extension().map(|e| e.to_string_lossy().to_lowercase())
    }
}

/// Passa o arquivo em blocos e devolve o SHA-256.
fn ler(caminho: &Path, mut a_cada_bloco: impl FnMut(&[u8])) -> io::Result<String> {
    let mut arquivo = File::open(caminho)?;
    let mut bloco = vec![0; BLOCO];
    let mut sha256 = Sha256::new();
    loop {
        match arquivo.read(&mut bloco) {
            Ok(0) => break,
            Ok(n) => {
                sha256.update(&bloco[..n]);
                a_cada_bloco(&bloco[..n]);
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(sha256.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
