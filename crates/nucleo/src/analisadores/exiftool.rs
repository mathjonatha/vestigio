//! Metadados pelo ExifTool, um programa externo. Os argumentos são fixos e o caminho
//! vai pela entrada padrão, para o nome do arquivo nunca virar opção.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use jiff::tz::Offset;
use serde_json::{Map, Value};

use super::{Achados, Analisador, camera, pdf_documento, tipo};
use crate::amostra::Amostra;
use crate::pacote::{Pacote, fora_do_padrao, parece_zip, tipo_de_office};
use crate::{CampoBruto, Dado, Erro, Fixo, TipoSecao, Valor, datas, prazo, processo_externo};

pub(crate) struct ExifTool;

const PROGRAMA: &str = "ExifTool.exe";
/// Caminho completo de um `ExifTool.exe` escolhido pelo usuário, tentado antes dos outros.
pub const VARIAVEL_EXIFTOOL: &str = "VESTIGIO_EXIFTOOL";
/// O tempo cresce com o arquivo: um arquivo pequeno montado para travar o leitor não
/// pode prender a análise por minutos.
const TEMPO_BASE: u64 = 40;
const TEMPO_POR_100_MB: u64 = 10;
const TEMPO_MAXIMO: u64 = 120;
const TEMPO_PISO: Duration = Duration::from_secs(20);
const MAX_SAIDA: usize = 16 * 1024 * 1024;
/// `-config ""` precisa ser o primeiro argumento: impede a leitura da configuração do
/// usuário, que pode executar código.
const ARGUMENTOS: &[&str] =
    &["-config", "", "-json", "-G1", "-struct", "-charset", "filename=utf8", "-api", "LargeFileSupport=1", "-c", "%+.6f", "-@", "-"];
const AUSENTE: &str = "o ExifTool, que vem no app, não pôde ser usado, e os metadados de imagem, vídeo e áudio não foram \
    lidos. O antivírus pode tê-lo bloqueado, ou falta espaço no disco. Feche e abra o app para ele ser posto de novo, ou \
    aponte outro ExifTool.exe em Configurações.";

