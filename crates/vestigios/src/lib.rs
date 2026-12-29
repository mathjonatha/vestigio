//! O que este computador guarda sobre um arquivo: atalhos recentes e listas de atalhos,
//! Lixeira e registro de impressão. Só roda a pedido do usuário, só lê, e só devolve o
//! que casa com o arquivo analisado. Tudo o que se lê aqui é hostil: quem chama roda no
//! processo isolado.
//!
//! Nada disto prova cópia ou envio: abrir, imprimir e apagar não dizem quem fez.

mod atalho;
mod bytes;
mod impressao;
mod listas;
mod lixeira;
mod locais;
mod rastreio;
mod solto;

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use nucleo::{
    CONSULTA_DE_ATALHOS, CONSULTA_DE_IMPRESSAO, CONSULTA_DE_LIXEIRA, Certeza, Consulta, Dado, Data, FONTE_ATALHO,
    FONTE_DA_CONSULTA_DE_VESTIGIOS, FONTE_IMPRESSAO, FONTE_LISTA_DE_ATALHOS, FONTE_LIXEIRA, Falha, Fixo, ITENS_RECENTES, Parte, Valor,
};

pub use atalho::{Atalho, ler as ler_atalho};
pub use locais::{Impressao, Locais};
pub use rastreio::Rastreio;
pub use solto::do_arquivo;

const ANALISADOR: &str = "vestígios deste computador";
/// Atalhos, listas e registros da Lixeira examinados, no máximo.
const MAX_ARQUIVOS: usize = 20_000;
const MAX_BYTES: u64 = 16 * 1024 * 1024;
/// Correspondências descritas de cada origem.
const MAX_ACHADOS: usize = 20;
/// O nome que o Windows anota quando não guarda o do documento.
const SEM_NOME: &str = "Print Document";

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Forca {
    Caminho,
    NomeETamanho,
    /// Só na impressão: o registro não guarda tamanho do arquivo.
    Nome,
}

impl Forca {
    fn frase(self) -> &'static str {
        match self {
            Self::Caminho => "Mesmo caminho (correspondência forte)",
            Self::NomeETamanho => "Mesmo nome e tamanho, em outro caminho (correspondência fraca: pode ser outro arquivo)",
            Self::Nome => "Só o mesmo nome de documento (correspondência fraca: pode ser outro arquivo)",
        }
    }
}

/// O arquivo que se procura.
struct Procurado {
    caminho: String,
    nome: String,
    tamanho: Option<u64>,
}

