//! QR e códigos de barras em imagens, nas figuras de dentro e nos desenhos de um PDF. O
//! que está escrito num código é texto de quem o gerou: não se abre endereço nenhum, e
//! ele não sai do app.

use std::io::{Cursor, Read};
use std::panic::{AssertUnwindSafe, catch_unwind};

use lopdf::{Document, Object, Stream};
use rxing::BarcodeFormat;

use super::pdf_conteudo::{Caixa, Leitor};
use super::pdf_documento::{Carregado, do_arquivo};
use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::{Dado, Erro, TipoSecao, Valor, prazo};

pub(crate) struct Codigos;

const MAX_ARQUIVO: u64 = 64 * 1024 * 1024;
const MAX_PIXELS: usize = 60_000_000;
/// Lado maior com que se procura: acima disto a busca só fica lenta.
const LADO: usize = 2000;
/// Nas figuras de dentro, que são muitas e dividem o mesmo prazo.
pub(super) const LADO_DE_FIGURA: usize = 1200;
const MAX_CODIGOS: usize = 20;
const MAX_TEXTO: usize = 500;
/// Páginas em que se procura código desenhado.
const MAX_PAGINAS: usize = 50;

pub(super) struct Cinza {
    largura: usize,
    altura: usize,
    pontos: Vec<u8>,
}

impl Cinza {
    /// Largura, altura e os pontos, linha a linha.
    pub(super) fn partes(&self) -> (usize, usize, &[u8]) {
        (self.largura, self.altura, &self.pontos)
    }

    fn nova(largura: usize, altura: usize, pontos: Vec<u8>) -> Option<Cinza> {
        (largura >= 20 && altura >= 20 && pontos.len() == largura.checked_mul(altura)?).then_some(Cinza { largura, altura, pontos })
    }

    fn reduzida(&self, lado: usize) -> Option<Cinza> {
        let passo = self.largura.max(self.altura).div_ceil(lado);
        if passo < 2 {
            return None;
        }
        let (l, a) = (self.largura / passo, self.altura / passo);
        let pontos = (0..a * l)
            .map(|i| {
                let (x, y) = (i % l * passo, i / l * passo);
                let soma: usize =
                    (0..passo * passo).map(|k| usize::from(self.pontos[(y + k / passo) * self.largura + x + k % passo])).sum();
                (soma / (passo * passo)) as u8
            })
            .collect();
        Cinza::nova(l, a, pontos)
    }
}

/// JPEG ou PNG em tons de cinza.
pub(super) fn cinza_de(bytes: &[u8]) -> Option<Cinza> {
    decodificar(bytes).map(|(_, cinza)| cinza)
}

/// Como [`cinza_de`], com o resumo dos pontos originais: duas imagens com o mesmo resumo
/// são iguais ponto a ponto, gravadas como for.
pub(super) fn pontos_de(bytes: &[u8]) -> Option<(String, Cinza)> {
    decodificar(bytes)
}

fn decodificar(bytes: &[u8]) -> Option<(String, Cinza)> {
    let pronto = |pontos: &[u8], largura: usize, altura: usize, canais: usize, cinza: Vec<u8>| {
        let identidade = [format!("{largura}x{altura}x{canais}:").as_bytes(), pontos].concat();
        Some((crate::impressao::resumo(&identidade), Cinza::nova(largura, altura, cinza)?))
    };
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        let mut leitor = jpeg_decoder::Decoder::new(bytes);
        leitor.set_max_decoding_buffer_size(MAX_PIXELS * 3);
        let pixels = leitor.decode().ok()?;
        let info = leitor.info()?;
        let (canais, cinza) = match info.pixel_format {
            jpeg_decoder::PixelFormat::L8 => (1, pixels.clone()),
            jpeg_decoder::PixelFormat::RGB24 => (3, pixels.as_chunks::<3>().0.iter().map(|c| luz(c[0], c[1], c[2])).collect()),
            _ => return None,
        };
        return pronto(&pixels, usize::from(info.width), usize::from(info.height), canais, cinza);
    }
    if !bytes.starts_with(b"\x89PNG") {
        return None;
    }
    let mut leitor = png::Decoder::new(Cursor::new(bytes));
    leitor.set_transformations(png::Transformations::normalize_to_color8());
    let mut leitor = leitor.read_info().ok()?;
    let tamanho = leitor.output_buffer_size().filter(|&t| t <= MAX_PIXELS * 4)?;
    let mut pixels = vec![0; tamanho];
    let quadro = leitor.next_frame(&mut pixels).ok()?;
    pixels.truncate(quadro.buffer_size());
    // O transparente é tratado como papel branco.
    let sobre_branco = |v: u8, a: u8| ((u32::from(v) * u32::from(a) + 255 * (255 - u32::from(a))) / 255) as u8;
    let (canais, cinza) = match quadro.color_type {
        png::ColorType::Grayscale => (1, pixels.clone()),
        png::ColorType::GrayscaleAlpha => (2, pixels.as_chunks::<2>().0.iter().map(|c| sobre_branco(c[0], c[1])).collect()),
        png::ColorType::Rgb => (3, pixels.as_chunks::<3>().0.iter().map(|c| luz(c[0], c[1], c[2])).collect()),
        png::ColorType::Rgba => (4, pixels.as_chunks::<4>().0.iter().map(|c| sobre_branco(luz(c[0], c[1], c[2]), c[3])).collect()),
        png::ColorType::Indexed => return None,
    };
    pronto(&pixels, quadro.width as usize, quadro.height as usize, canais, cinza)
}