#[derive(Clone, Copy)]
enum Tipo {
    Texto,
    /// Data; o segundo nome é o campo EXIF que guarda o fuso dela, à parte.
    Data(Option<&'static str>),
    /// Um ajuste que o tradutor passa para o português. O que ele não reconhece fica como veio.
    Ajuste(fn(&str) -> Option<String>),
}

/// Os campos do lugar, que o app também procura pelo nome.
pub const LOCALIZACAO: &str = "Localização (GPS)";
pub const CIDADE: &str = "Cidade de referência";
const FONTE_DA_CIDADE: &str = "Coordenada do GPS e base de cidades GeoNames, sem internet";

/// A cidade da coordenada, para quem lê o laudo não depender de um mapa.
pub(super) fn cidade_de(coordenada: &str) -> Option<Dado> {
    let lugar = lugares::descrever(lugares::Posicao::ler(coordenada)?)?;
    // Diz onde a pessoa estava: como a coordenada, não sai do app.
    Some(Dado { liberado: false, ..Dado::indicio(CIDADE, lugar, FONTE_DA_CIDADE) })
}

/// Só o que ajuda a ler o laudo, na ordem em que aparece. `Grupo:Campo` restringe o grupo.
const CAMPOS: &[(&str, &str, Tipo)] = &[
    ("Autor", "Artist", Tipo::Texto),
    ("Autor", "Author", Tipo::Texto),
    ("Autor", "XMP-dc:Creator", Tipo::Texto),
    ("Autor", "XML:Creator", Tipo::Texto),
    ("Autor", "By-line", Tipo::Texto),
    ("Autor", "XPAuthor", Tipo::Texto),
    ("Último editor", "LastModifiedBy", Tipo::Texto),
    ("Dono da câmera", "OwnerName", Tipo::Texto),
    ("Empresa", "Company", Tipo::Texto),
    ("Título", "Title", Tipo::Texto),
    ("Título", "XPTitle", Tipo::Texto),
    ("Álbum", "Album", Tipo::Texto),
    // No XMP, "Subject" é a lista de palavras-chave, que não sai do app. Vem antes do
    // "Subject" geral: cada campo é de quem o pega primeiro.
    ("Palavras-chave", "XMP-dc:Subject", Tipo::Texto),
    ("Assunto", "Subject", Tipo::Texto),
    ("Assunto", "XPSubject", Tipo::Texto),
    ("Descrição", "Description", Tipo::Texto),
    ("Descrição", "ImageDescription", Tipo::Texto),
    ("Descrição", "Caption-Abstract", Tipo::Texto),
    ("Comentário", "Comment", Tipo::Texto),
    ("Comentário", "UserComment", Tipo::Texto),
    ("Comentário", "XPComment", Tipo::Texto),
    ("Palavras-chave", "Keywords", Tipo::Texto),
    ("Palavras-chave", "XPKeywords", Tipo::Texto),
    ("Direitos autorais", "Copyright", Tipo::Texto),
    ("Direitos autorais", "Rights", Tipo::Texto),
    ("Programa de origem", "PDF:Creator", Tipo::Texto),
    ("Programa", "Software", Tipo::Texto),
    ("Programa", "CreatorTool", Tipo::Texto),
    ("Programa", "Application", Tipo::Texto),
    ("Programa", "Encoder", Tipo::Texto),
    ("Programa", "EncoderSettings", Tipo::Texto),
    ("Programa", "SoftwareVersion", Tipo::Texto),
    ("Produtor", "Producer", Tipo::Texto),
    ("Fabricante da câmera", "Make", Tipo::Texto),
    ("Câmera", "Model", Tipo::Texto),
    ("Lente", "LensModel", Tipo::Texto),
    ("Número de série", "SerialNumber", Tipo::Texto),
    ("Número de série", "BodySerialNumber", Tipo::Texto),
    // Só do EXIF: os blocos de cada fabricante repetem esses nomes com outro sentido.
    ("Abertura", "ExifIFD:FNumber", Tipo::Ajuste(camera::abertura)),
    ("Tempo de exposição", "ExifIFD:ExposureTime", Tipo::Ajuste(camera::exposicao)),
    ("ISO", "ExifIFD:ISO", Tipo::Ajuste(camera::iso)),
    ("Distância focal", "ExifIFD:FocalLength", Tipo::Ajuste(camera::milimetros)),
    ("Distância focal em 35 mm", "ExifIFD:FocalLengthIn35mmFormat", Tipo::Ajuste(camera::milimetros)),
    ("Flash", "ExifIFD:Flash", Tipo::Ajuste(camera::flash)),
    ("Zoom digital", "ExifIFD:DigitalZoomRatio", Tipo::Ajuste(camera::zoom)),
    ("Compensação de exposição", "ExifIFD:ExposureCompensation", Tipo::Ajuste(camera::compensacao)),
    ("Modo de exposição", "ExifIFD:ExposureProgram", Tipo::Ajuste(camera::programa)),
    ("Medição de luz", "ExifIFD:MeteringMode", Tipo::Ajuste(camera::medicao)),
    ("Balanço de branco", "ExifIFD:WhiteBalance", Tipo::Ajuste(camera::branco)),
    ("Capturado em", "DateTimeOriginal", Tipo::Data(Some("OffsetTimeOriginal"))),
    ("Data de criação", "CreateDate", Tipo::Data(Some("OffsetTimeDigitized"))),
    ("Data de criação", "CreationDate", Tipo::Data(None)),
    ("Data de criação", "MediaCreateDate", Tipo::Data(None)),
    ("Data de modificação", "ModifyDate", Tipo::Data(Some("OffsetTime"))),
    ("Última impressão", "LastPrinted", Tipo::Data(None)),
    (LOCALIZACAO, "Composite:GPSPosition", Tipo::Texto),
    ("Precisão do GPS", "GPS:GPSHPositioningError", Tipo::Ajuste(camera::metros)),
    ("Direção da câmera", "GPS:GPSImgDirection", Tipo::Ajuste(camera::direcao)),
    ("Altitude (GPS)", "Composite:GPSAltitude", Tipo::Ajuste(camera::altitude)),
    ("Data do GPS", "Composite:GPSDateTime", Tipo::Data(None)),
    ("Dimensões", "Composite:ImageSize", Tipo::Texto),
    ("Duração", "Duration", Tipo::Texto),
    ("Quadros por segundo", "VideoFrameRate", Tipo::Texto),
    ("Codec de vídeo", "CompressorID", Tipo::Texto),
    ("Codec de áudio", "AudioFormat", Tipo::Texto),
    ("Taxa de bits do áudio", "AudioBitrate", Tipo::Texto),
    ("Taxa de amostragem (Hz)", "SampleRate", Tipo::Texto),
    ("Taxa de amostragem (Hz)", "AudioSampleRate", Tipo::Texto),
    ("ID do documento", "DocumentID", Tipo::Texto),
    ("ID do documento original", "OriginalDocumentID", Tipo::Texto),
];

impl Analisador for ExifTool {
    fn nome(&self) -> &'static str {
        "ExifTool"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("ExifTool")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        // Um ZIP sem entradas é válido, e o ExifTool o trata como quebrado.
        if amostra.tamanho == 0 || amostra.inicio.starts_with(b"PK\x05\x06") {
            return Ok(Achados::nao_se_aplica());
        }
        // Num ZIP comum ele não acrescenta nada ao índice, e demora com muitas entradas.
        if tipo::mime_reconhecido(amostra).as_deref() == Some("application/zip") && !e_documento_do_office(amostra) {
            return Ok(Achados::nao_se_aplica());
        }
        if pdf_documento::do_arquivo(amostra).is_some_and(|c| pdf_documento::aninhado_demais(&c.bytes)) {
            let motivo = "o PDF tem listas aninhadas muito além do que um documento usa: o ExifTool, que trava nisso, não foi chamado";
            return Err(Erro::analise(motivo));
        }
        let linha = linha_do_caminho(&amostra.caminho)?;
        let programa = localizar(&candidatos(), &amostra.caminho).ok_or_else(|| Erro::analise(AUSENTE))?;