fn simples(caminho: &str) -> String {
    caminho.strip_prefix(r"\\?\").unwrap_or(caminho).replace('/', "\\").to_lowercase()
}

fn nome_de(caminho: &str) -> &str {
    caminho.rsplit(['\\', '/']).next().unwrap_or(caminho)
}

impl Procurado {
    /// Pelo caminho; sem ele, pelo nome e tamanho juntos. Só o nome não basta.
    /// `mascara`: os bits do tamanho que o formato guarda.
    fn casar(&self, caminho: &str, tamanho: u64, mascara: u64) -> Option<Forca> {
        if simples(caminho) == self.caminho {
            return Some(Forca::Caminho);
        }
        let igual = nome_de(&simples(caminho)) == self.nome && self.tamanho.is_some_and(|t| t & mascara == tamanho);
        igual.then_some(Forca::NomeETamanho)
    }
}

/// Um achado de uma origem: os campos dele, já sem o número.
struct Achado {
    forca: Forca,
    quando: Option<Data>,
    fonte: &'static str,
    campos: Vec<(&'static str, Valor)>,
}

/// Procura `arquivo` nos `locais`.
pub fn consultar(locais: &Locais, arquivo: &Path) -> Consulta {
    let absoluto = std::path::absolute(arquivo).unwrap_or_else(|_| arquivo.to_owned());
    let caminho = simples(&absoluto.to_string_lossy());
    let procurado = Procurado { nome: nome_de(&caminho).to_owned(), caminho, tamanho: fs::metadata(&absoluto).ok().map(|m| m.len()) };
    let mut consulta = Consulta::default();
    atalhos(&mut consulta, locais, &procurado);
    lixeiras(&mut consulta, locais, &procurado);
    impressoes(&mut consulta, locais, &procurado);
    consulta
}

/// Os arquivos de `pasta` que o `filtro` aceita.
fn listar(pasta: &Path, filtro: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let itens = fs::read_dir(pasta).into_iter().flatten().filter_map(Result::ok);
    let mut achados: Vec<PathBuf> = itens
        .filter(|i| i.file_type().is_ok_and(|t| t.is_file()) && filtro(&i.file_name().to_string_lossy().to_lowercase()))
        .map(|i| i.path())
        .take(MAX_ARQUIVOS)
        .collect();
    achados.sort();
    achados
}

fn ler_bytes(arquivo: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(arquivo).ok()?.take(MAX_BYTES).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// Onde o atalho diz que o arquivo estava.
fn unidade(atalho: &Atalho) -> Vec<(&'static str, Valor)> {
    let mut campos = Vec::new();
    let tipo = atalho.tipo_de_unidade.map(|t| match t {
        2 => "pendrive ou cartão",
        3 => "disco fixo",
        4 => "rede",
        5 => "CD ou DVD",
        _ => "unidade de tipo desconhecido",
    });
    if let Some(tipo) = tipo {
        let mut texto = tipo.to_owned();
        if let Some(rotulo) = &atalho.rotulo {
            texto = format!("{texto}, rótulo \"{rotulo}\"");
        }
        if let Some(serie) = atalho.serie {
            texto = format!("{texto}, série {:04X}-{:04X}", serie >> 16, serie & 0xFFFF);
        }
        campos.push(("unidade", Valor::Texto(texto)));
    }
    let extras = [("compartilhamento", &atalho.compartilhamento), ("computador", &atalho.computador), ("placa de rede", &atalho.placa)];
    campos.extend(extras.into_iter().filter_map(|(nome, v)| Some((nome, Valor::Texto(v.clone()?)))));
    campos
}

fn data_de_arquivo(quando: std::io::Result<std::time::SystemTime>) -> Option<Data> {
    bytes::data_de_instante(jiff::Timestamp::try_from(quando.ok()?).ok()?)
}

fn atalhos(consulta: &mut Consulta, locais: &Locais, procurado: &Procurado) {
    let Some(recentes) = &locais.recentes else { return };
    let mut achados = Vec::new();
    let mut entradas_examinadas = 0;
    let atalhos = listar(recentes, |n| n.ends_with(".lnk"));
    for arquivo in &atalhos {
        let Some(atalho) = ler_bytes(arquivo).and_then(|b| atalho::ler(&b)) else { continue };
        entradas_examinadas += 1;
        let Some(caminho) = atalho.caminho.as_deref() else { continue };
        let Some(forca) = procurado.casar(caminho, atalho.tamanho.into(), u64::from(u32::MAX)) else { continue };
        // O Windows cria o atalho na primeira abertura e o regrava na última.
        let Ok(dados) = fs::metadata(arquivo) else { continue };
        let (primeira, ultima) = (data_de_arquivo(dados.created()), data_de_arquivo(dados.modified()));
        let mut campos = vec![("caminho no atalho", Valor::Texto(caminho.to_owned()))];
        campos.extend(primeira.map(|data| ("aberto pela primeira vez", Valor::Data { data })));
        campos.extend(ultima.map(|data| ("aberto por último", Valor::Data { data })));
        campos.extend(unidade(&atalho));
        achados.push(Achado { forca, quando: primeira.or(ultima), fonte: FONTE_ATALHO, campos });
    }
    let listas = listar(&recentes.join("AutomaticDestinations"), |n| n.ends_with(".automaticdestinations-ms"));
    for arquivo in &listas {
        let Some(entradas) = File::open(arquivo).ok().and_then(listas::ler) else { continue };
        entradas_examinadas += entradas.len();
        for entrada in entradas {
            let tamanho = entrada.atalho.tamanho.into();
            let Some(forca) = procurado.casar(&entrada.caminho, tamanho, u64::from(u32::MAX)) else { continue };
            let ultima = bytes::data(entrada.usado);
            let mut campos = vec![("caminho no atalho", Valor::Texto(entrada.caminho.clone()))];
            campos.extend(ultima.map(|data| ("aberto por último", Valor::Data { data })));
            campos.extend(unidade(&entrada.atalho));
            achados.push(Achado { forca, quando: ultima, fonte: FONTE_LISTA_DE_ATALHOS, campos });
        }
    }
    let total = achados.len();
    descrever(consulta, "Atalho", achados);
    let rastreio = locais.rastreio.ler();
    let ressalva = match rastreio {
        Rastreio::Desligado => ". O Windows está com os itens recentes desligados: não achar nada não diz se o arquivo foi aberto",
        Rastreio::ApagadoAoSair => ". O Windows apaga os itens recentes ao sair: não achar nada não diz se o arquivo foi aberto",
        _ if total == 0 => ". Isso não prova que o arquivo não foi aberto: o histórico pode ter sido limpo, e nem todo programa registra",
        _ => "",
    };
    let resultado = Fixo::compor(&[
        &"Feita em ",
        &Fixo::contar(entradas_examinadas, "entrada", "entradas"),
        &" de ",
        &Fixo::contar(atalhos.len() + listas.len(), "atalho ou lista", "atalhos e listas"),
        &": ",
        &Fixo::contar(total, "correspondência", "correspondências"),
        &ressalva,
    ]);
    if matches!(rastreio, Rastreio::Desligado | Rastreio::ApagadoAoSair) {
        let situacao = match rastreio {
            Rastreio::Desligado => "Desligados",
            _ => "Apagados ao sair",
        };
        registrar(consulta, ITENS_RECENTES, situacao.into());
    }
    registrar(consulta, CONSULTA_DE_ATALHOS, resultado);
}

fn lixeiras(consulta: &mut Consulta, locais: &Locais, procurado: &Procurado) {
    if locais.lixeiras.is_empty() {
        return;
    }
    let mut achados = Vec::new();
    let mut examinados = 0;
    for lixeira in &locais.lixeiras {
        // Uma pasta por usuário; as dos outros o Windows não deixa listar.
        let usuarios = fs::read_dir(lixeira).into_iter().flatten().filter_map(Result::ok);
        for usuario in usuarios.filter(|u| u.file_type().is_ok_and(|t| t.is_dir())) {
            for arquivo in listar(&usuario.path(), |n| n.starts_with("$i")) {
                examinados += 1;
                let Some(excluido) = ler_bytes(&arquivo).and_then(|b| lixeira::ler(&b)) else { continue };
                let Some(forca) = procurado.casar(&excluido.caminho, excluido.tamanho, u64::MAX) else { continue };
                let quando = bytes::data(excluido.quando);
                let mut campos = vec![("caminho original", Valor::Texto(excluido.caminho))];
                campos.extend(quando.map(|data| ("data da exclusão", Valor::Data { data })));
                achados.push(Achado { forca, quando, fonte: FONTE_LIXEIRA, campos });
            }
        }
    }
    let total = achados.len();
    descrever(consulta, "Excluído", achados);
    let resultado = Fixo::compor(&[
        &"Feita em ",
        &Fixo::contar(examinados, "registro", "registros"),
        &" da Lixeira: ",
        &Fixo::contar(total, "correspondência", "correspondências"),
        &". Esvaziar a Lixeira apaga esses registros",
    ]);
    registrar(consulta, CONSULTA_DE_LIXEIRA, resultado);
}

fn impressoes(consulta: &mut Consulta, locais: &Locais, procurado: &Procurado) {
    let lido = match &locais.impressao {
        Impressao::Nenhuma => return,
        Impressao::Sistema => impressao::do_sistema(),
        Impressao::Arquivo { ligado, xml } => {
            ler_bytes(xml).map(|b| (*ligado, String::from_utf8_lossy(&b).into_owned())).ok_or("o arquivo de eventos não pôde ser lido")
        }
    };
    let (ligado, xml) = match lido {
        Ok(lido) => lido,
        Err(motivo) => {
            consulta.falhas.push(Falha::nova(ANALISADOR, motivo));
            return;
        }
    };
    let eventos = impressao::ler(&xml);
    let sem_nome = eventos.iter().filter(|e| e.documento == SEM_NOME).count();
    let mut achados = Vec::new();
    for evento in &eventos {
        let documento = simples(&evento.documento);
        // Vários programas anotam "Programa - nome do arquivo".
        let pelo_nome = documento == procurado.nome || documento.ends_with(&format!(" - {}", procurado.nome));
        let forca = match () {
            () if documento == procurado.caminho => Forca::Caminho,
            () if pelo_nome => Forca::Nome,
            () => continue,
        };
        let quando = evento.quando.parse().ok().and_then(bytes::data_de_instante);
        let mut campos = vec![("documento anotado", Valor::Texto(evento.documento.clone()))];
        campos.extend(quando.map(|data| ("quando", Valor::Data { data })));
        for (nome, valor) in [("impressora", &evento.impressora), ("páginas", &evento.paginas), ("usuário", &evento.usuario)] {
            campos.push((nome, Valor::Texto(valor.clone())));
        }
        achados.push(Achado { forca, quando, fonte: FONTE_IMPRESSAO, campos });
    }
    let total = achados.len();
    descrever(consulta, "Impressão", achados);
    let resultado = if !ligado && eventos.is_empty() {
        "Desligado neste computador: nada do que é impresso fica anotado. Para passar a anotar: Visualizador de Eventos > \
         Logs de Aplicativos e Serviços > Microsoft > Windows > PrintService > Operacional > Habilitar log (pede \
         administrador). O app não liga nada"
            .into()
    } else {
        let estado: &dyn Parte = if ligado { &"Feita em " } else { &"Registro desligado agora; feita no que sobrou, " };
        Fixo::compor(&[
            estado,
            &Fixo::contar(eventos.len(), "impressão", "impressões"),
            &": ",
            &Fixo::contar(total, "correspondência", "correspondências"),
            &". ",
            &sem_nome,
            &" sem o nome do documento (o Windows só o guarda se a política de grupo permitir)",
        ])
    };
    registrar(consulta, CONSULTA_DE_IMPRESSAO, resultado);
}

/// Numera os achados, os mais fortes e mais recentes primeiro.
fn descrever(consulta: &mut Consulta, rotulo: &'static str, mut achados: Vec<Achado>) {
    achados.sort_by(|a, b| a.forca.cmp(&b.forca).then_with(|| b.quando.map(|d| d.local).cmp(&a.quando.map(|d| d.local))));
    for (i, achado) in achados.into_iter().take(MAX_ACHADOS).enumerate() {
        let numero = i + 1;
        let campo = |nome: &'static str| Fixo::compor(&[&rotulo, &" ", &numero, &": ", &nome]);
        let como = ("correspondência", Valor::Texto(achado.forca.frase().to_owned()));
        for (nome, valor) in std::iter::once(como).chain(achado.campos) {
            consulta.dados.push(Dado { campo: campo(nome), valor, fonte: achado.fonte.into(), certeza: Certeza::Indicio, liberado: false });
        }
    }
}

/// O laudo diz o que foi consultado, mesmo sem achar nada.
fn registrar(consulta: &mut Consulta, campo: &'static str, resultado: Fixo) {
    consulta.dados.push(Dado {
        campo: campo.into(),
        valor: Valor::Texto(resultado.to_string()),
        fonte: FONTE_DA_CONSULTA_DE_VESTIGIOS.into(),
        certeza: Certeza::Fato,
        liberado: false,
    });
}

#[cfg(test)]
mod testes;
