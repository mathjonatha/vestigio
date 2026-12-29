//! A foto e a miniatura dela em pixels, para mostrar lado a lado. Decodificar imagem de
//! arquivo hostil é leitura do arquivo: quem chama roda isto no processo isolado.

use std::fs::File;
use std::io::{Cursor, Read};
use std::path::Path;

use jpeg_decoder::{Decoder, PixelFormat};

use super::imagem::miniatura_do_exif;
use crate::Erro;

const MAX_ARQUIVO: u64 = 64 * 1024 * 1024;
const MAX_PIXELS: usize = 100 * 1024 * 1024;

/// Uma imagem pequena, quatro bytes por ponto (vermelho, verde, azul e opacidade).
pub struct Figura {
    pub largura: u16,
    pub altura: u16,
    pub rgba: Vec<u8>,
}

/// A foto (JPEG) e a miniatura do EXIF, com no máximo `lado` pontos de largura e altura.
pub fn foto_e_miniatura(caminho: &Path, lado: u16) -> Result<(Figura, Figura), Erro> {
    let falha = || Erro::analise("a imagem não pôde ser desenhada");
    let mut bytes = Vec::new();
    File::open(caminho).and_then(|f| f.take(MAX_ARQUIVO + 1).read_to_end(&mut bytes)).map_err(|_| falha())?;
    if bytes.len() as u64 > MAX_ARQUIVO {
        return Err(Erro::analise("a imagem é grande demais para ser desenhada"));
    }
    let miniatura = miniatura_do_exif(&bytes).ok_or_else(falha)?;
    let foto = desenhar(&bytes, lado).ok_or_else(falha)?;
    Ok((foto, desenhar(&miniatura, lado).ok_or_else(falha)?))
}

fn desenhar(jpeg: &[u8], lado: u16) -> Option<Figura> {
    let mut leitor = Decoder::new(jpeg);
    leitor.set_max_decoding_buffer_size(MAX_PIXELS);
    leitor.read_info().ok()?;
    leitor.scale(lado, lado).ok()?;
    let pontos = leitor.decode().ok()?;
    let info = leitor.info()?;
    let rgb: Vec<[u8; 3]> = match info.pixel_format {
        PixelFormat::L8 => pontos.iter().map(|&v| [v; 3]).collect(),
        PixelFormat::RGB24 => pontos.as_chunks::<3>().0.to_vec(),
        _ => return None,
    };
    reduzir(&rgb, usize::from(info.width), usize::from(info.height), lado)
}

/// Uma imagem JPEG ou PNG, com no máximo `lado` pontos, para comparar na tela.
pub fn figura_do_arquivo(caminho: &Path, lado: u16) -> Result<Figura, Erro> {
    let falha = || Erro::analise("a imagem não pôde ser desenhada");
    let mut bytes = Vec::new();
    File::open(caminho).and_then(|f| f.take(MAX_ARQUIVO + 1).read_to_end(&mut bytes)).map_err(|_| falha())?;
    if bytes.len() as u64 > MAX_ARQUIVO {
        return Err(Erro::analise("a imagem é grande demais para ser desenhada"));
    }
    let figura = if bytes.starts_with(b"\x89PNG") { desenhar_png(&bytes, lado) } else { desenhar(&bytes, lado) };
    figura.ok_or_else(falha)
}

fn desenhar_png(bytes: &[u8], lado: u16) -> Option<Figura> {
    let mut leitor = png::Decoder::new(Cursor::new(bytes));
    leitor.set_transformations(png::Transformations::normalize_to_color8());
    let mut leitor = leitor.read_info().ok()?;
    let (largura, altura) = (leitor.info().width as usize, leitor.info().height as usize);
    // Quatro canais por ponto, no máximo: o tamanho é conferido antes de reservar.
    if largura.checked_mul(altura)? > MAX_PIXELS / 4 {
        return None;
    }
    let mut pontos = vec![0; leitor.output_buffer_size()?];
    let quadro = leitor.next_frame(&mut pontos).ok()?;
    pontos.truncate(quadro.buffer_size());
    // Transparência sobre branco, como num visor.
    let sobre = |v: u8, a: u8| ((u16::from(v) * u16::from(a) + 255 * (255 - u16::from(a))) / 255) as u8;
    let rgb: Vec<[u8; 3]> = match quadro.color_type {
        png::ColorType::Grayscale => pontos.iter().map(|&v| [v; 3]).collect(),
        png::ColorType::GrayscaleAlpha => pontos.as_chunks::<2>().0.iter().map(|&[v, a]| [sobre(v, a); 3]).collect(),
        png::ColorType::Rgb => pontos.as_chunks::<3>().0.to_vec(),
        png::ColorType::Rgba => pontos.as_chunks::<4>().0.iter().map(|&[r, g, b, a]| [r, g, b].map(|v| sobre(v, a))).collect(),
        png::ColorType::Indexed => return None,
    };
    reduzir(&rgb, largura, altura, lado)
}

fn reduzir(rgb: &[[u8; 3]], l: usize, a: usize, lado: u16) -> Option<Figura> {
    if l == 0 || a == 0 || rgb.len() != l * a {
        return None;
    }
    // A redução do JPEG é por potências de dois: o que sobrar se tira por amostragem.
    let maior = l.max(a);
    let alvo = usize::from(lado).min(maior);
    let (nl, na) = ((l * alvo / maior).max(1), (a * alvo / maior).max(1));
    let mut rgba = Vec::with_capacity(nl * na * 4);
    for y in 0..na {
        for x in 0..nl {
            let [r, g, b] = rgb[(y * a / na) * l + x * l / nl];
            rgba.extend([r, g, b, 255]);
        }
    }
    Some(Figura { largura: u16::try_from(nl).ok()?, altura: u16::try_from(na).ok()?, rgba })
}
