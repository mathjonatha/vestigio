//! O texto que uma foto ou um print mostra, pelo reconhecimento do próprio Windows
//! (`Windows.Media.Ocr`): sem rede e sem baixar modelo. É uma leitura com erros, e não o
//! texto do documento: sempre indício, e só no app.

use std::io::Read;

use windows::Globalization::Language;
use windows::Graphics::Imaging::BitmapDecoder;
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};

use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::{Dado, Erro, Fixo, TipoSecao, Valor};

pub(crate) struct Ocr;

const FONTE: &str = "Reconhecimento de texto do Windows (pode ter erros)";
const MAX_ARQUIVO: u64 = 64 * 1024 * 1024;
/// Menor que isto, a figura é ícone ou enfeite.
const MENOR_LADO: u32 = 100;
const MAX_LETRAS: usize = 100_000;
/// Cabe num valor do laudo: o texto maior vai em várias partes.
const PARTE: usize = 1900;

const SEM_IDIOMA: &str = "o Windows não tem o reconhecimento de texto em português: instale o idioma Português (Brasil) com o \
                          recurso de reconhecimento óptico para o app ler o texto de imagens";

fn motor() -> windows::core::Result<Option<OcrEngine>> {
    let preferido = Language::CreateLanguage(&"pt-BR".into())?;
    if OcrEngine::IsLanguageSupported(&preferido)? {
        return OcrEngine::TryCreateFromLanguage(&preferido).map(Some);
    }
    for lingua in OcrEngine::AvailableRecognizerLanguages()? {
        if lingua.LanguageTag()?.to_string().starts_with("pt") {
            return OcrEngine::TryCreateFromLanguage(&lingua).map(Some);
        }
    }
    Ok(None)
}

/// As linhas lidas. `None`: a figura é pequena ou grande demais para o reconhecimento.
fn linhas(motor: &OcrEngine, bytes: &[u8]) -> windows::core::Result<Option<Vec<String>>> {
    let fluxo = InMemoryRandomAccessStream::new()?;
    let escritor = DataWriter::CreateDataWriter(&fluxo.GetOutputStreamAt(0)?)?;
    escritor.WriteBytes(bytes)?;
    escritor.StoreAsync()?.join()?;
    escritor.FlushAsync()?.join()?;
    fluxo.Seek(0)?;
    let decodificador = BitmapDecoder::CreateAsync(&fluxo)?.join()?;
    let (largura, altura) = (decodificador.PixelWidth()?, decodificador.PixelHeight()?);
    if largura.min(altura) < MENOR_LADO || largura.max(altura) > OcrEngine::MaxImageDimension()? {
        return Ok(None);
    }
    let imagem = decodificador.GetSoftwareBitmapAsync()?.join()?;
    let lido = motor.RecognizeAsync(&imagem)?.join()?;
    let mut linhas = Vec::new();
    let mut letras = 0;
    for linha in lido.Lines()? {
        let texto = linha.Text()?.to_string();
        letras += texto.len();
        if letras > MAX_LETRAS {
            break;
        }
        linhas.push(texto);
    }
    Ok(Some(linhas))
}

/// O texto de uma imagem, linha a linha.
pub(crate) fn ler(bytes: &[u8]) -> Result<Vec<String>, Fixo> {
    let motor = motor().ok().flatten().ok_or(Fixo::from(SEM_IDIOMA))?;
    match linhas(&motor, bytes) {
        Ok(linhas) => Ok(linhas.unwrap_or_default()),
        Err(_) => Err("o Windows não abriu a imagem para ler o texto: ela pode estar corrompida, ou faltar o codec do formato \
                      (HEIC precisa das extensões de imagem HEIF e HEVC)"
            .into()),
    }
}

pub(super) fn dados(linhas: &[String]) -> Vec<Dado> {
    let mut partes: Vec<String> = Vec::new();
    for linha in linhas {
        match partes.last_mut().filter(|p| p.len() + linha.len() < PARTE) {
            Some(parte) => {
                parte.push('\n');
                parte.push_str(linha);
            }
            None => partes.push(linha.clone()),
        }
    }
    partes.into_iter().map(|p| Dado::indicio("Texto lido na imagem", p, FONTE)).collect()
}

/// Formatos que o Windows decodifica sozinho.
pub(super) fn serve(inicio: &[u8]) -> bool {
    matches!(
        infer::get(inicio).map(|t| t.mime_type()),
        Some("image/jpeg" | "image/png" | "image/gif" | "image/bmp" | "image/tiff" | "image/webp" | "image/heif")
    )
}

impl Analisador for Ocr {
    fn nome(&self) -> &'static str {
        "texto na imagem"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("Texto na imagem")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        if !serve(&amostra.inicio) {
            return Ok(Achados::nao_se_aplica());
        }
        if amostra.tamanho > MAX_ARQUIVO {
            return Err(Erro::analise("a imagem é grande demais para o reconhecimento de texto"));
        }
        let mut bytes = Vec::new();
        amostra
            .abrir_leitura()
            .and_then(|f| f.take(MAX_ARQUIVO).read_to_end(&mut bytes))
            .map_err(|_| Erro::analise("a imagem não pôde ser lida"))?;
        let linhas = ler(&bytes).map_err(Erro::analise)?;
        let mut achados = Achados::default();
        if !linhas.is_empty() {
            let numero = Valor::Numero { numero: linhas.len() as i64 };
            achados.dados.push(Dado::fato("Linhas de texto reconhecidas", numero, FONTE));
            achados.dados.extend(dados(&linhas));
        }
        Ok(achados)
    }
}
