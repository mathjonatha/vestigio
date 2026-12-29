//! O contêiner OLE (CFB) da Microsoft guarda DOC, XLS, PPT, MSG, MSI e os documentos
//! com senha. A assinatura é a mesma para todos: o que os separa é o diretório interno.

use std::collections::HashSet;
use std::io::{self, Read, Seek, SeekFrom};

use crate::amostra::Amostra;

const ASSINATURA: &[u8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1";
/// Setores de diretório lidos; cada um tem pelo menos quatro entradas.
const MAX_SETORES: usize = 4096;
/// Identificador da raiz de um pacote do Windows Installer.
const MSI: [u8; 16] = [0x84, 0x10, 0x0C, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ole {
    Word,
    Excel,
    PowerPoint,
    /// Documento do Office atual protegido por senha.
    Cifrado,
    Mensagem,
    Instalador,
    /// Não deu para saber o que há dentro.
    Outro,
}

pub(crate) fn e_ole(inicio: &[u8]) -> bool {
    inicio.starts_with(ASSINATURA)
}

/// Um diretório ilegível não é erro: o contêiner só fica sem classificação.
pub(crate) fn classificar(amostra: &Amostra) -> Ole {
    amostra.abrir_leitura().and_then(|mut f| ler(&mut f)).unwrap_or(Ole::Outro)
}

struct Entrada {
    nome: String,
    classe: [u8; 16],
    esquerda: u32,
    direita: u32,
    filho: u32,
}

fn u32_em(bytes: &[u8], em: usize) -> u32 {
    bytes.get(em..em + 4).and_then(|b| b.try_into().ok()).map_or(u32::MAX, u32::from_le_bytes)
}

fn ler(arquivo: &mut (impl Read + Seek)) -> io::Result<Ole> {
    let invalido = || io::Error::from(io::ErrorKind::InvalidData);
    let mut cabecalho = [0; 512];
    arquivo.read_exact(&mut cabecalho)?;
    let tamanho: usize = match cabecalho.get(0x1E..0x20) {
        Some([9, 0]) => 512,
        Some([12, 0]) => 4096,
        _ => return Err(invalido()),
    };
    // O setor 0 vem depois do cabeçalho, que ocupa um setor.
    let posicao = |setor: u32| (u64::from(setor) + 1) * tamanho as u64;

    let mut entradas = Vec::new();
    let mut visitados = HashSet::new();
    let mut setor = u32_em(&cabecalho, 0x30);
    // Os valores do fim da faixa marcam fim de cadeia e setor livre.
    while setor < 0xFFFF_FFFA {
        if !visitados.insert(setor) || visitados.len() > MAX_SETORES {
            return Err(invalido());
        }
        let mut bloco = vec![0; tamanho];
        arquivo.seek(SeekFrom::Start(posicao(setor)))?;
        arquivo.read_exact(&mut bloco)?;
        entradas.extend(bloco.as_chunks::<128>().0.iter().map(entrada));

        // O próximo setor da cadeia está na tabela de alocação.
        let por_setor = tamanho as u32 / 4;
        let indice = (setor / por_setor) as usize;
        // Além das 109 posições do cabeçalho o diretório não chega em arquivo legítimo.
        if indice >= 109 {
            return Err(invalido());
        }
        let tabela = u32_em(&cabecalho, 0x4C + indice * 4);
        let mut proximo = [0; 4];
        arquivo.seek(SeekFrom::Start(posicao(tabela) + u64::from(setor % por_setor) * 4))?;
        arquivo.read_exact(&mut proximo)?;
        setor = u32::from_le_bytes(proximo);
    }
    classificar_entradas(&entradas).ok_or_else(invalido)
}

fn entrada(bytes: &[u8; 128]) -> Entrada {
    let comprimento = usize::from(u16::from_le_bytes([bytes[0x40], bytes[0x41]])).min(64);
    let unidades: Vec<u16> = bytes[..comprimento.saturating_sub(2)].as_chunks::<2>().0.iter().map(|p| u16::from_le_bytes(*p)).collect();
    let mut classe = [0; 16];
    classe.copy_from_slice(&bytes[0x50..0x60]);
    Entrada {
        nome: String::from_utf16_lossy(&unidades),
        classe,
        esquerda: u32_em(bytes, 0x44),
        direita: u32_em(bytes, 0x48),
        filho: u32_em(bytes, 0x4C),
    }
}

/// Só os filhos diretos da raiz contam: um documento do Word embutido numa planilha
/// não faz dela um documento do Word.
fn classificar_entradas(entradas: &[Entrada]) -> Option<Ole> {
    let raiz = entradas.first()?;
    let mut nomes = HashSet::new();
    let mut visitadas = HashSet::new();
    let mut pilha = vec![raiz.filho];
    while let Some(i) = pilha.pop() {
        let Some(e) = entradas.get(i as usize) else { continue };
        if visitadas.insert(i) {
            nomes.insert(e.nome.as_str());
            pilha.extend([e.esquerda, e.direita]);
        }
    }
    // A norma compara os nomes sem diferenciar maiúsculas.
    let tem = |nome: &str| nomes.iter().any(|n| n.eq_ignore_ascii_case(nome));
    Some(if tem("EncryptedPackage") {
        Ole::Cifrado
    } else if tem("WordDocument") {
        Ole::Word
    } else if tem("Workbook") || tem("Book") {
        Ole::Excel
    } else if tem("PowerPoint Document") {
        Ole::PowerPoint
    } else if tem("__properties_version1.0") {
        Ole::Mensagem
    } else if raiz.classe == MSI {
        Ole::Instalador
    } else {
        Ole::Outro
    })
}
