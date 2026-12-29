//! Miniatura, dados depois do fim, blocos do JPEG e nome do arquivo.

use std::io::Cursor;

use exif::experimental::Writer;
use exif::{Field, In, Tag, Value};
use nucleo::{Laudo, Valor};

use crate::comum::{alertas, falhas, laudo_de, valores};
use crate::office::zip;

/// Cena com formas, para as comparações terem o que comparar.
pub fn cena(l: u16, a: u16, tarja: bool, outra: bool) -> Vec<u8> {
    let (fl, fa) = (f32::from(l), f32::from(a));
    let mut pixels = Vec::new();
    for y in 0..a {
        for x in 0..l {
            let (u, v) = (f32::from(x) / fl, f32::from(y) / fa);
            let mut c = if outra { if ((u * 5.0) as u8).is_multiple_of(2) { 40.0 } else { 210.0 } } else { 60.0 + 150.0 * u };
            if !outra && (u - 0.3).powi(2) + (v - 0.4).powi(2) < 0.04 {
                c = 240.0;
            }
            if !outra && v > 0.75 {
                c = 30.0 + 40.0 * (1.0 - u);
            }
            if tarja && (0.18..0.45).contains(&u) && (0.28..0.55).contains(&v) {
                c = 0.0;
            }
            pixels.push(c as u8);
        }
    }
    pixels
}

/// Tabela de brilho da norma, na ordem em zigue-zague, escalada como o IJG faz.
fn tabela(qualidade: u32) -> [u8; 64] {
    const NORMA: [u8; 64] = [
        16, 11, 12, 14, 12, 10, 16, 14, 13, 14, 18, 17, 16, 19, 24, 40, 26, 24, 22, 22, 24, 49, 35, 37, 29, 40, 58, 51, 61, 60, 57, 51, 56,
        55, 64, 72, 92, 78, 64, 68, 87, 69, 55, 56, 80, 109, 81, 87, 95, 98, 103, 104, 103, 62, 77, 113, 121, 112, 100, 120, 92, 101, 103,
        99,
    ];
    let escala = if qualidade < 50 { 5000 / qualidade } else { 200 - 2 * qualidade };
    NORMA.map(|v| ((u32::from(v) * escala + 50) / 100).clamp(1, 255) as u8)
}

/// JPEG cinza mínimo, com códigos de Huffman de tamanho fixo: não há dependência com
/// licença aceita que só codifique.
pub fn codificar(pixels: &[u8], l: u16, a: u16, qualidade: u32) -> Vec<u8> {
    codificar_com(pixels, l, a, qualidade, 1)
}

