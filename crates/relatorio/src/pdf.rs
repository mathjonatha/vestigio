//! O PDF, pelo typst. Os dados vão num JSON que o modelo lê: texto de arquivo nunca é
//! código. Não há pacotes nem acesso ao disco: o modelo só enxerga o que está na memória.

use std::sync::LazyLock;

use jiff::tz::Offset;
use serde::Serialize;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::{PdfOptions, Timestamp};

use crate::conteudo::{self, Aviso};
use crate::{APP, Erro, Relatorio, leitura, paleta, texto};

/// Passando disto, a linha pode ser dividida entre páginas em vez de cortada.
const LINHA_LONGA: usize = 1500;

macro_rules! fonte {
    ($nome:literal) => {
        include_bytes!(concat!("../fontes/", $nome))
    };
}

/// Fontes completas (OFL, licenças em `fontes/`), lidas uma vez.
static FONTES: LazyLock<Vec<Font>> = LazyLock::new(|| {
    let arquivos: [&'static [u8]; 4] =
        [fonte!("Inter-Regular.ttf"), fonte!("Inter-Medium.ttf"), fonte!("Geist-Medium.ttf"), fonte!("GeistMono-Regular.ttf")];
    arquivos.into_iter().filter_map(|b| Font::new(Bytes::new(b), 0)).collect()
});

pub(crate) fn existe(c: char) -> bool {
    FONTES.iter().any(|f| f.info().coverage.contains(u32::from(c)))
}

#[derive(Serialize)]
struct Dados {
    cores: std::collections::BTreeMap<&'static str, String>,
    titulo: String,
    /// Sem pontos de quebra, para os metadados do arquivo.
    titulo_simples: String,
    app: &'static str,
    rodape: String,
    capa: Vec<String>,
    notas: Vec<&'static str>,
    /// Vazio, a não ser no documento pedido por uma IA.
    aviso_geral: String,
    resumo: Vec<Resumo>,
    arquivos: Vec<Arquivo>,
    como_ler: Vec<Explicacao>,
    sobre_os_filhos: &'static str,
}

#[derive(Serialize)]
struct Explicacao {
    rotulo: &'static str,
    tom: &'static str,
    texto: &'static str,
}

#[derive(Serialize)]
struct Resumo {
    nome: String,
    tipo: String,
    tamanho: String,
    estados: Vec<Estado>,
}

#[derive(Serialize)]
struct Estado {
    rotulo: &'static str,
    tom: &'static str,
    texto: String,
}

#[derive(Serialize)]
struct Arquivo {
    nome: String,
    caminho: String,
    avisos: Vec<AvisoNoModelo>,
    /// A história em poucas linhas.
    historia: Vec<String>,
    /// A cadeia de origem e a linha do tempo, em tabelas.
    origem: Vec<Secao>,
    contradicoes: Vec<ContradicaoNoModelo>,
    secoes: Vec<Secao>,
    filhos: Vec<FilhoNoModelo>,
    brutos: String,
    verificacoes: Vec<String>,
}

#[derive(Serialize)]
struct FilhoNoModelo {
    nivel: usize,
    titulo: String,
    sobre: String,
    sha256: String,
    linhas: Vec<Linha>,
}

#[derive(Serialize)]
struct ContradicaoNoModelo {
    titulo: String,
    forca: &'static str,
    evidencias: Vec<Linha>,
    explicacao: String,
}

#[derive(Serialize)]
struct AvisoNoModelo {
    rotulo: &'static str,
    tom: &'static str,
    titulo: String,
    descricao: String,
    achados: Vec<String>,
}

#[derive(Serialize)]
struct Secao {
    titulo: String,
    /// O nome da última coluna.
    selo: &'static str,
    linhas: Vec<Linha>,
    /// Linhas soltas depois da tabela.
    notas: Vec<String>,
}

#[derive(Serialize)]
struct Linha {
    /// Subtítulo de um conjunto de campos, como "Assinatura 1".
    grupo: String,
    campo: String,
    valor: String,
    fonte: String,
    certeza: &'static str,
    tom: &'static str,
    mono: bool,
    longa: bool,
}

/// Prepara cada texto e anota se algum caractere precisou virar código.
#[derive(Default)]
struct Preparo {
    trocou: bool,
    por_ia: bool,
}

impl Preparo {
    /// `maximo`: o maior trecho sem espaço que cabe no lugar onde o texto vai.
    fn texto(&mut self, texto: &str, maximo: usize) -> String {
        let (visivel, trocou) = texto::visivel(texto, existe);
        self.trocou |= trocou;
        texto::com_quebras(&visivel, maximo)
    }

    fn aviso(&mut self, aviso: Aviso) -> AvisoNoModelo {
        AvisoNoModelo {
            rotulo: aviso.rotulo,
            tom: aviso.cor().0,
            titulo: self.texto(&aviso.titulo, 70),
            descricao: self.texto(&aviso.descricao, 80),
            achados: aviso.achados.iter().map(|l| self.texto(l, 80)).collect(),
        }
    }

    fn arquivo(&mut self, laudo: &nucleo::Laudo) -> Arquivo {
        let secoes = laudo.secoes.iter().map(|s| Secao {
            selo: "Certeza",
            titulo: self.texto(&conteudo::titulo_secao(s.tipo, s.grupo.as_deref()), 60),
            linhas: leitura::juntar(&s.dados).iter().map(|d| self.linha(d)).collect(),
            notas: Vec::new(),
        });
        let secoes = secoes.collect();
        let contradicoes = laudo
            .contradicoes
            .iter()
            .map(|c| ContradicaoNoModelo {
                titulo: self.texto(&c.titulo, 70),
                forca: conteudo::forca(c.forca),
                evidencias: c.evidencias.iter().map(|d| self.linha(d)).collect(),
                explicacao: self.texto(&c.explicacao, 80),
            })
            .collect();
        let mut verificacoes: Vec<String> = conteudo::verificacoes(laudo)
            .into_iter()
            .map(|(rotulo, nomes)| self.texto(&format!("{rotulo}: {}", nomes.join(", ")), 80))
            .collect();
        verificacoes.extend(laudo.ausencias.iter().map(|a| self.texto(&format!("Não encontrado: {}. {}", a.o_que, a.explicacao), 80)));
        let historia = leitura::frase(laudo).iter().map(|l| self.texto(l, 80)).collect();
        let filhos = leitura::filhos(laudo)
            .into_iter()
            .map(|r| FilhoNoModelo {
                nivel: r.nivel.min(4),
                titulo: self.texto(&leitura::titulo_do_filho(r.filho), 60),
                sobre: self.texto(&leitura::sobre_o_filho(laudo, r.filho), 70),
                sha256: r.filho.sha256.clone(),
                linhas: leitura::juntar(&r.filho.dados).iter().map(|d| self.linha(d)).collect(),
            })
            .collect();
        Arquivo {
            filhos,
            historia,
            origem: self.origem(laudo),
            nome: self.texto(&laudo.nome, 48),
            caminho: self.texto(&laudo.caminho, 80),
            avisos: conteudo::avisos(laudo, self.por_ia).into_iter().map(|a| self.aviso(a)).collect(),
            contradicoes,
            secoes,
            brutos: conteudo::brutos(laudo).unwrap_or_default(),
            verificacoes,
        }
    }

    /// A cadeia de origem e as datas, no mesmo formato das tabelas de dados.
    fn origem(&mut self, laudo: &nucleo::Laudo) -> Vec<Secao> {
        let mut secoes = Vec::new();
        let passos: Vec<Linha> = laudo
            .cadeia
            .iter()
            .map(|p| {
                let mut valor = vec![p.frase.to_string()];
                valor.extend(p.quando.map(|q| q.to_string()));
                valor.extend(p.detalhe.clone());
                valor.push(format!("Não mostra: {}", p.nao_mostra));
                let tom = if p.peso == nucleo::Peso::Fato { "sucesso" } else { "atencao" };
                self.linha_livre(leitura::etapa(p.etapa), &valor.join("\n"), &p.fonte, leitura::peso(p.peso), tom)
            })
            .collect();
        let lacunas: Vec<String> = laudo.lacunas.iter().map(|l| self.texto(&format!("Não se sabe: {l}"), 80)).collect();
        if !passos.is_empty() || !lacunas.is_empty() {
            secoes.push(Secao { titulo: "Cadeia de origem".into(), selo: "Peso", linhas: passos, notas: lacunas });
        }
        for do_sistema in [false, true] {
            let linhas: Vec<Linha> = laudo
                .linha_do_tempo
                .iter()
                .filter(|m| m.do_sistema == do_sistema)
                .map(|m| {
                    let mut valor = vec![m.quando.to_string()];
                    valor.extend(leitura::faixa(m));
                    if m.contradito {
                        valor.push("Contradita: veja \"O que não combina\".".into());
                    }
                    let (certeza, tom, _) = conteudo::certeza(m.certeza);
                    self.linha_livre(&m.o_que, &valor.join("\n"), &m.fonte, certeza, tom)
                })
                .collect();
            if !linhas.is_empty() {
                secoes.push(Secao { titulo: leitura::grupo_de_datas(do_sistema).into(), selo: "Certeza", linhas, notas: Vec::new() });
            }
        }
        secoes
    }

    fn linha_livre(&mut self, campo: &str, valor: &str, fonte: &str, certeza: &'static str, tom: &'static str) -> Linha {
        Linha {
            grupo: String::new(),
            campo: self.texto(campo, 20),
            longa: valor.chars().count() > LINHA_LONGA,
            valor: self.texto(valor, 40),
            fonte: self.texto(fonte, 48),
            certeza,
            tom,
            mono: false,
        }
    }

    fn linha(&mut self, dado: &nucleo::Dado) -> Linha {
        let valor = dado.valor.to_string();
        // Hash e outros códigos: letras e números sem espaço, em fonte de largura fixa.
        let mono = valor.len() >= 32 && valor.bytes().all(|b| b.is_ascii_hexdigit());
        let (certeza, tom, _) = conteudo::certeza(dado.certeza);
        let (grupo, campo) = leitura::grupo_do_campo(&dado.campo);
        let campo = if grupo.is_some() { leitura::maiuscula(campo) } else { campo.to_owned() };
        Linha {
            grupo: grupo.map(|g| self.texto(g, 60)).unwrap_or_default(),
            campo: self.texto(&campo, 20),
            longa: valor.chars().count() > LINHA_LONGA,
            valor: self.texto(&valor, if mono { 64 } else { 40 }),
            fonte: self.texto(&dado.fonte, 48),
            certeza,
            tom,
            mono,
        }
    }

    fn resumo(&mut self, laudo: &nucleo::Laudo) -> Resumo {
        let valor = |v: Option<&nucleo::Valor>| v.map_or_else(|| "não informado".to_owned(), ToString::to_string);
        Resumo {
            nome: self.texto(&laudo.nome, 28),
            tipo: self.texto(&valor(conteudo::tipo_real(laudo)), 24),
            tamanho: valor(conteudo::tamanho(laudo)),
            estados: conteudo::avisos(laudo, self.por_ia)
                .into_iter()
                .map(|a| Estado { rotulo: a.rotulo, tom: a.cor().0, texto: self.texto(&a.titulo, 22) })
                .collect(),
        }
    }
}

fn dados(relatorio: &Relatorio) -> Dados {
    let mut preparo = Preparo { por_ia: relatorio.pedido_por_ia, ..Preparo::default() };
    let resumo = match relatorio.laudos {
        [_] => Vec::new(),
        varios => varios.iter().map(|l| preparo.resumo(l)).collect(),
    };
    let arquivos = relatorio.laudos.iter().map(|l| preparo.arquivo(l)).collect();
    let quando = &relatorio.quando;
    let titulo = preparo.texto(&conteudo::titulo(relatorio), 36);
    let capa = conteudo::capa(relatorio).iter().map(|l| preparo.texto(l, 70)).collect();
    let rodape = preparo.texto(&format!("{} · {}", relatorio.nome_base(), quando.strftime("%d/%m/%Y")), 60);
    let notas = if preparo.trocou {
        vec![
            "Caracteres que as fontes do laudo não têm, e caracteres invisíveis, aparecem como código, por exemplo [U+4E2D]. O JSON guarda o texto original.",
        ]
    } else {
        Vec::new()
    };
    Dados {
        cores: paleta::TODAS.iter().map(|(nome, cor)| (*nome, format!("#{cor:06x}"))).collect(),
        titulo,
        titulo_simples: texto::visivel(&conteudo::titulo(relatorio), existe).0,
        app: APP,
        rodape,
        capa,
        notas,
        aviso_geral: if relatorio.pedido_por_ia { conteudo::PEDIDO_POR_IA.to_owned() } else { String::new() },
        resumo,
        arquivos,
        sobre_os_filhos: leitura::SOBRE_OS_FILHOS,
        como_ler: conteudo::COMO_LER
            .iter()
            .map(|&(c, texto)| {
                let (rotulo, tom, _) = conteudo::certeza(c);
                Explicacao { rotulo, tom, texto }
            })
            .chain(conteudo::LIMITES.iter().map(|&texto| Explicacao { rotulo: "Limite", tom: "secundario", texto }))
            .collect(),
    }
}

struct Mundo {
    biblioteca: LazyHash<Library>,
    catalogo: LazyHash<FontBook>,
    modelo: Source,
    dados_id: FileId,
    dados: Bytes,
}

impl World for Mundo {
    fn library(&self) -> &LazyHash<Library> {
        &self.biblioteca
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.catalogo
    }

    fn main(&self) -> FileId {
        self.modelo.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.modelo.id() { Ok(self.modelo.clone()) } else { Err(FileError::AccessDenied) }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.dados_id { Ok(self.dados.clone()) } else { Err(FileError::AccessDenied) }
    }

    fn font(&self, indice: usize) -> Option<Font> {
        FONTES.get(indice).cloned()
    }

    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

fn virtual_(nome: &str) -> Result<FileId, Erro> {
    let caminho = VirtualPath::new(nome).map_err(|e| Erro::Pdf(format!("{e:?}")))?;
    Ok(FileId::new(RootedPath::new(VirtualRoot::Project, caminho)))
}

fn primeira_falha(erros: &[typst::diag::SourceDiagnostic]) -> Erro {
    Erro::Pdf(erros.first().map_or_else(|| "motivo desconhecido".to_owned(), |e| e.message.to_string()))
}

/// As páginas diagramadas, antes de virarem PDF.
fn compilar(relatorio: &Relatorio) -> Result<PagedDocument, Erro> {
    let laudos = relatorio.laudos_do_documento();
    let relatorio = &Relatorio { laudos: &laudos, quando: relatorio.quando.clone(), ..*relatorio };
    if relatorio.laudos.is_empty() {
        return Err(Erro::Vazio);
    }
    let dados = dados(relatorio);
    let json = serde_json::to_vec(&dados).map_err(|e| Erro::Pdf(e.to_string()))?;
    montar(include_str!("laudo.typ"), json)
}

/// Um modelo do app com os dados dele, diagramado.
fn montar(modelo: &str, dados: Vec<u8>) -> Result<PagedDocument, Erro> {
    let mundo = Mundo {
        biblioteca: LazyHash::new(Library::default()),
        catalogo: LazyHash::new(FontBook::from_fonts(FONTES.iter())),
        modelo: Source::new(virtual_("laudo.typ")?, modelo.to_owned()),
        dados_id: virtual_("dados.json")?,
        dados: Bytes::new(dados),
    };
    typst::compile::<PagedDocument>(&mundo).output.map_err(|e| primeira_falha(&e))
}

/// O PDF de um modelo do app que não é o laudo.
pub(crate) fn gerar(modelo: &str, dados: Vec<u8>, quando: &jiff::Zoned) -> Result<Vec<u8>, Erro> {
    fechar(montar(modelo, dados)?, quando)
}

/// O PDF do laudo.
pub fn pdf(relatorio: &Relatorio) -> Result<Vec<u8>, Erro> {
    fechar(compilar(relatorio)?, &relatorio.quando)
}

fn fechar(documento: PagedDocument, quando: &jiff::Zoned) -> Result<Vec<u8>, Erro> {
    let carimbo = Datetime::from_ymd_hms(
        quando.year().into(),
        quando.month().unsigned_abs(),
        quando.day().unsigned_abs(),
        quando.hour().unsigned_abs(),
        quando.minute().unsigned_abs(),
        quando.second().unsigned_abs(),
    )
    .and_then(|local| Timestamp::new_local(local, minutos(quando.offset())));
    let opcoes = PdfOptions { timestamp: carimbo, ..PdfOptions::default() };
    let bytes = typst_pdf::pdf(&documento, &opcoes).map_err(|e| primeira_falha(&e));
    // O typst guarda o que calculou para a próxima compilação; aqui não haverá próxima igual.
    comemo::evict(0);
    bytes
}

fn minutos(fuso: Offset) -> i32 {
    fuso.seconds() / 60
}

/// O texto das páginas de um modelo, para os testes.
#[cfg(test)]
pub(crate) fn texto_de_modelo(modelo: &str, dados: Vec<u8>) -> String {
    let documento = montar(modelo, dados).unwrap();
    let mut saida = String::new();
    for pagina in documento.pages() {
        testes::juntar(&pagina.frame, &mut saida);
    }
    saida
}

#[cfg(test)]
mod testes {
    use typst::layout::{Frame, FrameItem};

    use super::*;
    use crate::amostras;

    pub(super) fn juntar(quadro: &Frame, saida: &mut String) {
        for (_, item) in quadro.items() {
            match item {
                FrameItem::Text(t) => saida.push_str(&t.text),
                FrameItem::Group(g) => juntar(&g.frame, saida),
                _ => {}
            }
        }
    }

    /// O texto de cada página, sem os pontos de quebra invisíveis nem espaços.
    fn paginas(relatorio: &Relatorio) -> Vec<String> {
        compilar(relatorio)
            .unwrap()
            .pages()
            .iter()
            .map(|p| {
                let mut texto = String::new();
                juntar(&p.frame, &mut texto);
                texto.replace(['\u{200b}', ' '], "")
            })
            .collect()
    }

    fn texto(laudos: &[nucleo::Laudo]) -> String {
        paginas(&amostras::relatorio(laudos)).concat()
    }

    #[test]
    fn codigo_do_typst_vindo_do_arquivo_sai_como_texto() {
        let codigos = [
            r#"#read("C:/Windows/win.ini")"#,
            r#"#import "@preview/x:0.1.0""#,
            "$ x^2 $ \\ *negrito* _it_ = Titulo <rotulo> @ref",
            "#{ panic() }",
        ];
        let mut laudo = amostras::laudo("#eval(\"1+1\").pdf");
        for (i, codigo) in codigos.iter().enumerate() {
            let dado = nucleo::Dado { campo: nucleo::Fixo::compor(&[&"c", &i]), ..amostras::dado("", (*codigo).into()) };
            laudo.secoes.push(amostras::secao(vec![dado]));
        }
        let saiu = texto(&[laudo]);
        for codigo in codigos.iter().chain(&["#eval(\"1+1\").pdf"]) {
            assert!(saiu.contains(&codigo.replace(' ', "")), "{codigo} não saiu literal em {saiu}");
        }
    }

    #[test]
    fn letras_fora_das_fontes_viram_codigo_com_nota() {
        let saiu = texto(&[amostras::laudo("中文 مرحبا 🙂 \u{202e}gpj.pdf")]);
        for codigo in ["[U+4E2D]", "[U+0645]", "[U+1F642]", "[U+202E]", "[U+4E2D],."] {
            assert!(saiu.contains(codigo.trim_end_matches(",.")), "{codigo}: {saiu}");
        }
        assert!(saiu.contains("aparecemcomocódigo"));
        assert!(!texto(&[amostras::laudo("ação — “ok” €.pdf")]).contains("aparecemcomocódigo"));
    }

    #[test]
    fn um_e_duzentos_arquivos() {
        let um = paginas(&amostras::relatorio(&[amostras::laudo("só um.pdf")]));
        assert!(um[0].contains("Laudodesóum.pdf") && !um.concat().contains("Resumo"));
        assert!(um.last().unwrap().contains("Comoler"));

        let laudos: Vec<_> = (0..200).map(|i| amostras::laudo(&format!("prova {i:03}.pdf"))).collect();
        let muitos = paginas(&amostras::relatorio(&laudos));
        assert!(muitos.len() > 100, "{}", muitos.len());
        assert!(muitos.iter().enumerate().all(|(i, p)| p.contains(&format!("página{}de{}", i + 1, muitos.len()))));
        let tudo = muitos.concat();
        assert!(tudo.contains("Resumo") && tudo.contains("prova199.pdf") && tudo.contains("200arquivos"));
    }

    #[test]
    fn casos_de_borda_cabem_e_nada_some() {
        let mut vazio = amostras::laudo("vazio.bin");
        vazio.secoes.clear();
        assert!(texto(&[vazio]).contains("vazio.bin"));

        let longo = "Q".repeat(2_000);
        let mut laudo = amostras::laudo(&format!("{}.pdf", "nome_muito_comprido_".repeat(12)));
        laudo.secoes.push(amostras::secao(vec![amostras::dado("Longo", longo.clone())]));
        // Um valor maior que uma página se divide, sem perder nada.
        laudo.secoes.push(amostras::secao(vec![amostras::dado("Enorme", "W".repeat(12_000))]));
        let saiu = texto(&[laudo]);
        assert_eq!(saiu.matches('Q').count(), 2_000);
        assert_eq!(saiu.matches('W').count(), 12_000);
    }

    #[test]
    fn contradicoes_cobertura_e_detalhes_saem_no_pdf() {
        let saiu = texto(&amostras::tres());
        for trecho in [
            "Oquenãocombina",
            "Indíciodeforçamédia:Oarquivodizter",
            "Explicaçãocomum:Orelógio",
            "Oquefoiverificado",
            "Nãoseaplica:Office",
            "Nãoencontrado:Assinaturadigital",
            "(assinatura%PDFnobyte0)",
            "(faltaatabeladereferências)",
        ] {
            assert!(saiu.contains(trecho), "{trecho}: {saiu}");
        }
        // Logo depois dos alertas, antes das seções.
        let bloco = saiu.rsplit_once("contratoassinado.jpg").unwrap().1;
        assert!(bloco.find("Oquenãocombina").unwrap() < bloco.find("Identificação").unwrap());
    }

    #[test]
    fn historia_cadeia_e_datas_saem_no_pdf() {
        let saiu = texto(&amostras::tres());
        for trecho in [
            "Históriadoarquivo",
            "Feito:Oarquivodeclaraquandofoicriado",
            "Nãosesabe:Nãoháregistrodeonde",
            "Cadeiadeorigem",
            "Nãomostra:Quemfezdefato",
            "Datasqueodocumentodeclara",
            "Datasqueestecomputadorregistra",
            "Semfuso:emhorauniversal",
            "Contradita:veja",
        ] {
            assert!(saiu.contains(trecho), "{trecho}: {saiu}");
        }
    }

    #[test]
    fn alerta_mostra_o_achado_e_o_como_ler_vem_antes_dos_arquivos() {
        let laudos = amostras::tres();
        let mut relatorio = amostras::relatorio(&laudos);
        let completo = paginas(&relatorio).concat();
        // Junto do alerta e, na tabela, o trecho e o texto numa linha só.
        assert!(completo.contains("Comentárioescondido(1trecho,página1):gabarito:letraC"), "{completo}");
        assert!(completo.contains("1trecho,página1:gabarito:letraC") && !completo.contains("oquediz"), "{completo}");
        assert!(completo.find("Comoler").unwrap() < completo.find("Identificação").unwrap());
        for trecho in ["Assinatura1", "Titulardocertificado", "Geral"] {
            assert!(completo.contains(trecho), "{trecho}");
        }
        relatorio.pedido_por_ia = true;
        assert!(!paginas(&relatorio).concat().contains("gabarito:letraC"));
    }

    #[test]
    fn arquivos_de_dentro_saem_em_arvore_com_os_dados_deles() {
        let laudos = amostras::tres();
        let mut relatorio = amostras::relatorio(&laudos);
        let completo = paginas(&relatorio).concat();
        for trecho in ["Arquivosdedentro", "nãododocumento", "Anexo·fotos.zip", "Figura·recortedasala.jpg", "dentrodeAnexo·fotos.zip"] {
            assert!(completo.contains(trecho), "{trecho}: {completo}");
        }
        assert!(completo.find("Anexo·fotos.zip").unwrap() < completo.find("Figura·recortedasala").unwrap());
        relatorio.pedido_por_ia = true;
        let omitido = paginas(&relatorio).concat();
        assert!(!omitido.contains("recortedasala") && !omitido.contains("CanonEOS"), "{omitido}");
    }

    #[test]
    fn documento_pedido_por_ia_omite_o_texto_do_arquivo_e_avisa() {
        let laudos = amostras::tres();
        let mut relatorio = amostras::relatorio(&laudos);
        let completo = paginas(&relatorio).concat();
        relatorio.pedido_por_ia = true;
        let omitido = paginas(&relatorio).concat();
        for segredo in ["MarinaQuintela", "=CMD|", "assinatura%PDFnobyte0", "faltaatabela"] {
            assert!(completo.contains(segredo) && !omitido.contains(segredo), "{segredo}");
        }
        assert!(omitido.contains("apedidodeumaIA") && !completo.contains("apedidodeumaIA"));
        assert!(omitido.contains("omitido:sónoapp"));
    }

    #[test]
    fn falha_aparece_no_resumo_e_no_bloco() {
        let saiu = paginas(&amostras::relatorio(&amostras::tres())).concat();
        assert_eq!(saiu.matches("Análiseincompleta:PDF").count(), 2, "{saiu}");
        assert_eq!(saiu.matches("Oarquivomudouduranteaanálise").count(), 2);
    }
}

#[cfg(test)]
mod amostra_em_disco {
    use crate::amostras;

    /// Grava o PDF e a planilha do caso de três arquivos em `%TEMP%\antigravity-laudos`,
    /// para conferir o visual.
    #[test]
    fn gera_o_caso_de_tres_arquivos() {
        let pasta = std::env::temp_dir().join("antigravity-laudos");
        std::fs::create_dir_all(&pasta).unwrap();
        let laudos = amostras::tres();
        for (nome, laudos) in [("tres", &laudos[..]), ("um", &laudos[..1])] {
            let relatorio = amostras::relatorio(laudos);
            std::fs::write(pasta.join(format!("{nome}.pdf")), crate::pdf(&relatorio).unwrap()).unwrap();
            std::fs::write(pasta.join(format!("{nome}.xlsx")), crate::xlsx(&relatorio).unwrap()).unwrap();
        }
    }
}