        let mut comando = Command::new(&programa);
        comando.args(ARGUMENTOS);
        // O Perl que o ExifTool carrega não pode receber módulos de fora.
        for variavel in ["PERL5LIB", "PERL5OPT", "PERLLIB"] {
            comando.env_remove(variavel);
        }
        if let Some(pasta) = programa.parent() {
            comando.current_dir(pasta);
        }
        // O que resta do tempo da análise, com um piso: num computador ocupado um arquivo
        // comum não pode perder os metadados.
        let limite = tempo_limite(amostra.tamanho).min(prazo::restante().max(TEMPO_PISO));
        let resposta = processo_externo::rodar(comando, linha.as_bytes(), MAX_SAIDA, limite).map_err(Erro::analise)?;
        let texto = String::from_utf8_lossy(&resposta.saida);
        match serde_json::from_str::<Vec<Map<String, Value>>>(&texto).ok().and_then(|lista| lista.into_iter().next()) {
            Some(campos) => {
                let mut achados = mapear(campos, formato_com_metadados(amostra))?;
                if parece_zip(&amostra.inicio) && office_estranho(amostra) {
                    achados.dados.iter_mut().for_each(|d| d.liberado = false);
                }
                Ok(achados)
            }
            None => Err(Erro::analise("o ExifTool não respondeu como esperado").em(resposta.status.to_string())),
        }
    }
}

/// Formatos binários em que o que o ExifTool devolve são metadados do arquivo. Nos de
/// texto (JSON, HTML, XML, SVG, calendário, contato...) ele devolve o próprio conteúdo,
/// que não vai para as seções do laudo. A lista é fechada: formato novo entra aqui.
const COM_METADADOS: &[&str] = &[
    "image/jpeg",
    "image/png",
    "image/gif",
    "image/webp",
    "image/tiff",
    "image/bmp",
    "image/heic",
    "image/heif",
    "image/avif",
    "image/jxl",
    "image/jp2",
    "image/vnd.adobe.photoshop",
    "image/vnd.microsoft.icon",
    "image/x-icon",
    "image/x-canon-cr2",
    "image/x-canon-cr3",
    "image/x-nikon-nef",
    "image/x-sony-arw",
    "image/x-adobe-dng",
    "video/mp4",
    "video/x-m4v",
    "video/quicktime",
    "video/x-matroska",
    "video/webm",
    "video/x-msvideo",
    "video/x-ms-wmv",
    "video/mpeg",
    "video/x-flv",
    "video/3gpp",
    "video/3gpp2",
    "audio/mpeg",
    "audio/mp4",
    "audio/m4a",
    "audio/x-m4a",
    "audio/ogg",
    "audio/opus",
    "audio/flac",
    "audio/x-flac",
    "audio/x-wav",
    "audio/wav",
    "audio/aac",
    "audio/x-aiff",
    "audio/aiff",
    "audio/amr",
    "audio/midi",
    "application/pdf",
    "application/msword",
    "application/vnd.ms-excel",
    "application/vnd.ms-powerpoint",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.template",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.template",
    "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    "application/vnd.openxmlformats-officedocument.presentationml.slideshow",
    "application/vnd.openxmlformats-officedocument.presentationml.template",
    "application/vnd.ms-word.document.macroEnabled",
    "application/vnd.ms-word.document.macroEnabled.12",
    "application/vnd.ms-excel.sheet.macroEnabled",
    "application/vnd.ms-excel.sheet.macroEnabled.12",
    "application/vnd.ms-powerpoint.presentation.macroEnabled",
    "application/vnd.ms-powerpoint.presentation.macroEnabled.12",
    "application/vnd.oasis.opendocument.text",
    "application/vnd.oasis.opendocument.spreadsheet",
    "application/vnd.oasis.opendocument.presentation",
    "font/ttf",
    "font/otf",
    "font/woff",
    "font/woff2",
    "application/font-woff",
    "application/font-sfnt",
    "application/x-font-ttf",
    "application/x-font-otf",
];