fn luz(r: u8, g: u8, b: u8) -> u8 {
    ((299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b)) / 1000) as u8
}

/// Figura de PDF guardada como pontos: cinza de 1 ou 8 bits, ou RGB de 8. Devolve também
/// os bytes já descompactados.
pub(super) fn cinza_do_pdf(documento: &Document, fluxo: &Stream, teto: u64) -> Option<(Cinza, Vec<u8>)> {
    if fluxo.filters().is_ok_and(|f| f.iter().any(|n| matches!(*n, b"DCTDecode" | b"JPXDecode" | b"CCITTFaxDecode" | b"JBIG2Decode"))) {
        return None;
    }
    let numero =
        |chave: &[u8]| fluxo.dict.get_deref(chave, documento).ok().and_then(|o| o.as_i64().ok()).and_then(|n| usize::try_from(n).ok());
    let (largura, altura) = (numero(b"Width")?, numero(b"Height")?);
    let mascara = fluxo.dict.get(b"ImageMask").and_then(Object::as_bool).unwrap_or(false);
    let bits = numero(b"BitsPerComponent").unwrap_or(1);
    let total = largura.checked_mul(altura)?;
    if !(400..=MAX_PIXELS).contains(&total) {
        return None;
    }
    let teto = usize::try_from(teto).ok()?;
    let bytes = if fluxo.dict.has(b"Filter") { fluxo.get_plain_content_with_limit(teto).ok()? } else { fluxo.content.clone() };
    let pontos: Vec<u8> = if bits == 1 || mascara {
        let linha = largura.div_ceil(8);
        if bytes.len() < linha.checked_mul(altura)? {
            return None;
        }
        (0..total).map(|i| if bytes[i / largura * linha + i % largura / 8] >> (7 - i % largura % 8) & 1 == 1 { 255 } else { 0 }).collect()
    } else if bits == 8 && bytes.len() == total {
        bytes.clone()
    } else if bits == 8 && bytes.len() == total.checked_mul(3)? {
        bytes.as_chunks::<3>().0.iter().map(|c| luz(c[0], c[1], c[2])).collect()
    } else {
        return None;
    };
    Some((Cinza::nova(largura, altura, pontos)?, bytes))
}

/// Só os formatos que conferem a própria leitura, ou com tamanho que o acaso não dá: num
/// texto qualquer, os de barras curtos "aparecem" sozinhos.
fn nome(formato: &BarcodeFormat, texto: &str) -> Option<&'static str> {
    let letras = texto.chars().count();
    Some(match formato {
        BarcodeFormat::QR_CODE => "QR",
        BarcodeFormat::DATA_MATRIX => "Data Matrix",
        BarcodeFormat::PDF_417 => "PDF417",
        BarcodeFormat::AZTEC => "Aztec",
        BarcodeFormat::CODE_128 if letras >= 4 => "Code 128",
        BarcodeFormat::CODE_93 if letras >= 4 => "Code 93",
        BarcodeFormat::CODE_39 if letras >= 6 => "Code 39",
        BarcodeFormat::EAN_13 => "EAN-13",
        BarcodeFormat::UPC_A => "UPC-A",
        BarcodeFormat::ITF if letras >= 10 => "ITF",
        _ => return None,
    })
}

/// Os códigos que a imagem mostra, sem repetir.
pub(super) fn ler(cinza: &Cinza) -> Vec<(&'static str, String)> {
    ler_com_lado(cinza, LADO)
}

