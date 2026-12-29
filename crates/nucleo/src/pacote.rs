//! ZIP, e os formatos que são um ZIP por dentro. Nada é gravado em disco, e o que se
//! descompacta é contado byte a byte: o tamanho declarado no arquivo não vale nada.

use std::borrow::Cow;
use std::io::Read;

use zip::ZipArchive;
use zip::result::ZipError;

use crate::amostra::{Amostra, Fonte};
use crate::{Erro, Fixo};

const MAX_ENTRADA: u64 = 8 * 1024 * 1024;
const MAX_TOTAL: u64 = 32 * 1024 * 1024;

pub(crate) struct Pacote {
    pub zip: ZipArchive<Box<dyn Fonte>>,
    /// Quanto ainda pode ser descompactado.
    restante: u64,
}

/// O conteúdo começa como um ZIP (com entradas ou vazio).
pub(crate) fn parece_zip(inicio: &[u8]) -> bool {
    inicio.starts_with(b"PK\x03\x04") || inicio.starts_with(b"PK\x05\x06")
}

/// O que dizer ao usuário: as mensagens da biblioteca são em inglês.
pub(crate) fn motivo(erro: &ZipError) -> &'static str {
    match erro {
        ZipError::InvalidArchive(_) => "o arquivo está corrompido ou incompleto",
        ZipError::UnsupportedArchive(texto) if texto.contains("assword") => "a entrada exige senha",
        ZipError::UnsupportedArchive(_) => "usa um recurso do ZIP que o app não lê",
        ZipError::Io(_) => "houve um erro de leitura, ou o arquivo está incompleto",
        _ => "não pôde ser lido",
    }
}

/// O tipo de documento do Office atual: a lista de tipos e a parte principal. Nome de parte
/// de um pacote OPC não diferencia maiúsculas, e cada programa escreve de um jeito.
pub(crate) fn tipo_de_office(nomes: &[String]) -> Option<&'static str> {
    let tem = |nome: &str| nomes.iter().any(|n| n.eq_ignore_ascii_case(nome));
    let tipo = [
        ("word/document.xml", "Documento do Word"),
        // Alguns geradores numeram a parte principal.
        ("word/document2.xml", "Documento do Word"),
        ("xl/workbook.xml", "Planilha do Excel"),
        ("xl/workbook.bin", "Planilha do Excel"),
        ("ppt/presentation.xml", "Apresentação do PowerPoint"),
    ]
    .into_iter()
    .find_map(|(principal, tipo)| tem(principal).then_some(tipo))?;
    tem("[Content_Types].xml").then_some(tipo)
}

/// As entradas fora dos lugares de um documento. Havendo alguma, o documento é lido do
/// mesmo jeito, mas nada dele sai para a IA: acrescentar duas partes a um ZIP qualquer não
/// pode fazer o conteúdo dele passar por metadado declarado.
pub(crate) fn fora_do_padrao(nomes: &[String]) -> Vec<&String> {
    let pasta = match tipo_de_office(nomes) {
        Some("Documento do Word") => "word/",
        Some("Planilha do Excel") => "xl/",
        _ => "ppt/",
    };
    let pastas = [pasta, "_rels/", "docprops/", "docmetadata/", "customxml/", "_xmlsignatures/", "[trash]/"];
    let no_lugar = |n: &str| n == "[content_types].xml" || pastas.iter().any(|p| n.starts_with(p));
    nomes.iter().filter(|n| !no_lugar(&n.to_ascii_lowercase())).collect()
}

/// Um documento do Office montado como os programas montam.
pub(crate) fn office_no_padrao(nomes: &[String]) -> bool {
    tipo_de_office(nomes).is_some() && fora_do_padrao(nomes).is_empty()
}

impl Pacote {
    pub fn abrir(amostra: &Amostra) -> Result<Self, Erro> {
        let arquivo = amostra.abrir_leitura().map_err(|e| Erro::analise("o ZIP não pôde ser lido").em(e.to_string()))?;
        let zip = ZipArchive::new(arquivo).map_err(|e| Erro::analise(Fixo::compor(&[&"o ZIP não pôde ser aberto: ", &motivo(&e)])))?;
        Ok(Self { zip, restante: MAX_TOTAL })
    }

    pub fn nomes(&self) -> impl Iterator<Item = Cow<'_, str>> {
        self.zip.file_names_raw().map(String::from_utf8_lossy)
    }

    /// Uma entrada inteira, dentro dos tetos. `None` quando ela não existe.
    pub fn ler(&mut self, nome: &str) -> Result<Option<Vec<u8>>, Erro> {
        let falha = |motivo: &'static str| Erro::analise(motivo).em(nome);
        let teto = self.restante.min(MAX_ENTRADA);
        // O nome como está no pacote, que pode diferir só em maiúsculas.
        let real = self.nomes().find(|n| n.eq_ignore_ascii_case(nome)).map(|n| n.into_owned());
        let entrada = match self.zip.by_name(real.as_deref().unwrap_or(nome)) {
            Ok(entrada) => entrada,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(e) => return Err(falha(motivo(&e))),
        };
        let mut bytes = Vec::new();
        // Um byte a mais mostra que havia mais do que o teto.
        entrada.take(teto + 1).read_to_end(&mut bytes).map_err(|_| falha("os dados compactados estão corrompidos"))?;
        if bytes.len() as u64 > teto {
            self.restante = self.restante.saturating_sub(teto);
            let motivo = Fixo::compor(&[&"passa do limite de ", &teto, &" bytes descompactados"]);
            return Err(Erro::analise(motivo).em(nome));
        }
        self.restante -= bytes.len() as u64;
        Ok(Some(bytes))
    }
}