fn e_de_metadados(mime: &str) -> bool {
    COM_METADADOS.iter().any(|m| m.eq_ignore_ascii_case(mime))
}

/// Decidido pelo conteúdo, nunca pela extensão. Um documento do Office que só foi
/// reconhecido como ZIP também conta.
fn formato_com_metadados(amostra: &Amostra) -> bool {
    match tipo::mime_reconhecido(amostra).as_deref() {
        Some("application/zip") => e_documento_do_office(amostra),
        Some(mime) => e_de_metadados(mime),
        None => false,
    }
}

/// Um Office com entradas fora do lugar: o que ele declara não sai para a IA.
fn office_estranho(amostra: &Amostra) -> bool {
    Pacote::abrir(amostra).is_ok_and(|pacote| {
        let nomes: Vec<String> = pacote.nomes().map(|n| n.into_owned()).collect();
        !fora_do_padrao(&nomes).is_empty()
    })
}

fn e_documento_do_office(amostra: &Amostra) -> bool {
    Pacote::abrir(amostra).is_ok_and(|pacote| {
        let nomes: Vec<String> = pacote.nomes().map(|n| n.into_owned()).collect();
        tipo_de_office(&nomes).is_some()
    })
}

fn tempo_limite(tamanho: u64) -> Duration {
    let extra = (tamanho / (100 * 1024 * 1024)).saturating_mul(TEMPO_POR_100_MB);
    Duration::from_secs(TEMPO_BASE.saturating_add(extra).min(TEMPO_MAXIMO))
}