/// Com três componentes, o JPEG é colorido, de cor neutra: o mesmo cinza em RGB.
fn codificar_com(pixels: &[u8], l: u16, a: u16, qualidade: u32, componentes: u8) -> Vec<u8> {
    let quantizacao = tabela(qualidade);
    let mut saida = vec![0xFF, 0xD8, 0xFF, 0xDB, 0x00, 0x43, 0x00];
    saida.extend(quantizacao);
    saida.extend([0xFF, 0xC0, 0x00, 8 + 3 * componentes, 0x08]);
    saida.extend(a.to_be_bytes());
    saida.extend(l.to_be_bytes());
    saida.push(componentes);
    saida.extend((1..=componentes).flat_map(|c| [c, 0x11, 0x00]));
    // Brilho médio: 12 códigos de 4 bits. Demais: 256 códigos de 9 bits.
    saida.extend([0xFF, 0xC4, 0x00, 0x1F, 0x00, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    saida.extend(0..12u8);
    saida.extend([0xFF, 0xC4, 0x01, 0x12, 0x10, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0]);
    saida.extend(0..255u8);
    saida.extend([0xFF, 0xDA, 0x00, 6 + 2 * componentes, componentes]);
    saida.extend((1..=componentes).flat_map(|c| [c, 0x00]));
    saida.extend([0x00, 0x3F, 0x00]);

    let (l, a) = (usize::from(l), usize::from(a));
    let (mut bits, mut quantos, mut anterior) = (0u32, 0u32, 0i32);
    let mut escrever = |saida: &mut Vec<u8>, valor: u32, n: u32| {
        for i in (0..n).rev() {
            bits = bits << 1 | (valor >> i & 1);
            quantos += 1;
            if quantos == 8 {
                saida.push(bits as u8);
                if bits as u8 == 0xFF {
                    saida.push(0);
                }
                (bits, quantos) = (0, 0);
            }
        }
    };
    // Posição (x, y) de cada coeficiente, em zigue-zague.
    let mut ordem: Vec<(usize, usize)> = (0..64).map(|i| (i % 8, i / 8)).collect();
    ordem.sort_by_key(|&(x, y)| (x + y, if (x + y) % 2 == 0 { x } else { y }));
    for by in 0..a.div_ceil(8) {
        for bx in 0..l.div_ceil(8) {
            let ponto = |x: usize, y: usize| f64::from(pixels[(by * 8 + y).min(a - 1) * l + (bx * 8 + x).min(l - 1)]) - 128.0;
            let onda = |n: usize, k: usize| (std::f64::consts::PI * ((2 * n + 1) * k) as f64 / 16.0).cos();
            let base = |k: usize| if k == 0 { std::f64::consts::FRAC_1_SQRT_2 } else { 1.0 };
            let coeficientes: Vec<i32> = ordem
                .iter()
                .zip(quantizacao)
                .map(|(&(u, v), q)| {
                    let soma: f64 = (0..64).map(|i| ponto(i % 8, i / 8) * onda(i % 8, u) * onda(i / 8, v)).sum();
                    (soma * base(u) * base(v) / 4.0 / f64::from(q)).round() as i32
                })
                .collect();
            let categoria = |v: i32| 32 - v.unsigned_abs().leading_zeros();
            let resto = |v: i32| if v < 0 { (v - 1) as u32 } else { v as u32 };
            let diferenca = coeficientes[0] - anterior;
            anterior = coeficientes[0];
            escrever(&mut saida, categoria(diferenca), 4);
            escrever(&mut saida, resto(diferenca), categoria(diferenca));
            let mut zeros = 0;
            for &c in &coeficientes[1..] {
                if c == 0 {
                    zeros += 1;
                    continue;
                }
                while zeros > 15 {
                    escrever(&mut saida, 0xF0, 9);
                    zeros -= 16;
                }
                escrever(&mut saida, zeros << 4 | categoria(c), 9);
                escrever(&mut saida, resto(c), categoria(c));
                zeros = 0;
            }
            // O fim de bloco só vem quando sobram zeros.
            if zeros > 0 {
                escrever(&mut saida, 0, 9);
            }
            // Os blocos de cor, neutros: diferença zero e fim de bloco.
            for _ in 1..componentes {
                escrever(&mut saida, 0, 4);
                escrever(&mut saida, 0, 9);
            }
        }
    }
    escrever(&mut saida, 0x7F, 7);
    saida.extend([0xFF, 0xD9]);
    saida
}

/// Põe no JPEG um EXIF com a miniatura dada.
pub fn com_miniatura(imagem: &[u8], miniatura: &[u8]) -> Vec<u8> {
    let marca = Field { tag: Tag::Model, ifd_num: In::PRIMARY, value: Value::Ascii(vec![b"T".to_vec()]) };
    let mut escritor = Writer::new();
    escritor.push_field(&marca);
    escritor.set_jpeg(miniatura, In::THUMBNAIL);
    let mut tiff = Cursor::new(Vec::new());
    escritor.write(&mut tiff, false).unwrap();
    let corpo = [b"Exif\0\0".as_slice(), tiff.get_ref()].concat();
    let tamanho = u16::try_from(corpo.len() + 2).unwrap().to_be_bytes();
    [&imagem[..2], &[0xFF, 0xE1], &tamanho, &corpo, &imagem[2..]].concat()
}

fn foto() -> Vec<u8> {
    codificar(&cena(640, 480, false, false), 640, 480, 90)
}

fn imagem(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "Imagem", campo)
}

const DIFERENTE: &str = "A miniatura da foto não é igual à imagem";
const MINIATURA: &str = "Miniatura guardada na imagem";

#[test]
fn miniatura_igual_nao_avisa_mesmo_girada_ou_com_barras() {
    let igual = codificar(&cena(160, 120, false, false), 160, 120, 60);
    // Miniatura 4:3 com barras pretas para uma foto 16:9.
    let larga = codificar(&cena(640, 360, false, false), 640, 360, 90);
    let mut barrada = vec![0; 160 * 15];
    barrada.extend(cena(160, 90, false, false));
    barrada.extend(vec![0; 160 * 15]);
    let barrada = codificar(&barrada, 160, 120, 75);
    // A foto foi girada por um programa que manteve a miniatura deitada.
    let pixels = cena(640, 480, false, false);
    let girada: Vec<u8> =
        (0..640usize).flat_map(|y| (0..480usize).map(move |x| (x, y))).map(|(x, y)| pixels[(479 - x) * 640 + y]).collect();
    let girada = codificar(&girada, 480, 640, 90);
    for (nome, imagem_grande, miniatura) in [("a.jpg", foto(), &igual), ("b.jpg", larga, &barrada), ("c.jpg", girada, &igual)] {
        let laudo = laudo_de(nome, &com_miniatura(&imagem_grande, miniatura));
        assert!(falhas(&laudo, "imagem").is_empty(), "{:?}", laudo.falhas);
        assert_eq!(imagem(&laudo, MINIATURA), ["mostra a mesma imagem"], "{nome}");
        assert!(!alertas(&laudo).contains(&DIFERENTE), "{nome}");
    }
}

#[test]
fn fundo_preto_em_volta_nao_e_tomado_por_barra() {
    // Um disco claro no meio do preto, como um planeta: o fundo parece barra nos quatro lados.
    let disco = |lado: u16| -> Vec<u8> {
        let ponto = |i: u16| (f32::from(i) + 0.5) / f32::from(lado) - 0.5;
        (0..lado)
            .flat_map(|y| (0..lado).map(move |x| (ponto(x), ponto(y))))
            .map(|(u, v)| if u * u + v * v < 0.16 { (180.0 + 120.0 * u + 60.0 * (v * 25.0).sin()) as u8 } else { 4 })
            .collect()
    };
    let miniatura = codificar(&disco(160), 160, 160, 70);
    let laudo = laudo_de("d.jpg", &com_miniatura(&codificar(&disco(384), 384, 384, 90), &miniatura));
    assert_eq!(imagem(&laudo, MINIATURA), ["mostra a mesma imagem"]);
}

#[test]
fn miniatura_de_antes_da_tarja_ou_de_outra_imagem_avisa() {
    let limpa = codificar(&cena(160, 120, false, false), 160, 120, 70);
    let tarjada = codificar(&cena(640, 480, true, false), 640, 480, 90);
    let laudo = laudo_de("t.jpg", &com_miniatura(&tarjada, &limpa));
    assert_eq!(imagem(&laudo, MINIATURA), ["mostra um trecho diferente do que está na imagem"]);
    assert!(alertas(&laudo).contains(&DIFERENTE));

    let outra = codificar(&cena(160, 120, false, true), 160, 120, 70);
    let laudo = laudo_de("o.jpg", &com_miniatura(&foto(), &outra));
    assert_eq!(imagem(&laudo, MINIATURA), ["mostra outra imagem ou outro enquadramento"]);
}

/// Uma página de texto digitalizada: linhas de traços finos, pretos no branco.
fn pagina_de_texto(tarja: bool) -> Vec<u8> {
    let (l, a) = (816usize, 1056usize);
    let mut pixels = vec![255u8; l * a];
    let mut sorte = 7u32;
    let mut proximo = |n: u32| {
        sorte = sorte.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (sorte >> 16) % n
    };
    for linha in 0..48 {
        let y = 80 + linha * 19;
        let fim = 500 + proximo(240) as usize;
        let mut x = 70;
        while x < fim {
            let letras = 2 + proximo(8) as usize;
            for letra in 0..letras {
                let haste = x + letra * 7;
                for dy in 0..10 {
                    pixels[(y + dy) * l + haste] = 0;
                    pixels[(y + dy) * l + haste + 1] = 0;
                }
                let travessa = y + proximo(10) as usize;
                for dx in 0..5 {
                    pixels[travessa * l + haste + dx] = 0;
                }
            }
            x += letras * 7 + 8;
        }
    }
    if tarja {
        for y in 300..390 {
            pixels[y * l + 100..y * l + 450].fill(0);
        }
    }
    pixels
}

/// A miniatura como outro programa a faria: reduzida, escurecida, com nitidez e muito
/// comprimida.
fn miniatura_de(pagina: &[u8], componentes: u8) -> Vec<u8> {
    let (l, a, ml, ma) = (816usize, 1056usize, 99usize, 128usize);
    let media = |x: usize, y: usize| {
        let (de_x, ate_x, de_y, ate_y) = (x * l / ml, (x + 1) * l / ml, y * a / ma, (y + 1) * a / ma);
        let soma: usize = (de_y..ate_y).flat_map(|j| (de_x..ate_x).map(move |i| usize::from(pagina[j * l + i]))).sum();
        (soma / ((ate_x - de_x) * (ate_y - de_y))) as f32
    };
    let escura = |x: usize, y: usize| 255.0 * (media(x, y) / 255.0).powf(2.2);
    let pontos: Vec<u8> = (0..ma)
        .flat_map(|y| (0..ml).map(move |x| (x, y)))
        .map(|(x, y)| {
            let perto = (escura(x.saturating_sub(1), y) + escura((x + 1).min(ml - 1), y)) / 2.0;
            (escura(x, y) + 0.8 * (escura(x, y) - perto)).clamp(0.0, 255.0) as u8
        })
        .collect();
    codificar_com(&pontos, ml as u16, ma as u16, 30, componentes)
}

#[test]
fn pagina_de_texto_digitalizada_nao_e_tomada_por_edicao() {
    for componentes in [1, 3] {
        let pagina = codificar_com(&pagina_de_texto(false), 816, 1056, 40, componentes);
        let laudo = laudo_de("p.jpg", &com_miniatura(&pagina, &miniatura_de(&pagina_de_texto(false), componentes)));
        assert!(falhas(&laudo, "imagem").is_empty(), "{:?}", laudo.falhas);
        assert_eq!(imagem(&laudo, MINIATURA), ["mostra a mesma imagem"], "{componentes} componentes");
        // Com uma tarja posta depois, a miniatura continua mostrando o que havia.
        let tarjada = codificar_com(&pagina_de_texto(true), 816, 1056, 40, componentes);
        let laudo = laudo_de("t.jpg", &com_miniatura(&tarjada, &miniatura_de(&pagina_de_texto(false), componentes)));
        assert!(alertas(&laudo).contains(&DIFERENTE), "{componentes} componentes: {:?}", imagem(&laudo, MINIATURA));
    }
}

#[test]
fn figura_de_dentro_com_miniatura_antiga_sobe_um_alerta() {
    let limpa = codificar(&cena(160, 120, false, false), 160, 120, 70);
    let figura = com_miniatura(&codificar(&cena(640, 480, true, false), 640, 480, 90), &limpa);
    let laudo = laudo_de("p.zip", &zip(&[("foto.jpg", &figura)]));
    assert_eq!(alertas(&laudo), ["Entrada do compactado: A miniatura da foto não é igual à imagem"]);
    assert_eq!(laudo.alertas[0].detalhe.as_deref(), Some("foto.jpg"));
    assert!(laudo.para_fora().alertas[0].detalhe.is_none());
}

#[test]
fn outro_arquivo_depois_do_fim_avisa_e_preenchimento_nao() {
    let segredo = zip(&[("gabarito.txt", b"1-b 2-c")]);
    let com = |extra: &[u8]| [&foto()[..], extra].concat();
    let laudo = laudo_de("f.jpg", &com(&segredo));
    assert_eq!(alertas(&laudo), ["Há outro arquivo depois do fim da imagem"]);
    assert_eq!(imagem(&laudo, "O que há depois do fim"), ["um arquivo ZIP"]);
    // O que foi colado também é examinado.
    assert!(laudo.filhos.iter().any(|f| f.tipo == "ZIP"), "{:?}", laudo.filhos);

    for (nome, extra) in [("zeros.jpg", vec![0; 500]), ("mpf.jpg", foto()), ("video.jpg", b"\0\0\0\x18ftypmp42resto".to_vec())] {
        let laudo = laudo_de(nome, &com(&extra));
        assert!(alertas(&laudo).is_empty(), "{nome}: {:?}", alertas(&laudo));
        // O número sai com separador de milhar.
        assert_eq!(imagem(&laudo, "Bytes depois do fim da imagem")[0].replace('.', ""), extra.len().to_string(), "{nome}");
    }
    let laudo = laudo_de("limpa.jpg", &foto());
    assert!(imagem(&laudo, "Bytes depois do fim da imagem").is_empty() && alertas(&laudo).is_empty());

    let png = [crate::imagens::png(), segredo].concat();
    assert_eq!(alertas(&laudo_de("f.png", &png)), ["Há outro arquivo depois do fim da imagem"]);
}

#[test]
fn blocos_do_jpeg_dizem_qualidade_modo_e_amostragem() {
    let laudo = laudo_de("q.jpg", &foto());
    assert_eq!(imagem(&laudo, "Qualidade JPEG (tabelas padrão IJG)"), ["90"]);
    assert_eq!(imagem(&laudo, "Codificação JPEG"), ["sequencial"]);
    assert_eq!(imagem(&laudo, "Amostragem de cor"), ["tons de cinza"]);

    // Só os blocos que dizem o modo e a amostragem: três componentes, o primeiro 2×2.
    let mut cabecalhos = vec![0xFF, 0xD8, 0xFF, 0xDB, 0x00, 0x43, 0x00];
    cabecalhos.extend(tabela(75));
    cabecalhos.extend([0xFF, 0xC2, 0x00, 0x11, 8, 0, 64, 0, 64, 3, 1, 0x22, 0, 2, 0x11, 0, 3, 0x11, 0]);
    cabecalhos.extend([0xFF, 0xDA, 0x00, 0x02, 0xAB, 0xFF, 0x00, 0xFF, 0xD9]);
    let laudo = laudo_de("p.jpg", &cabecalhos);
    assert_eq!(imagem(&laudo, "Codificação JPEG"), ["progressiva"]);
    assert_eq!(imagem(&laudo, "Amostragem de cor"), ["4:2:0"]);
    assert_eq!(imagem(&laudo, "Qualidade JPEG (tabelas padrão IJG)"), ["75"]);
    assert!(falhas(&laudo, "imagem").is_empty(), "{:?}", laudo.falhas);

    let cortado = &foto()[..600];
    assert_eq!(falhas(&laudo_de("c.jpg", cortado), "imagem").len(), 1);
}

#[test]
fn nome_no_padrao_de_mensageiro_ou_captura() {
    let dados = |nome: &str| {
        let laudo = laudo_de(nome, b"qualquer");
        let origem = laudo.secoes.iter().flat_map(|s| &s.dados).filter(|d| d.fonte == "Padrão do nome do arquivo");
        origem.map(|d| if let Valor::Data { data } = d.valor { data.local.to_string() } else { d.valor.to_string() }).collect::<Vec<_>>()
    };
    assert_eq!(dados("IMG-20240305-WA0012.jpg"), ["WhatsApp no Android", "2024-03-05T00:00:00"]);
    assert_eq!(dados("WhatsApp Image 2024-03-05 at 14.07.09.jpeg"), ["WhatsApp no computador ou na web", "2024-03-05T14:07:09"]);
    assert_eq!(dados("Captura de tela 2024-03-05 140709.png"), ["Captura de tela do Windows", "2024-03-05T14:07:09"]);
    assert_eq!(dados("Screenshot_20240305-140709_Chrome.jpg"), ["Captura de tela do Android", "2024-03-05T14:07:09"]);
    assert_eq!(dados("photo_2024-03-05_14-07-09.jpg"), ["Telegram no computador", "2024-03-05T14:07:09"]);
    // Data impossível não vira data, e nome comum não vira nada.
    assert_eq!(dados("IMG-20241399-WA0001.jpg"), ["WhatsApp no Android"]);
    for nome in ["IMG-prova.jpg", "IMG_20240305.jpg", "relatorio-wa.pdf", "Captura de tela.png"] {
        assert!(dados(nome).is_empty(), "{nome}");
    }
}
