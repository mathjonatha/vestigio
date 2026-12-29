//! O formato dos atalhos `.lnk` (MS-SHLLINK), só o que diz de onde e quando.

use crate::bytes::{ansi, u16_em, u32_em, u64_em, utf16};

const CABECALHO: usize = 0x4C;
const CLASSE: [u8; 16] = [0x01, 0x14, 0x02, 0x00, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];
const TEM_LISTA: u32 = 0x1;
const TEM_INFORMACAO: u32 = 0x2;
/// Nome, caminho relativo, pasta de trabalho, argumentos e ícone.
const TEXTOS: [u32; 5] = [0x4, 0x8, 0x10, 0x20, 0x40];
const UNICODE: u32 = 0x80;
const RASTREIO: u32 = 0xA000_0003;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Atalho {
    /// Datas do alvo quando o atalho foi gravado, em FILETIME.
    pub criado: u64,
    pub acessado: u64,
    pub modificado: u64,
    /// Tamanho do alvo (os 32 bits de baixo, que é o que o formato guarda).
    pub tamanho: u32,
    pub caminho: Option<String>,
    pub tipo_de_unidade: Option<u32>,
    pub serie: Option<u32>,
    pub rotulo: Option<String>,
    pub compartilhamento: Option<String>,
    pub computador: Option<String>,
    /// O endereço de placa de rede que o identificador do arquivo de origem traz.
    pub placa: Option<String>,
}

/// `None` se não é um atalho ou está cortado antes do que se lê.
pub fn ler(b: &[u8]) -> Option<Atalho> {
    if u32_em(b, 0)? as usize != CABECALHO || b.get(4..20)? != CLASSE {
        return None;
    }
    let marcas = u32_em(b, 0x14)?;
    let mut atalho = Atalho {
        criado: u64_em(b, 0x1C)?,
        acessado: u64_em(b, 0x24)?,
        modificado: u64_em(b, 0x2C)?,
        tamanho: u32_em(b, 0x34)?,
        ..Atalho::default()
    };
    let mut em = CABECALHO;
    if marcas & TEM_LISTA != 0 {
        em = em.checked_add(2 + usize::from(u16_em(b, em)?))?;
    }
    if marcas & TEM_INFORMACAO != 0 {
        let tamanho = u32_em(b, em)? as usize;
        informacao(b.get(em..em.checked_add(tamanho)?)?, &mut atalho);
        em += tamanho;
    }
    for marca in TEXTOS {
        if marcas & marca != 0 {
            let letras = usize::from(u16_em(b, em)?);
            em = em.checked_add(2 + letras * if marcas & UNICODE != 0 { 2 } else { 1 })?;
        }
    }
    extras(b.get(em..).unwrap_or_default(), &mut atalho);
    Some(atalho)
}

/// A parte `LinkInfo`: a unidade, o caminho local e o compartilhamento.
fn informacao(b: &[u8], atalho: &mut Atalho) {
    let campo = |em| u32_em(b, em).map(|v| v as usize);
    let (Some(cabecalho), Some(marcas)) = (campo(4), u32_em(b, 8)) else { return };
    // Com o cabeçalho maior há também os textos em UTF-16, que valem mais.
    let largo = |em: usize| (cabecalho >= 0x24).then(|| campo(em)).flatten().filter(|&p| p > 0).and_then(|p| b.get(p..)).map(utf16);
    let curto = |em: usize| campo(em).filter(|&p| p > 0).and_then(|p| b.get(p..)).map(ansi);
    let fim = largo(0x20).or_else(|| curto(0x18)).unwrap_or_default();
    if marcas & 1 != 0 {
        atalho.caminho = largo(0x1C).or_else(|| curto(0x10)).map(|base| base + &fim).filter(|c| !c.is_empty());
        if let Some(volume) = campo(0x0C).and_then(|p| b.get(p..)) {
            atalho.tipo_de_unidade = u32_em(volume, 4);
            atalho.serie = u32_em(volume, 8);
            let rotulo = match u32_em(volume, 12) {
                Some(0x14) => u32_em(volume, 16).and_then(|p| volume.get(p as usize..)).map(utf16),
                Some(p) => volume.get(p as usize..).map(ansi),
                None => None,
            };
            atalho.rotulo = rotulo.filter(|r| !r.is_empty());
        }
    }
    if marcas & 2 != 0
        && let Some(rede) = campo(0x14).and_then(|p| b.get(p..))
    {
        let nome = u32_em(rede, 8).and_then(|p| rede.get(p as usize..)).map(ansi).filter(|n| !n.is_empty());
        if atalho.caminho.is_none() {
            atalho.caminho = nome.as_ref().map(|n| if fim.is_empty() { n.clone() } else { format!("{n}\\{fim}") });
        }
        atalho.compartilhamento = nome;
    }
}

/// Os blocos do fim; só interessa o de rastreio, com o nome do computador.
fn extras(mut b: &[u8], atalho: &mut Atalho) {
    while let (Some(tamanho), Some(assinatura)) = (u32_em(b, 0), u32_em(b, 4)) {
        let tamanho = tamanho as usize;
        if tamanho < 8 || tamanho > b.len() {
            return;
        }
        if assinatura == RASTREIO && tamanho >= 0x60 {
            atalho.computador = b.get(16..32).map(ansi).filter(|n| !n.is_empty());
            // O identificador de nascimento do arquivo (versão 1) termina no endereço.
            atalho.placa = b
                .get(80..96)
                .filter(|g| g[7] >> 4 == 1 && g[10..16].iter().any(|&x| x != 0))
                .map(|g| g[10..16].iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(":"));
        }
        b = &b[tamanho..];
    }
}

#[cfg(test)]
pub(crate) mod testes;