/// O caminho completo, como a única linha da entrada do ExifTool.
fn linha_do_caminho(caminho: &Path) -> Result<String, Erro> {
    let recusa = |motivo: &'static str| Erro::analise(Fixo::compor(&[&"o ExifTool não foi chamado: ", &motivo]));
    let completo = std::path::absolute(caminho).map_err(|_| recusa("o caminho não pôde ser resolvido"))?;
    let texto = completo.to_str().ok_or_else(|| recusa("o nome do arquivo não é um texto válido"))?;
    if texto.contains(['\n', '\r']) {
        return Err(recusa("o nome do arquivo tem quebra de linha"));
    }
    // O prefixo de caminho longo tem um "?", que o ExifTool trataria como curinga.
    let texto = match texto.strip_prefix(r"\\?\UNC\") {
        Some(rede) => format!(r"\\{rede}"),
        None => texto.strip_prefix(r"\\?\").unwrap_or(texto).to_owned(),
    };
    Ok(texto + "\n")
}

/// Só lugares conhecidos: a pasta do app e a instalação do usuário. Nunca o `PATH`
/// nem a pasta corrente.
fn candidatos() -> Vec<PathBuf> {
    let mut lista = Vec::new();
    lista.extend(std::env::var_os(VARIAVEL_EXIFTOOL).map(PathBuf::from).filter(|c| c.is_absolute()));
    if let Some(app) = std::env::current_exe().ok().as_deref().and_then(Path::parent) {
        lista.push(app.join(PROGRAMA));
        lista.push(app.join("ExifTool").join(PROGRAMA));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        lista.push(PathBuf::from(local).join("Programs").join("ExifTool").join(PROGRAMA));
    }
    lista
}

/// Um programa na pasta do arquivo analisado pode ter vindo junto com ele.
fn localizar(candidatos: &[PathBuf], arquivo: &Path) -> Option<PathBuf> {
    let real = |p: &Path| p.parent().and_then(|pasta| std::fs::canonicalize(pasta).ok());
    let do_arquivo = real(&std::path::absolute(arquivo).ok()?);
    candidatos.iter().find(|c| c.is_absolute() && c.is_file() && real(c) != do_arquivo).cloned()
}

/// Traduz a resposta do ExifTool. Os nomes vêm como `Grupo:Campo`.
/// `reconhecido`: o conteúdo é de um dos formatos [`COM_METADADOS`].
fn mapear(mut campos: Map<String, Value>, reconhecido: bool) -> Result<Achados, Erro> {
    // O ExifTool decide o formato por conta própria: os dois precisam concordar que é um
    // binário. Um arquivo com duas caras não passa texto para as seções.
    let binario = campos.get("File:MIMEType").map(para_texto).map_or(reconhecido, |m| e_de_metadados(&m));
    let metadados = reconhecido && binario;
    if let Some(erro) = campos.get("ExifTool:Error").map(para_texto) {
        // Formato que o ExifTool não conhece: o analisador não se aplica.
        return match erro.as_str() {
            "Unknown file type" | "File is empty" => Ok(Achados::nao_se_aplica()),
            _ if !metadados => Ok(Achados::nao_se_aplica()),
            _ => Err(Erro::analise("o ExifTool não leu o arquivo: a estrutura está quebrada ou incompleta")),
        };
    }
    // O sistema de arquivos e o tipo já têm seções próprias.
    // Nada de `remove`: com a ordem de inserção ligada (outra biblioteca a liga), ele
    // troca o último campo de lugar.
    let versao = campos.get("ExifTool:ExifToolVersion").map(para_texto);
    campos.retain(|chave, _| {
        let (grupo, _) = separar(chave);
        let sistema = chave == "SourceFile" || chave == "ExifTool:ExifToolVersion" || grupo == "System";
        !sistema && (grupo != "File" || chave == "File:Comment")
    });

    // No lugar de um valor que não é texto, o ExifTool escreve um aviso dele: não é o
    // título nem o autor de ninguém.
    campos.retain(|_, valor| !valor.as_str().is_some_and(|t| t.starts_with("(Binary data ")));

    if !metadados {
        let mut achados = Achados { brutos: campos.iter().map(bruto).collect(), ..Achados::nao_se_aplica() };
        acrescentar_versao(&mut achados, versao);
        return Ok(achados);
    }

    let mut achados = Achados::default();
    let mut usados = Vec::new();
    for &(rotulo, procurado, tipo) in CAMPOS {
        let (grupo_pedido, nome) = match procurado.split_once(':') {
            Some((grupo, nome)) => (Some(grupo), nome),
            None => (None, procurado),
        };
        for (chave, valor) in &campos {
            let (grupo, campo) = separar(chave);
            if campo != nome || grupo_pedido.is_some_and(|g| g != grupo) || usados.contains(chave) {
                continue;
            }
            usados.push(chave.clone());
            let texto = para_texto(valor);
            if texto.trim().is_empty() {
                continue;
            }
            let mut origem = Fixo::compor(&[&"ExifTool, grupo ", &grupo_conhecido(grupo), &", campo ", &nome]);
            let mut traduzido = false;
            let cidade = (rotulo == LOCALIZACAO).then(|| cidade_de(&texto)).flatten();
            let valor = match tipo {
                Tipo::Texto => Valor::Texto(texto),
                Tipo::Ajuste(traduzir) => match traduzir(&texto) {
                    Some(ajuste) => {
                        traduzido = true;
                        Valor::Texto(ajuste)
                    }
                    None => Valor::Texto(texto),
                },
                Tipo::Data(campo_fuso) => match datas::exif(&texto) {
                    Some(mut data) => {
                        if data.fuso.is_none()
                            && let Some((nome_fuso, fuso)) = fuso_a_parte(&campos, grupo, campo_fuso)
                        {
                            data.fuso = Some(fuso);
                            origem = Fixo::compor(&[&origem, &" (fuso do campo ", &nome_fuso, &")"]);
                        }
                        data.into()
                    }
                    None => Valor::Texto(texto),
                },
            };
            if !achados.dados.iter().any(|d| d.campo == rotulo && d.valor == valor) {
                let declarado = match rotulo {
                    "Autor" | "Último editor" | "Empresa" | "Programa de origem" | "Fabricante da câmera" | "Câmera" | "Lente" => true,
                    // Título e assunto nunca saem. Fora de um documento, "Producer" é uma
                    // pessoa e "EncoderSettings" são ajustes: só saem onde o sentido é certo.
                    "Produtor" => grupo == "PDF" || grupo.starts_with("XMP"),
                    "Programa" => nome != "EncoderSettings",
                    "Dimensões" | "Duração" | "Quadros por segundo" | "Taxa de bits do áudio" | "Taxa de amostragem (Hz)" => {
                        so_medida(&valor.to_string())
                    }
                    // Para onde a câmera apontava é parte do lugar, e o lugar não sai.
                    "Altitude (GPS)" | "Precisão do GPS" | "Direção da câmera" => false,
                    _ => traduzido,
                };
                let dado = Dado::indicio(rotulo, valor, origem);
                achados.dados.push(if declarado { dado.liberar() } else { dado });
                achados.dados.extend(cidade);
            }
        }
    }
    if let Some(aviso) = campos.get("ExifTool:Warning") {
        avisar(&para_texto(aviso), &mut achados);
        usados.push("ExifTool:Warning".into());
    }
    achados.brutos = campos.iter().filter(|(chave, _)| !usados.contains(chave)).map(bruto).collect();
    acrescentar_versao(&mut achados, versao);
    Ok(achados)
}

/// Um número com a unidade, como o ExifTool escreve medidas: nada de texto livre.
fn so_medida(texto: &str) -> bool {
    texto.split(' ').all(|parte| {
        matches!(parte, "s" | "kbps" | "Mbps" | "Hz" | "kHz" | "(approx)")
            || (!parte.is_empty() && parte.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ':' | 'x')))
    })
}