/// Como [`ler`], reduzindo a imagem a este lado maior antes de procurar.
pub(super) fn ler_com_lado(cinza: &Cinza, lado: usize) -> Vec<(&'static str, String)> {
    if prazo::esgotado() {
        return Vec::new();
    }
    let menor = cinza.reduzida(lado);
    let c = menor.as_ref().unwrap_or(cinza);
    let (Ok(l), Ok(a)) = (u32::try_from(c.largura), u32::try_from(c.altura)) else { return Vec::new() };
    // Um panic no leitor, sobre uma imagem montada para isso, não derruba o analisador.
    let lidos = catch_unwind(AssertUnwindSafe(|| rxing::helpers::detect_multiple_in_luma(c.pontos.clone(), l, a)));
    let mut codigos: Vec<(&'static str, String)> = Vec::new();
    for lido in lidos.ok().and_then(Result::ok).unwrap_or_default() {
        let texto = lido.getText();
        let Some(formato) = nome(lido.getBarcodeFormat(), texto) else { continue };
        let texto: String = texto.chars().take(MAX_TEXTO).collect();
        if !codigos.iter().any(|(f, t)| *f == formato && *t == texto) && codigos.len() < MAX_CODIGOS {
            codigos.push((formato, texto));
        }
    }
    codigos.sort_unstable();
    codigos
}

pub(super) fn dados(codigos: &[(&'static str, String)]) -> Vec<Dado> {
    const FONTE: &str = "Leitura de código na imagem";
    codigos.iter().map(|(formato, texto)| Dado::indicio("Código lido", format!("{formato}: {texto}"), FONTE)).collect()
}

/// Pinta os quadrados escuros de uma página numa tela branca, para o leitor vê-los.
fn desenho(modulos: &[Caixa]) -> Option<Cinza> {
    // Só os pequenos: uma tarja ou um fundo não são módulo de código.
    let pequenos: Vec<&Caixa> = modulos.iter().filter(|c| (c.x1 - c.x0).max(c.y1 - c.y0) <= 30.0).collect();
    if pequenos.len() < 50 {
        return None;
    }
    let x0 = pequenos.iter().map(|c| c.x0).fold(f32::MAX, f32::min);
    let y0 = pequenos.iter().map(|c| c.y0).fold(f32::MAX, f32::min);
    let x1 = pequenos.iter().map(|c| c.x1).fold(f32::MIN, f32::max);
    let y1 = pequenos.iter().map(|c| c.y1).fold(f32::MIN, f32::max);
    let escala = 3.0f32.min((LADO - 80) as f32 / (x1 - x0).max(y1 - y0).max(1.0));
    // A margem branca que um código precisa ter em volta.
    const MARGEM: usize = 40;
    let largura = ((x1 - x0) * escala) as usize + 2 * MARGEM;
    let altura = ((y1 - y0) * escala) as usize + 2 * MARGEM;
    if !escala.is_finite() || largura.checked_mul(altura)? > MAX_PIXELS {
        return None;
    }
    let mut pontos = vec![255u8; largura * altura];
    let ponto = |v: f32| MARGEM + (v * escala).round() as usize;
    for c in pequenos {
        // No PDF o eixo vertical sobe; na imagem, desce.
        let (de_x, ate_x) = (ponto(c.x0 - x0), ponto(c.x1 - x0).min(largura));
        let (de_y, ate_y) = (ponto(y1 - c.y1), ponto(y1 - c.y0).min(altura));
        for y in de_y..ate_y {
            pontos.get_mut(y * largura + de_x..y * largura + ate_x)?.fill(0);
        }
    }
    Cinza::nova(largura, altura, pontos)
}

fn publicar(codigos: &[(&'static str, String)]) -> Achados {
    let mut achados = Achados::default();
    if !codigos.is_empty() {
        let numero = Valor::Numero { numero: codigos.len() as i64 };
        achados.dados.push(Dado::fato("Códigos encontrados", numero, "Leitura de código na imagem"));
        achados.dados.extend(dados(codigos));
    }
    achados
}

impl Analisador for Codigos {
    fn nome(&self) -> &'static str {
        "códigos"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("Códigos")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        if let Some(documento) = do_arquivo(amostra).and_then(Carregado::legivel) {
            let mut leitor = Leitor::novo(documento);
            let mut codigos = Vec::new();
            for pagina in documento.page_iter().take(MAX_PAGINAS) {
                let Some((_, conteudo)) = leitor.pagina(pagina) else { break };
                if let Some(tela) = desenho(&conteudo.modulos) {
                    codigos.extend(ler(&tela));
                }
            }
            codigos.sort_unstable();
            codigos.dedup();
            codigos.truncate(MAX_CODIGOS);
            return Ok(publicar(&codigos));
        }
        if !amostra.inicio.starts_with(&[0xFF, 0xD8, 0xFF]) && !amostra.inicio.starts_with(b"\x89PNG") {
            return Ok(Achados::nao_se_aplica());
        }
        if amostra.tamanho > MAX_ARQUIVO {
            return Err(Erro::analise("a imagem é grande demais para procurar códigos"));
        }
        let mut bytes = Vec::new();
        amostra
            .abrir_leitura()
            .and_then(|f| f.take(MAX_ARQUIVO).read_to_end(&mut bytes))
            .map_err(|_| Erro::analise("a imagem não pôde ser lida"))?;
        match cinza_de(&bytes) {
            Some(cinza) => Ok(publicar(&ler(&cinza))),
            None => Ok(Achados::nao_se_aplica()),
        }
    }
}
