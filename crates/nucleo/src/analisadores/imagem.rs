//! O que a própria imagem guarda além do que se vê: miniatura antiga, dados depois do
//! fim e o jeito como o JPEG foi gravado.

use std::fs::File;
use std::io::Read;

use exif::{In, Tag};

use super::{Achados, Analisador, imagem_jpeg, miniatura};
use crate::amostra::Amostra;
use crate::{Alerta, Dado, Erro, Fixo, TipoSecao, Valor};

pub(crate) struct Imagem;

pub(super) const ESCONDIDO: &str = "Há outro arquivo depois do fim da imagem";
pub const MINIATURA: &str = "A miniatura da foto não é igual à imagem";
const MAX_ARQUIVO: u64 = 64 * 1024 * 1024;
const FIM: &str = "Estrutura da imagem";

/// O que há depois do fim de uma imagem.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Sobra {
    Preenchimento,
    OutraImagem,
    Video,
    Camera,
    Arquivo(&'static str),
    Desconhecida,
}

impl Sobra {
    fn rotulo(self) -> &'static str {
        match self {
            Sobra::Preenchimento => "só preenchimento (zeros ou espaços)",
            Sobra::OutraImagem => "outra imagem, como nas fotos que guardam várias (MPF, Ultra HDR)",
            Sobra::Video => "um vídeo, como nas fotos com movimento",
            Sobra::Camera => "dados que a câmera da Samsung acrescenta",
            Sobra::Arquivo(tipo) => tipo,
            Sobra::Desconhecida => "dados que o app não reconhece",
        }
    }
}

pub(super) fn classificar(sobra: &[u8]) -> Sobra {
    let branco = |b: &u8| matches!(b, 0 | 0xFF | b' ' | b'\r' | b'\n' | b'\t');
    let Some(inicio) = sobra.iter().position(|b| !branco(b)) else { return Sobra::Preenchimento };
    let resto = &sobra[inicio..];
    // Um executável só com as duas letras não basta: exige o cabeçalho PE.
    let executavel = resto.starts_with(b"MZ")
        && resto
            .get(0x3C..0x40)
            .and_then(|p| p.try_into().ok())
            .map(u32::from_le_bytes)
            .is_some_and(|p| resto.get(p as usize..).is_some_and(|r| r.starts_with(b"PE\0\0")));
    if sobra.starts_with(&[0xFF, 0xD8, 0xFF]) || resto.starts_with(b"\xD8\xFF\xE0") {
        Sobra::OutraImagem
    } else if resto.get(4..8) == Some(b"ftyp") || sobra.get(4..8) == Some(b"ftyp") {
        Sobra::Video
    } else if sobra.ends_with(b"SEFT") {
        Sobra::Camera
    } else if resto.starts_with(b"PK\x03\x04") {
        Sobra::Arquivo("um arquivo ZIP")
    } else if resto.starts_with(b"Rar!\x1a\x07") {
        Sobra::Arquivo("um arquivo RAR")
    } else if resto.starts_with(b"7z\xbc\xaf\x27\x1c") {
        Sobra::Arquivo("um arquivo 7z")
    } else if resto.starts_with(b"%PDF-") {
        Sobra::Arquivo("um PDF")
    } else if executavel {
        Sobra::Arquivo("um programa do Windows")
    } else {
        Sobra::Desconhecida
    }
}

/// Onde a imagem acaba de verdade; `None` se não é JPEG nem PNG, ou está incompleta.
pub(super) fn fim_da_imagem(bytes: &[u8]) -> Option<usize> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return imagem_jpeg::ler(bytes)?.fim;
    }
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return None;
    }
    let mut p = 8;
    loop {
        let tamanho = u32::from_be_bytes(bytes.get(p..p + 4)?.try_into().ok()?) as usize;
        let tipo = bytes.get(p + 4..p + 8)?;
        // Tamanho, tipo, dados e CRC.
        p = p.checked_add(12)?.checked_add(tamanho)?;
        if p > bytes.len() {
            return None;
        }
        if tipo == b"IEND" {
            return Some(p);
        }
    }
}