/// O nome do grupo entra na fonte, que é texto do programa: só os conhecidos.
fn grupo_conhecido(grupo: &str) -> &'static str {
    const GRUPOS: &[&str] = &[
        "IFD0",
        "IFD1",
        "ExifIFD",
        "GPS",
        "Composite",
        "File",
        "PNG",
        "JFIF",
        "GIF",
        "IPTC",
        "Photoshop",
        "XMP-dc",
        "XMP-xmp",
        "XMP-xmpMM",
        "XMP-pdf",
        "XMP-photoshop",
        "XMP-tiff",
        "XMP-exif",
        "PDF",
        "XML",
        "FlashPix",
        "MS-DOC",
        "QuickTime",
        "ItemList",
        "UserData",
        "Keys",
        "Track1",
        "Track2",
        "Meta",
        "ID3v1",
        "ID3v2_2",
        "ID3v2_3",
        "ID3v2_4",
        "MPEG",
        "RIFF",
        "Matroska",
        "ASF",
        "FLAC",
        "Vorbis",
        "MakerNotes",
        "Canon",
        "Nikon",
        "Sony",
        "Apple",
    ];
    GRUPOS.iter().find(|g| **g == grupo).copied().unwrap_or("outro")
}

/// Os avisos do ExifTool são em inglês e citam trechos do arquivo: o laudo diz o que
/// significam, com texto do programa, e guarda o original à parte.
fn avisar(aviso: &str, achados: &mut Achados) {
    if let Some(formato) = aviso.strip_suffix(" format error") {
        const FORMATOS: &[&str] = &["JPEG", "PNG", "TIFF", "GIF", "BMP", "PSD", "PDF", "MOV", "MP4", "RIFF"];
        let formato = FORMATOS.iter().find(|f| **f == formato).copied().unwrap_or("do arquivo");
        let motivo = Fixo::compor(&[&"o ExifTool não leu o arquivo inteiro: a estrutura ", &formato, &" está quebrada"]);
        achados.falhas.push(Erro::analise(motivo).em(aviso));
        return;
    }
    const AVISOS: &[(&str, &str)] = &[
        ("Invalid xref table", "A tabela de referências do PDF está errada"),
        ("Unsupported Filter", "Há um trecho compactado de um jeito que o ExifTool não lê"),
        ("format error", "Há um trecho com a estrutura quebrada"),
        ("Truncated", "O arquivo parece estar cortado"),
        ("Error reading", "Um trecho não pôde ser lido"),
        ("Bad ", "Há um bloco de metadados mal formado"),
        ("Invalid ", "Há um valor inválido nos metadados"),
    ];
    let traducao = AVISOS.iter().find(|(trecho, _)| aviso.contains(trecho)).map_or("Há uma irregularidade na estrutura", |a| a.1);
    achados.dados.push(Dado::indicio("Aviso do leitor", traducao, "ExifTool"));
    achados.dados.push(Dado::indicio("Texto original do aviso", aviso.to_owned(), "ExifTool"));
}

