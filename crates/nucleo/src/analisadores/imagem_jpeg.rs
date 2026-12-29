//! Os blocos de um JPEG: tabelas de quantização, amostragem de cor, modo e onde ele
//! acaba. Dão pista de como foi gravado por último, nunca de quem.

use crate::{Dado, Fixo, Valor};

const FONTE: &str = "Blocos do JPEG";

/// Tabelas padrão da norma (anexo K), que o IJG escala pela qualidade.
const LUMINANCIA: [u16; 64] = [
    16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56, 14, 17, 22, 29, 51, 87, 80, 62, 18, 22,
    37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113, 92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99,
];
/// A posição, na tabela, de cada valor na ordem em zigue-zague do arquivo.
const ZIGUEZAGUE: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56,
    57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

#[derive(Default)]
pub(super) struct Jpeg {
    /// A tabela 0, a do brilho, na ordem do arquivo.
    tabela: Option<[u16; 64]>,
    progressivo: bool,
    /// Amostragem do primeiro componente e quantos componentes há.
    amostragem: Option<(u8, u8, u8)>,
    /// Posição logo depois do marcador de fim.
    pub fim: Option<usize>,
}

/// Percorre os blocos até o fim da imagem. `None` quando a estrutura se perde antes.
pub(super) fn ler(bytes: &[u8]) -> Option<Jpeg> {
    let mut jpeg = Jpeg::default();
    let mut p = 2;
    loop {
        if *bytes.get(p)? != 0xFF {
            return None;
        }
        let marcador = *bytes.get(p + 1)?;
        match marcador {
            0xFF => p += 1,
            0xD9 => {
                jpeg.fim = Some(p + 2);
                return Some(jpeg);
            }
            0x01 | 0xD0..=0xD8 => p += 2,
            _ => {
                let tamanho = usize::from(u16::from_be_bytes(bytes.get(p + 2..p + 4)?.try_into().ok()?));
                let corpo = bytes.get(p + 4..p + 2 + tamanho)?;
                match marcador {
                    0xDB => tabelas(corpo, &mut jpeg),
                    0xC0..=0xC2 => {
                        jpeg.progressivo = marcador == 0xC2;
                        let componentes = *corpo.get(5)?;
                        let hv = *corpo.get(7)?;
                        jpeg.amostragem = Some((hv >> 4, hv & 15, componentes));
                    }
                    _ => {}
                }
                p += 2 + tamanho;
                if marcador == 0xDA {
                    p = fim_dos_dados(bytes, p)?;
                }
            }
        }
    }
}

/// Os dados comprimidos vão até o primeiro marcador que não seja preenchimento (FF00) nem
/// reinício (FFD0 a FFD7).
fn fim_dos_dados(bytes: &[u8], mut p: usize) -> Option<usize> {
    loop {
        p += bytes.get(p..)?.iter().position(|&b| b == 0xFF)?;
        match *bytes.get(p + 1)? {
            0x00 | 0xD0..=0xD7 => p += 2,
            0xFF => p += 1,
            _ => return Some(p),
        }
    }
}

fn tabelas(mut corpo: &[u8], jpeg: &mut Jpeg) {
    while let Some((&tipo, resto)) = corpo.split_first() {
        let largura = if tipo >> 4 == 0 { 1 } else { 2 };
        let Some(valores) = resto.get(..64 * largura) else { return };
        if tipo & 15 == 0 {
            let mut tabela = [0; 64];
            for (destino, v) in tabela.iter_mut().zip(valores.chunks_exact(largura)) {
                *destino = v.iter().fold(0, |n, &b| n << 8 | u16::from(b));
            }
            jpeg.tabela = Some(tabela);
        }
        corpo = &resto[64 * largura..];
    }
}

/// A qualidade, quando a tabela é exatamente a do IJG para ela.
fn qualidade(tabela: &[u16; 64]) -> Option<u32> {
    (1..=100u32).find(|&q| {
        let escala = if q < 50 { 5000 / q } else { 200 - 2 * q };
        tabela.iter().enumerate().all(|(i, &v)| u32::from(v) == ((u32::from(LUMINANCIA[ZIGUEZAGUE[i]]) * escala + 50) / 100).clamp(1, 255))
    })
}

impl Jpeg {
    pub fn dados(&self) -> Vec<Dado> {
        let mut dados = Vec::new();
        if let Some(tabela) = &self.tabela {
            match qualidade(tabela) {
                Some(q) => {
                    let valor = Valor::Numero { numero: q.into() };
                    dados.push(Dado::fato("Qualidade JPEG (tabelas padrão IJG)", valor, FONTE));
                }
                None => {
                    let valor = "próprias do programa ou aparelho, fora do padrão IJG";
                    dados.push(Dado::fato("Tabelas de quantização", valor, FONTE));
                }
            }
        }
        dados.push(Dado::fato("Codificação JPEG", if self.progressivo { "progressiva" } else { "sequencial" }, FONTE));
        let cor = self.amostragem.map(|amostragem| match amostragem {
            (_, _, 1) => "tons de cinza",
            (1, 1, _) => "4:4:4",
            (2, 1, _) => "4:2:2",
            (2, 2, _) => "4:2:0",
            _ => "outra",
        });
        if let Some(cor) = cor {
            dados.push(Dado::fato("Amostragem de cor", Fixo::from(cor), FONTE));
        }
        dados
    }
}
