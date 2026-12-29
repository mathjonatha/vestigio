//! Assinaturas que o `infer` não cobre.

/// Quantos bytes há antes de `%PDF-`, se o cabeçalho estiver no primeiro KiB.
pub(crate) fn posicao_do_pdf(inicio: &[u8]) -> Option<usize> {
    if inicio.starts_with(b"PK") {
        return None;
    }
    inicio[..inicio.len().min(1024)].windows(5).position(|j| j == b"%PDF-")
}

pub(crate) fn e_bigtiff(inicio: &[u8]) -> bool {
    inicio.starts_with(b"II+\0\x08\0") || inicio.starts_with(b"MM\0+\0\x08")
}

/// Caixa `ftyp` com uma marca de HEIF como principal ou compatível.
pub(crate) fn e_heif(inicio: &[u8]) -> bool {
    const MARCAS: &[&[u8]] = &[b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx", b"mif1", b"msf1"];
    if inicio.get(4..8) != Some(b"ftyp") {
        return false;
    }
    let tamanho = inicio.first_chunk::<4>().map_or(0, |t| u32::from_be_bytes(*t) as usize);
    let caixa = &inicio[8..tamanho.clamp(8, inicio.len())];
    // Marca principal, versão (pulada) e as compatíveis.
    caixa.chunks(4).enumerate().any(|(i, marca)| i != 1 && MARCAS.contains(&marca))
}

/// MP3 sem a etiqueta ID3: quadros de áudio em sequência desde o início.
pub(crate) fn e_mp3(inicio: &[u8]) -> bool {
    let Some(primeiro) = quadro(inicio) else { return false };
    let mut posicao = primeiro.tamanho;
    let mut quadros = 1;
    while quadros < 3 {
        match inicio.get(posicao..).and_then(quadro) {
            Some(q) if q.familia == primeiro.familia => {
                posicao += q.tamanho;
                quadros += 1;
            }
            // Um cabeçalho diferente onde deveria haver outro quadro.
            _ if inicio.len() >= posicao + 4 => return false,
            // O trecho lido acabou: dois quadros em sequência bastam.
            _ => break,
        }
    }
    quadros >= 2
}

struct Quadro {
    tamanho: usize,
    /// Versão, camada e taxa de amostragem, que não mudam entre quadros.
    familia: (u8, u8),
}

/// Um cabeçalho de quadro MPEG camada III.
fn quadro(bytes: &[u8]) -> Option<Quadro> {
    let &[0xFF, b1, b2, _] = bytes.first_chunk::<4>()? else { return None };
    let versao = (b1 >> 3) & 3;
    if b1 & 0xE0 != 0xE0 || versao == 1 || (b1 >> 1) & 3 != 1 {
        return None;
    }
    const V1: [u32; 14] = [32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320];
    const V2: [u32; 14] = [8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160];
    let taxas = if versao == 3 { V1 } else { V2 };
    let kbps = *taxas.get(usize::from(b2 >> 4).checked_sub(1)?)?;
    let base = *[44_100, 48_000, 32_000].get(usize::from((b2 >> 2) & 3))?;
    let (amostragem, coeficiente) = match versao {
        3 => (base, 144),
        2 => (base / 2, 72),
        _ => (base / 4, 72),
    };
    let tamanho = (coeficiente * kbps * 1000 / amostragem) as usize + usize::from((b2 >> 1) & 1);
    Some(Quadro { tamanho, familia: (b1 & 0xFE, b2 & 0x0C) })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn quadros(n: usize) -> Vec<u8> {
        // MPEG 1, camada III, 128 kbps, 44,1 kHz: 417 bytes por quadro.
        let mut um = vec![0xFF, 0xFB, 0x90, 0x00];
        um.resize(417, 0);
        um.repeat(n)
    }

    #[test]
    fn mp3_precisa_de_mais_de_um_quadro() {
        assert!(e_mp3(&quadros(3)));
        assert!(e_mp3(&quadros(2)));
        assert!(!e_mp3(&quadros(1)));
        assert!(!e_mp3(&[&quadros(1)[..], &[0; 500]].concat()));
        assert!(!e_mp3(b"\xFF\xFEt\0e\0x\0t\0"));
    }

    #[test]
    fn reconhece_heif_bigtiff_e_pdf_deslocado() {
        assert!(e_heif(b"\0\0\0\x14ftyphevc\0\0\0\0\0\0\0\0"));
        assert!(e_heif(b"\0\0\0\x18ftypisom\0\0\0\0isomheic"));
        assert!(!e_heif(b"\0\0\0\x14ftypisom\0\0\0\0isom"));
        assert!(e_bigtiff(b"MM\0+\0\x08\0\0"));
        assert_eq!(posicao_do_pdf(b"\xEF\xBB\xBF%PDF-1.3"), Some(3));
        assert_eq!(posicao_do_pdf(b"PK\x03\x04%PDF-"), None);
    }
}