fn bruto((chave, valor): (&String, &Value)) -> CampoBruto {
    let (grupo, campo) = separar(chave);
    CampoBruto { grupo: grupo.into(), campo: campo.into(), valor: para_texto(valor) }
}

/// A versão do leitor só interessa quando ele leu alguma coisa.
fn acrescentar_versao(achados: &mut Achados, versao: Option<String>) {
    if let Some(versao) = versao.filter(|_| !achados.brutos.is_empty()) {
        achados.brutos.push(CampoBruto { grupo: "ExifTool".into(), campo: "ExifToolVersion".into(), valor: versao });
    }
}

fn separar(chave: &str) -> (&str, &str) {
    chave.split_once(':').unwrap_or(("", chave))
}

fn para_texto(valor: &Value) -> String {
    match valor {
        Value::String(texto) => texto.clone(),
        Value::Array(itens) => itens.iter().map(para_texto).collect::<Vec<_>>().join(", "),
        outro => outro.to_string(),
    }
}

fn fuso_a_parte(campos: &Map<String, Value>, grupo: &str, nome: Option<&'static str>) -> Option<(&'static str, Offset)> {
    let nome = nome?;
    // Esses campos são do EXIF e não dizem nada sobre datas de outros grupos.
    if !matches!(grupo, "IFD0" | "ExifIFD") {
        return None;
    }
    let valor = campos.iter().find(|(chave, _)| separar(chave).1 == nome)?.1;
    Some((nome, datas::fuso(&para_texto(valor))?))
}

#[cfg(test)]
mod testes {
    use serde_json::json;

    use super::*;
    use crate::Certeza;

    fn objeto(valor: Value) -> Map<String, Value> {
        valor.as_object().unwrap().clone()
    }

    /// Sem o ExifTool em lugar nenhum, o laudo diz o que não foi lido e como resolver.
    #[test]
    fn sem_o_exiftool_a_falha_diz_o_que_fazer() {
        assert!(localizar(&[], Path::new("foto.jpg")).is_none());
        assert!(AUSENTE.contains("não foram lidos") && AUSENTE.contains("Configurações"), "{AUSENTE}");
    }

    #[test]
    fn aviso_de_dado_binario_nao_vira_titulo() {
        let campos = objeto(json!({ "File:MIMEType": "video/mp4", "QuickTime:Title": "(Binary data 10 bytes, use -b option to extract)" }));
        let achados = mapear(campos, true).unwrap();
        assert!(achados.dados.iter().all(|d| !d.valor.to_string().contains("Binary data")));
        assert!(achados.brutos.iter().all(|b| !b.valor.contains("Binary data")));
    }