/// A miniatura JPEG que o EXIF guarda, se houver.
pub(super) fn miniatura_do_exif(bytes: &[u8]) -> Option<Vec<u8>> {
    let exif = exif::Reader::new().read_from_container(&mut std::io::Cursor::new(bytes)).ok()?;
    let numero = |tag| exif.get_field(tag, In::THUMBNAIL)?.value.get_uint(0).map(|n| n as usize);
    let de = numero(Tag::JPEGInterchangeFormat)?;
    let ate = de.checked_add(numero(Tag::JPEGInterchangeFormatLength)?)?;
    exif.buf().get(de..ate).map(<[u8]>::to_vec)
}

/// Dados sobre miniatura e sobra, e os alertas que eles pedem. Serve ao arquivo
/// analisado e às figuras que ele carrega.
pub(super) fn examinar(bytes: &[u8]) -> (Vec<Dado>, Vec<Alerta>) {
    let (mut dados, mut alertas) = (Vec::new(), Vec::new());
    if let Some(fim) = fim_da_imagem(bytes).filter(|&f| f < bytes.len()) {
        let sobra = classificar(&bytes[fim..]);
        let numero = Valor::Numero { numero: (bytes.len() - fim) as i64 };
        dados.push(Dado::fato("Bytes depois do fim da imagem", numero, FIM));
        dados.push(Dado::indicio("O que há depois do fim", sobra.rotulo(), FIM));
        if let Sobra::Arquivo(tipo) = sobra {
            let descricao = Fixo::compor(&[
                &"A imagem termina e depois dela vem ",
                &tipo,
                &", que os visualizadores de imagem não mostram. Juntar arquivos assim é um jeito de esconder conteúdo; o app \
                  não diz quem juntou nem com que intenção.",
            ]);
            alertas.push(Alerta::novo(ESCONDIDO, descricao));
        }
    }
    let Some(pequena) = miniatura_do_exif(bytes) else { return (dados, alertas) };
    const FONTE: &str = "Comparação com a miniatura do EXIF";
    let Some(resultado) = miniatura::comparar(bytes, &pequena) else { return (dados, alertas) };
    dados.push(Dado::indicio("Miniatura guardada na imagem", resultado.rotulo(), FONTE));
    if resultado != miniatura::Resultado::Igual {
        let descricao = "A miniatura gravada na foto pode mostrar o que havia antes de um recorte, uma tarja ou outra edição: \
                         abra as duas e compare. Há editores que não atualizam a miniatura em edições inocentes, e o app não \
                         diz quem editou nem quando.";
        alertas.push(Alerta::novo(MINIATURA, descricao));
    }
    (dados, alertas)
}

impl Analisador for Imagem {
    fn nome(&self) -> &'static str {
        "imagem"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("Imagem")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        let jpeg = amostra.inicio.starts_with(&[0xFF, 0xD8, 0xFF]);
        if !jpeg && !amostra.inicio.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Ok(Achados::nao_se_aplica());
        }
        if amostra.tamanho > MAX_ARQUIVO {
            return Err(Erro::analise("a imagem é grande demais para ser examinada por dentro"));
        }
        let mut bytes = Vec::new();
        File::open(&amostra.caminho)
            .and_then(|f| f.take(MAX_ARQUIVO).read_to_end(&mut bytes))
            .map_err(|_| Erro::analise("a imagem não pôde ser lida"))?;
        let (dados, alertas) = examinar(&bytes);
        let mut achados = Achados { dados, alertas, ..Default::default() };
        if jpeg {
            match imagem_jpeg::ler(&bytes) {
                Some(estrutura) => achados.dados.extend(estrutura.dados()),
                None => return Err(Erro::analise("o JPEG está corrompido ou incompleto")),
            }
        }
        Ok(achados)
    }
}
