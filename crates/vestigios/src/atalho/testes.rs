use super::*;

/// Um `.lnk` montado conforme a especificação.
pub(crate) struct Modelo<'a> {
    pub caminho: &'a str,
    pub tamanho: u32,
    pub rotulo: &'a str,
    pub computador: &'a str,
}

pub(crate) fn montar(m: &Modelo) -> Vec<u8> {
    let largo = |t: &str| t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
    let mut volume = Vec::new();
    let rotulo = largo(m.rotulo);
    for v in [20 + rotulo.len() as u32, 2, 0x1234_ABCD, 0x14, 20] {
        volume.extend(v.to_le_bytes());
    }
    volume.extend(rotulo);
    const CABECALHO_DA_INFORMACAO: u32 = 0x24;
    let caminho_em = CABECALHO_DA_INFORMACAO + volume.len() as u32;
    let caminho = largo(m.caminho);
    let fim_em = caminho_em + caminho.len() as u32;
    let mut informacao = Vec::new();
    for v in [fim_em + 2, CABECALHO_DA_INFORMACAO, 1, CABECALHO_DA_INFORMACAO, 0, 0, 0, caminho_em, fim_em] {
        informacao.extend(v.to_le_bytes());
    }
    informacao.extend(volume);
    informacao.extend(caminho);
    informacao.extend([0, 0]);

    let mut b = (CABECALHO as u32).to_le_bytes().to_vec();
    b.extend(CLASSE);
    b.extend((TEM_INFORMACAO | UNICODE).to_le_bytes());
    b.extend(0u32.to_le_bytes());
    // 01/03/2026 12:00 UTC.
    for _ in 0..3 {
        b.extend(134_168_400_000_000_000u64.to_le_bytes());
    }
    b.extend(m.tamanho.to_le_bytes());
    b.resize(CABECALHO, 0);
    b.extend(informacao);
    let mut rastreio = Vec::new();
    for v in [0x60u32, RASTREIO, 0x58, 0] {
        rastreio.extend(v.to_le_bytes());
    }
    let mut nome = m.computador.as_bytes().to_vec();
    nome.resize(16, 0);
    rastreio.extend(nome);
    rastreio.resize(80, 0);
    // Identificador de nascimento, versão 1, com o endereço no fim.
    rastreio.extend([0, 0, 0, 0, 0, 0, 0, 0x10, 0, 0, 0xAA, 0xBB, 0xCC, 0x01, 0x02, 0x03]);
    rastreio.resize(0x60, 0);
    b.extend(rastreio);
    b.extend(0u32.to_le_bytes());
    b
}

#[test]
fn le_caminho_volume_e_computador() {
    let modelo = Modelo { caminho: r"E:\provas\ata ção.pdf", tamanho: 1234, rotulo: "PENDRIVE", computador: "SALA-3" };
    let atalho = ler(&montar(&modelo)).unwrap();
    assert_eq!(atalho.caminho.as_deref(), Some(modelo.caminho));
    assert_eq!((atalho.tamanho, atalho.tipo_de_unidade, atalho.serie), (1234, Some(2), Some(0x1234_ABCD)));
    assert_eq!((atalho.rotulo.as_deref(), atalho.computador.as_deref()), (Some("PENDRIVE"), Some("SALA-3")));
    assert_eq!(atalho.placa.as_deref(), Some("AA:BB:CC:01:02:03"));
}

#[test]
fn lixo_e_corte_nao_derrubam() {
    let bom = montar(&Modelo { caminho: r"C:\a.pdf", tamanho: 1, rotulo: "x", computador: "y" });
    assert!(ler(b"nao e um atalho").is_none());
    for fim in 0..bom.len() {
        let _ = ler(&bom[..fim]);
    }
    for i in CABECALHO..bom.len() {
        let mut ruim = bom.clone();
        ruim[i] = 0xFF;
        let _ = ler(&ruim);
    }
}