    #[test]
    fn mapeia_campos_uteis_e_guarda_o_resto() {
        let achados = mapear(
            objeto(json!({
                "SourceFile": "C:/a.jpg",
                "ExifTool:ExifToolVersion": 13.71,
                "System:FileName": "a.jpg",
                "File:FileType": "JPEG",
                "File:Comment": "comentário do JPEG",
                "IFD0:Artist": "Maria",
                "XMP-dc:Creator": ["Maria", "João"],
                "PDF:Creator": "Editor X",
                "ExifIFD:DateTimeOriginal": "2024:03:05 14:07:09",
                "ExifIFD:OffsetTimeOriginal": "-03:00",
                "ExifIFD:CreateDate": "2024:03:05 14:07:09",
                "IFD0:ModifyDate": "0000:00:00 00:00:00",
                "Composite:GPSDateTime": "2024:03:05 17:07:09.5Z",
                "IFD0:Orientation": "Rotate 90 CW"
            })),
            true,
        )
        .unwrap();

        let dados: Vec<_> = achados.dados.iter().map(|d| (&*d.campo, d.valor.to_string())).collect();
        let esperado = [
            ("Autor", "Maria"),
            ("Autor", "Maria, João"),
            ("Comentário", "comentário do JPEG"),
            ("Programa de origem", "Editor X"),
            ("Capturado em", "05/03/2024 14:07:09 (UTC-03:00)"),
            ("Data de criação", "05/03/2024 14:07:09 (fuso não informado)"),
            ("Data de modificação", "0000:00:00 00:00:00"),
            ("Data do GPS", "05/03/2024 17:07:09 (UTC+00:00)"),
        ];
        assert_eq!(dados, esperado.map(|(c, v)| (c, v.to_string())));
        assert!(achados.dados.iter().all(|d| d.certeza == Certeza::Indicio));
        assert_eq!(achados.dados[4].fonte, "ExifTool, grupo ExifIFD, campo DateTimeOriginal (fuso do campo OffsetTimeOriginal)");
        let brutos: Vec<_> = achados.brutos.iter().map(|b| (b.grupo.as_str(), &*b.campo)).collect();
        assert_eq!(brutos, [("ExifIFD", "OffsetTimeOriginal"), ("IFD0", "Orientation"), ("ExifTool", "ExifToolVersion")]);
    }

    #[test]
    fn palavras_chave_do_xmp_ficam_no_app() {
        let campos = objeto(json!({ "XMP-dc:Subject": ["gabarito", "sigilo"], "PDF:Subject": "Avaliação" }));
        let dados = mapear(campos, true).unwrap().dados;
        let achar = |campo: &str| dados.iter().find(|d| d.campo == campo).unwrap();
        assert!(!achar("Palavras-chave").liberado && achar("Palavras-chave").valor.to_string().contains("gabarito"));
        assert!(!achar("Assunto").liberado && achar("Assunto").valor.to_string() == "Avaliação");
    }

    #[test]
    fn formato_desconhecido_nao_e_falha_e_arquivo_ruim_e() {
        let responder = |erro: &str| mapear(objeto(json!({ "ExifTool:Error": erro, "System:FileSize": "3 bytes" })), true);
        let desconhecido = responder("Unknown file type").unwrap();
        assert!(desconhecido.dados.is_empty() && desconhecido.brutos.is_empty());
        assert!(responder("File format error").err().unwrap().to_string().contains("estrutura está quebrada"));
    }

    #[test]
    fn o_tempo_acompanha_o_tamanho_e_tem_teto() {
        for (tamanho, segundos) in [(0, 40), (1 << 20, 40), (250 << 20, 60), (u64::MAX, 120)] {
            assert_eq!(tempo_limite(tamanho), Duration::from_secs(segundos), "{tamanho}");
        }
    }

    #[test]
    fn o_nome_do_arquivo_nunca_vira_argumento() {
        let linha = linha_do_caminho(Path::new("-if.jpg")).unwrap();
        assert!(!linha.starts_with('-') && linha.ends_with("\\-if.jpg\n"), "{linha}");
        assert!(linha_do_caminho(Path::new("C:\\a\n-b.jpg")).is_err());
        assert_eq!(linha_do_caminho(Path::new(r"\\?\C:\a.jpg")).unwrap(), "C:\\a.jpg\n");
        assert_eq!(&ARGUMENTOS[..2], ["-config", ""]);
    }

    #[test]
    fn ignora_programa_ausente_ou_na_pasta_do_arquivo() {
        let do_arquivo = tempfile::tempdir().unwrap();
        let instalacao = tempfile::tempdir().unwrap();
        let plantado = do_arquivo.path().join(PROGRAMA);
        let instalado = instalacao.path().join(PROGRAMA);
        std::fs::write(&plantado, "x").unwrap();
        let arquivo = do_arquivo.path().join("a.jpg");
        let lista = [PathBuf::from(PROGRAMA), plantado, instalado.clone()];
        assert_eq!(localizar(&lista, &arquivo), None);
        std::fs::write(&instalado, "x").unwrap();
        assert_eq!(localizar(&lista, &arquivo), Some(instalado));
    }
}
