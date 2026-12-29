//! O que o arquivo carrega: figuras, anexos e entradas, de PDF, Office, ZIP e e-mail.
//! Cada um é examinado na memória, com tetos de profundidade, de quantidade e de bytes
//! somados, e o que se acha é dele, e não de quem o contém.

use std::io::{Cursor, Read, Seek};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::time::Duration;

use lopdf::{Dictionary, Document, Object, Stream};
use mail_parser::MessageParser;
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use super::{
    ALERTA_REGRAVADO, ALERTA_RETIRADO, Achados, Analisador, caracteres, codigos, dentro_imagem, email, email_msg, imagem, ocr, office, pdf,
    pdf_documento, pdf_identidade, pdf_oculto, pdf_restos, pdf_versoes,
};
use crate::amostra::Amostra;
use crate::ole;
use crate::pacote::{office_no_padrao, parece_zip, tipo_de_office};
use crate::{Alerta, Dado, Erro, Filho, Fixo, TipoSecao, Valor, limites, prazo};

pub(crate) struct Dentro;

/// O próprio arquivo é o nível 0; além deste nada é aberto.
const MAX_NIVEL: usize = 3;
/// Quantos aparecem no laudo.
const MAX_FILHOS: usize = 200;
/// Quantos são abertos, apareçam ou não.
const MAX_EXAMINADOS: usize = 2000;
const MAX_ITEM: u64 = 32 * 1024 * 1024;
/// Somando todos os níveis, já descompactado.
const MAX_SOMA: u64 = 128 * 1024 * 1024;
/// A leitura de texto custa uma fração de segundo por figura; o prazo corta antes disto
/// num documento pesado.
const MAX_FIGURAS_LIDAS: usize = 60;
/// O que se guarda do prazo para listar o resto: procurar texto e código é o que mais
/// custa, e não pode deixar anexos e entradas sem exame.
const RESERVA: Duration = Duration::from_millis(1500);
const ENTRADA: &str = "Entrada do compactado";
/// Os leitores de conteúdo do arquivo principal, rodados também nos documentos de dentro.
const DE_CONTEUDO: &[&dyn Analisador] = &[
    &pdf::Pdf,
    &pdf_versoes::Versoes,
    &pdf_restos::Restos,
    &pdf_oculto::Oculto,
    &pdf_identidade::Identidade,
    &caracteres::Caracteres,
    &office::Office,
    &email::Email,
];
/// O que de um arquivo de dentro pode sair do app: o aparelho e o programa. Autor, título
/// e empresa, que saem quando são do documento, aqui são de outro arquivo e ficam.
const LIBERAVEIS: &[&str] = &[
    "Câmera",
    "Fabricante da câmera",
    "Lente",
    "Programa",
    "Programa de origem",
    "Produtor",
    "Versão do programa",
    "Proteção",
    "Assinatura do domínio (DKIM)",
    "Conferências anotadas pelo servidor",
    "Caminho da mensagem",
    "Tipo de documento",
    "Macro",
    "Formato da mensagem",
    "Controle de alterações",
    "Miniatura do documento",
    "Miniatura guardada na imagem",
    "O que há depois do fim",
    "Versão do PDF",
];

#[derive(Clone, Copy, PartialEq)]
enum Formato {
    Imagem(&'static str),
    Pdf,
    Zip,
    Office(&'static str),
    Eml,
    Msg,
    Outro(&'static str),
}

struct Coleta {
    filhos: Vec<Filho>,
    restante: u64,
    examinados: usize,
    imagens_sem_metadado: usize,
    figuras_lidas: usize,
    figuras_sem_leitura: usize,
    figuras_sem_tempo: usize,
    /// Figuras que passaram do teto de quantidade e nem foram abertas.
    figuras_alem: usize,
    outros_sem_metadado: usize,
    /// Os alertas dos arquivos de dentro, um por lugar e assunto, com os nomes.
    alertas: Vec<(&'static str, Alerta, Vec<String>)>,
    grandes: usize,
    com_senha: usize,
    /// Por que ficaram itens sem abrir, quando ficaram.
    sobrou: Option<&'static str>,
}

impl Coleta {
    /// Acabou o tempo ou o teto de bytes: o que falta é uma falha.
    fn sem_recursos(&self) -> bool {
        self.restante == 0 || prazo::esgotado()
    }

    /// Há figuras ou entradas demais para listar ou abrir.
    fn lotado(&self) -> bool {
        self.examinados >= MAX_EXAMINADOS || self.filhos.len() >= MAX_FILHOS
    }

    /// Anota o limite que impediu de continuar.
    fn parar(&mut self) {
        self.sobrou = Some(if self.restante == 0 {
            "os arquivos internos, somados, passam do limite de tamanho: os que sobraram não foram examinados"
        } else if prazo::esgotado() {
            "o tempo da análise acabou: os arquivos internos que sobraram não foram examinados"
        } else {
            "há arquivos internos demais: os que sobraram não foram examinados"
        });
    }

    /// Lê um item sem passar dos tetos. `None` quando ele não cabe.
    fn ler(&mut self, fonte: impl Read) -> Option<Vec<u8>> {
        let teto = self.restante.min(MAX_ITEM);
        let mut bytes = Vec::new();
        // Um byte a mais mostra que havia mais; o que se leu conta mesmo se falhar.
        let lido = fonte.take(teto + 1).read_to_end(&mut bytes);
        self.restante = self.restante.saturating_sub(bytes.len() as u64);
        if bytes.len() as u64 > teto {
            self.grandes += 1;
            return None;
        }
        lido.ok().map(|_| bytes)
    }

    /// Para o que já veio pronto do contêiner, contado do mesmo jeito.
    fn aceitar(&mut self, bytes: Vec<u8>) -> Option<Vec<u8>> {
        self.ler(Cursor::new(bytes))
    }

    fn visitar(&mut self, papel: &'static str, nome: Option<String>, bytes: &[u8], dentro_de: Option<usize>, nivel: usize) {
        // Figuras demais é o normal de um documento ilustrado: só são contadas.
        if self.lotado() && !self.sem_recursos() && e_figura(papel) {
            self.figuras_alem += 1;
            return;
        }
        if self.lotado() || self.sem_recursos() {
            self.parar();
            return;
        }
        self.examinados += 1;
        let formato = formato(bytes);
        let mut achados = Achados::default();
        let mut alertas = Vec::new();
        let mut incompleto: Vec<Fixo> = Vec::new();
        match formato {
            Formato::Imagem(_) => {
                let (dados, dos_dados) = imagem::examinar(bytes);
                achados.dados = dentro_imagem::ler(bytes);
                achados.dados.extend(dados);
                alertas = dos_dados;
                if prazo::restante() > RESERVA {
                    if let Some(cinza) = codigos::cinza_de(bytes) {
                        achados.dados.extend(codigos::dados(&codigos::ler_com_lado(&cinza, codigos::LADO_DE_FIGURA)));
                    }
                    if ocr::serve(bytes) {
                        self.texto_da_figura(bytes, &mut achados.dados, &mut incompleto);
                    }
                } else {
                    self.figuras_sem_tempo += 1;
                    if !achados.dados.is_empty() {
                        incompleto.push("o tempo da análise acabou antes de o texto e os códigos desta figura serem procurados".into());
                    }
                }
            }
            Formato::Pdf | Formato::Office(_) | Formato::Eml | Formato::Msg => {
                self.conteudo(formato, nome.as_deref(), bytes, &mut achados.dados, &mut alertas, &mut incompleto);
            }
            _ => {}
        }
        // Sem nada a dizer, figura e entrada de compactado só são contadas: podem ser
        // milhares, e o leitor de ZIP já lista os nomes.
        if achados.dados.is_empty() && incompleto.is_empty() {
            match formato {
                Formato::Imagem(_) => {
                    self.imagens_sem_metadado += 1;
                    return;
                }
                Formato::Outro(_) if papel == ENTRADA => {
                    self.outros_sem_metadado += 1;
                    return;
                }
                _ => {}
            }
        }
        let abre = matches!(formato, Formato::Pdf | Formato::Zip | Formato::Office(_) | Formato::Eml | Formato::Msg);
        if abre && nivel >= MAX_NIVEL {
            incompleto.push("está no limite de profundidade: o que há dentro dele não foi aberto".into());
        }
        self.subir(papel, nome.as_deref(), alertas);
        let posicao = self.filhos.len();
        self.filhos.push(Filho {
            dentro_de,
            papel: papel.into(),
            nome,
            tipo: rotulo(formato).into(),
            tamanho: bytes.len() as u64,
            sha256: Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect(),
            dados: achados.dados,
            incompleto,
        });
        if nivel >= MAX_NIVEL {
            return;
        }
        let dono = Some(posicao);
        match formato {
            Formato::Pdf => {
                let Ok((documento, _)) = pdf_documento::carregar(bytes) else { return };
                if documento.trailer.has(b"Encrypt") && !documento.was_encrypted() {
                    self.filhos[posicao].incompleto.push("exige senha: não foi aberto".into());
                    return;
                }
                self.pdf(&documento, dono, nivel + 1);
            }
            Formato::Zip | Formato::Office(_) => {
                let Ok(mut zip) = ZipArchive::new(Cursor::new(bytes)) else {
                    self.filhos[posicao].incompleto.push("está corrompido: não foi aberto".into());
                    return;
                };
                let de_office = office_no_padrao(&nomes_de(&zip));
                self.zip(&mut zip, de_office, dono, nivel + 1);
            }
            Formato::Eml => {
                if let Some(mensagem) = MessageParser::default().parse(bytes) {
                    self.anexos(email::anexos(&mensagem), dono, nivel + 1);
                }
            }
            Formato::Msg => {
                if let Ok(mut mensagem) = cfb::CompoundFile::open(Cursor::new(bytes)) {
                    let (anexos, _) = email_msg::anexos(&mut mensagem);
                    self.anexos(anexos, dono, nivel + 1);
                }
            }
            _ => {}
        }
    }

    /// Roda num documento de dentro o que se roda num documento aberto direto. O que não
    /// der para examinar fica dito nele.
    fn conteudo(
        &mut self,
        formato: Formato,
        nome: Option<&str>,
        bytes: &[u8],
        dados: &mut Vec<Dado>,
        alertas: &mut Vec<Alerta>,
        incompleto: &mut Vec<Fixo>,
    ) {
        // A extensão que o conteúdo pede, quando o nome não diz: os leitores a consultam.
        let nome = nome.unwrap_or(match formato {
            Formato::Eml => "anexo.eml",
            Formato::Msg => "anexo.msg",
            _ => "anexo",
        });
        let amostra = Amostra::da_memoria(nome, Rc::from(bytes));
        for analisador in DE_CONTEUDO {
            if prazo::esgotado() {
                incompleto.push("o tempo da análise acabou antes de o conteúdo ser todo examinado".into());
                return;
            }
            match catch_unwind(AssertUnwindSafe(|| analisador.analisar(&amostra))) {
                Ok(Ok(mut achados)) => {
                    let mut brutos = Vec::new();
                    limites::aplicar(analisador.nome(), &mut achados.dados, &mut achados.alertas, &mut brutos);
                    for dado in achados.dados {
                        // Dois leitores podem dizer o mesmo.
                        if !dados.iter().any(|d| d.campo == dado.campo && d.valor == dado.valor && d.fonte == dado.fonte) {
                            dados.push(dado);
                        }
                    }
                    alertas.extend(achados.alertas);
                    incompleto.extend(achados.falhas.into_iter().map(motivo));
                }
                Ok(Err(erro)) => incompleto.push(motivo(erro)),
                Err(_) => incompleto.push("um leitor parou de forma inesperada neste arquivo".into()),
            }
        }
        if alertas.iter().any(|a| a.titulo == ALERTA_RETIRADO) {
            alertas.retain(|a| a.titulo != ALERTA_REGRAVADO);
        }
    }

    /// O que alerta num arquivo de dentro alerta no laudo, dizendo de que lugar veio.
    fn subir(&mut self, papel: &'static str, nome: Option<&str>, alertas: Vec<Alerta>) {
        for alerta in alertas {
            let quem = [nome.unwrap_or("(sem nome)"), alerta.detalhe.as_deref().unwrap_or_default()].join(" ").trim().to_owned();
            match self.alertas.iter_mut().find(|(p, a, _)| *p == papel && a.titulo == alerta.titulo) {
                Some((.., nomes)) => nomes.push(quem),
                None => self.alertas.push((papel, alerta, vec![quem])),
            }
        }
    }

    /// O texto de uma figura, que pode ser o print de uma questão. Só nas primeiras: cada
    /// leitura custa uma fração de segundo.
    fn texto_da_figura(&mut self, bytes: &[u8], dados: &mut Vec<Dado>, incompleto: &mut Vec<Fixo>) {
        // O limite de quantidade não é falha: conta-se quantas ficaram.
        if self.figuras_lidas >= MAX_FIGURAS_LIDAS {
            self.figuras_sem_leitura += 1;
            return;
        }
        self.figuras_lidas += 1;
        match ocr::ler(bytes) {
            Ok(linhas) => dados.extend(ocr::dados(&linhas)),
            Err(motivo) => incompleto.push(motivo),
        }
    }

    /// Um PDF guarda figuras também como pontos soltos, sem formato de arquivo. Delas só
    /// interessa o código que mostrem.
    fn figura_sem_jpeg(&mut self, documento: &Document, fluxo: &Stream, numero: u32, dentro_de: Option<usize>) {
        if prazo::restante() <= RESERVA {
            return;
        }
        let teto = self.restante.min(MAX_ITEM);
        let Some((cinza, pontos)) = codigos::cinza_do_pdf(documento, fluxo, teto) else { return };
        self.restante = self.restante.saturating_sub(pontos.len() as u64);
        let dados = codigos::dados(&codigos::ler_com_lado(&cinza, codigos::LADO_DE_FIGURA));
        if !dados.is_empty() {
            self.examinados += 1;
            self.filhos.push(Filho {
                dentro_de,
                papel: "Figura do PDF".into(),
                nome: Some(format!("objeto {numero}")),
                tipo: "Imagem sem formato de arquivo".into(),
                tamanho: pontos.len() as u64,
                sha256: Sha256::digest(&pontos).iter().map(|b| format!("{b:02x}")).collect(),
                dados,
                incompleto: Vec::new(),
            });
        }
    }

    /// O que foi colado depois do fim de uma imagem.
    fn depois_do_fim(&mut self, amostra: &Amostra) {
        if !amostra.inicio.starts_with(&[0xFF, 0xD8, 0xFF]) && !amostra.inicio.starts_with(b"\x89PNG") {
            return;
        }
        let Ok(arquivo) = amostra.abrir_leitura() else { return };
        let mut bytes = Vec::new();
        if arquivo.take(MAX_SOMA).read_to_end(&mut bytes).is_err() {
            return;
        }
        let Some(sobra) = imagem::fim_da_imagem(&bytes).and_then(|fim| bytes.get(fim..)) else { return };
        if matches!(imagem::classificar(sobra), imagem::Sobra::Arquivo(_) | imagem::Sobra::OutraImagem | imagem::Sobra::Video)
            && let Some(sobra) = self.aceitar(sobra.to_vec())
        {
            self.visitar("Depois do fim da imagem", None, &sobra, None, 1);
        }
    }

    fn anexos(&mut self, anexos: Vec<email::Anexo>, dentro_de: Option<usize>, nivel: usize) {
        for anexo in anexos {
            if let Some(bytes) = self.aceitar(anexo.bytes) {
                self.visitar("Anexo do e-mail", anexo.nome, &bytes, dentro_de, nivel);
            }
        }
    }

    /// De um documento do Office interessam as figuras e o que foi embutido nele; de um
    /// compactado, tudo.
    fn zip<R: Read + Seek>(&mut self, zip: &mut ZipArchive<R>, de_office: bool, dentro_de: Option<usize>, nivel: usize) {
        for i in 0..zip.len() {
            let Ok(nome) = zip.by_index_raw(i).map(|e| String::from_utf8_lossy(e.name_raw()).into_owned()) else { continue };
            let baixo = nome.to_ascii_lowercase();
            let papel = if !de_office {
                ENTRADA
            } else if baixo.contains("/media/") {
                "Figura do documento"
            } else if baixo.contains("/embeddings/") {
                "Arquivo incorporado no documento"
            } else if baixo.starts_with("docprops/thumbnail.") {
                "Miniatura do documento"
            } else {
                continue;
            };
            if nome.ends_with('/') {
                continue;
            }
            // Só o que seria examinado conta como sobra.
            if self.sem_recursos() {
                self.parar();
                return;
            }
            if self.lotado() && e_figura(papel) {
                self.figuras_alem += 1;
                continue;
            }
            let bytes = match zip.by_index(i) {
                Ok(fluxo) => self.ler(fluxo),
                Err(zip::result::ZipError::UnsupportedArchive(motivo)) if motivo.contains("assword") => {
                    self.com_senha += 1;
                    None
                }
                Err(_) => None,
            };
            if let Some(bytes) = bytes {
                self.visitar(papel, Some(nome), &bytes, dentro_de, nivel);
            }
        }
    }

    /// Figuras JPEG, que guardam os metadados da câmera, e arquivos anexados.
    fn pdf(&mut self, documento: &Document, dentro_de: Option<usize>, nivel: usize) {
        for (&(numero, _), objeto) in &documento.objects {
            if self.sem_recursos() {
                self.parar();
                return;
            }
            let figura =
                matches!(objeto, Object::Stream(f) if f.dict.get(b"Subtype").and_then(Object::as_name).is_ok_and(|n| n == b"Image"));
            // Sem lugar para listar, a figura é só contada, sem gastar para abri-la.
            if figura && self.lotado() {
                self.figuras_alem += 1;
                continue;
            }
            if let Object::Stream(fluxo) = objeto
                && fluxo.dict.get(b"Subtype").and_then(Object::as_name).is_ok_and(|n| n == b"Image")
            {
                self.figura_sem_jpeg(documento, fluxo, numero, dentro_de);
            }
            if let Object::Stream(fluxo) = objeto
                && fluxo.dict.get(b"Subtype").and_then(Object::as_name).is_ok_and(|n| n == b"Image")
                && let Some(jpeg) = jpeg(fluxo, self.restante.min(MAX_ITEM))
                && let Some(bytes) = self.aceitar(jpeg)
            {
                let nome = Some(format!("objeto {numero}"));
                self.visitar("Figura do PDF", nome, &bytes, dentro_de, nivel);
            }
            let Some(dicionario) = dicionario(objeto) else { continue };
            // A especificação de arquivo pode estar solta ou dentro de uma anotação.
            let anotacao = dicionario.get(b"FS").ok().and_then(|o| o.as_dict().ok());
            for especificacao in [Some(dicionario), anotacao].into_iter().flatten() {
                if let Some((nome, bytes)) = anexo(documento, especificacao, self.restante.min(MAX_ITEM))
                    && let Some(bytes) = self.aceitar(bytes)
                {
                    self.visitar("Anexo do PDF", nome, &bytes, dentro_de, nivel);
                }
            }
        }
    }
}

fn e_figura(papel: &str) -> bool {
    papel.starts_with("Figura") || papel.starts_with("Miniatura")
}

fn dicionario(objeto: &Object) -> Option<&Dictionary> {
    match objeto {
        Object::Dictionary(d) => Some(d),
        Object::Stream(s) => Some(&s.dict),
        _ => None,
    }
}

/// Os bytes JPEG de uma figura, quando ela é guardada assim.
fn jpeg(fluxo: &Stream, teto: u64) -> Option<Vec<u8>> {
    let filtros = fluxo.filters().ok()?;
    match filtros.as_slice() {
        [b"DCTDecode"] => Some(fluxo.content.clone()),
        [b"FlateDecode", b"DCTDecode"] => {
            let mut so_flate = fluxo.clone();
            so_flate.dict.set("Filter", Object::Name(b"FlateDecode".to_vec()));
            so_flate.get_plain_content_with_limit(usize::try_from(teto).ok()?).ok()
        }
        _ => None,
    }
}

fn anexo(documento: &Document, especificacao: &Dictionary, teto: u64) -> Option<(Option<String>, Vec<u8>)> {
    let ef = documento.dereference(especificacao.get(b"EF").ok()?).ok()?.1.as_dict().ok()?;
    let referencia = ef.get(b"UF").or_else(|_| ef.get(b"F")).ok()?;
    let fluxo = documento.dereference(referencia).ok()?.1.as_stream().ok()?;
    let teto = usize::try_from(teto).ok()?;
    let bytes = if fluxo.dict.has(b"Filter") { fluxo.get_plain_content_with_limit(teto).ok()? } else { fluxo.content.clone() };
    let nome = pdf::texto(documento, especificacao, b"UF").or_else(|| pdf::texto(documento, especificacao, b"F"));
    Some((nome, bytes))
}

fn nomes_de<R: Read + Seek>(zip: &ZipArchive<R>) -> Vec<String> {
    zip.file_names_raw().map(|n| String::from_utf8_lossy(n).into_owned()).collect()
}

fn formato(bytes: &[u8]) -> Formato {
    let inicio = &bytes[..bytes.len().min(8 * 1024)];
    if pdf_documento::cabecalho(inicio).is_some() {
        return Formato::Pdf;
    }
    if parece_zip(inicio) {
        let nomes = ZipArchive::new(Cursor::new(bytes)).map(|z| nomes_de(&z));
        return nomes.ok().and_then(|n| tipo_de_office(&n)).map_or(Formato::Zip, Formato::Office);
    }
    if ole::e_ole(inicio) {
        let mensagem = cfb::CompoundFile::open(Cursor::new(bytes)).is_ok_and(|c| c.exists("/__properties_version1.0"));
        return if mensagem { Formato::Msg } else { Formato::Outro("Contêiner OLE (Office antigo ou objeto incorporado)") };
    }
    match infer::get(inicio).map(|t| t.mime_type()) {
        Some("image/jpeg") => Formato::Imagem("Imagem JPEG"),
        Some("image/png") => Formato::Imagem("Imagem PNG"),
        Some("image/tiff") => Formato::Imagem("Imagem TIFF"),
        Some("image/heif") => Formato::Imagem("Imagem HEIF"),
        Some("image/webp") => Formato::Imagem("Imagem WebP"),
        Some(mime) if mime.starts_with("image/") => Formato::Outro("Imagem de outro formato"),
        Some(mime) if mime.starts_with("video/") => Formato::Outro("Vídeo"),
        Some(mime) if mime.starts_with("audio/") => Formato::Outro("Áudio"),
        _ if email::parece_eml(inicio) => Formato::Eml,
        _ => Formato::Outro("Outro formato"),
    }
}

fn rotulo(formato: Formato) -> &'static str {
    match formato {
        Formato::Imagem(rotulo) | Formato::Office(rotulo) | Formato::Outro(rotulo) => rotulo,
        Formato::Pdf => "PDF",
        Formato::Zip => "ZIP",
        Formato::Eml => "E-mail (EML)",
        Formato::Msg => "E-mail (MSG)",
    }
}

impl Analisador for Dentro {
    fn nome(&self) -> &'static str {
        "arquivos internos"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("Arquivos internos")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        let mut coleta = Coleta {
            filhos: Vec::new(),
            restante: MAX_SOMA,
            examinados: 0,
            imagens_sem_metadado: 0,
            figuras_lidas: 0,
            figuras_sem_leitura: 0,
            figuras_sem_tempo: 0,
            figuras_alem: 0,
            outros_sem_metadado: 0,
            alertas: Vec::new(),
            grandes: 0,
            com_senha: 0,
            sobrou: None,
        };
        let ilegivel = |_| Erro::analise("o arquivo não pôde ser aberto para ver o que há dentro");
        // O nível 0 é lido do disco: um compactado pode ter gigabytes.
        if let Some(documento) = pdf_documento::do_arquivo(amostra).and_then(pdf_documento::Carregado::legivel) {
            coleta.pdf(documento, None, 1);
        } else if parece_zip(&amostra.inicio) {
            let arquivo = amostra.abrir_leitura().map_err(ilegivel)?;
            // Um ZIP quebrado já é falha do leitor de ZIP.
            if let Ok(mut zip) = ZipArchive::new(arquivo) {
                let de_office = office_no_padrao(&nomes_de(&zip));
                coleta.zip(&mut zip, de_office, None, 1);
            }
        } else if ole::e_ole(&amostra.inicio) {
            let arquivo = amostra.abrir_leitura().map_err(ilegivel)?;
            if let Ok(mut mensagem) = cfb::CompoundFile::open(arquivo)
                && mensagem.exists("/__properties_version1.0")
            {
                let (anexos, _) = email_msg::anexos(&mut mensagem);
                coleta.anexos(anexos, None, 1);
            }
        } else if amostra.extensao().is_some_and(|e| e == "eml") || email::parece_eml(&amostra.inicio) {
            let bytes = email::ler_arquivo(amostra)?;
            if let Some(mensagem) = MessageParser::default().parse(&bytes[..]) {
                coleta.anexos(email::anexos(&mensagem), None, 1);
            }
        }
        coleta.depois_do_fim(amostra);
        Ok(publicar(coleta))
    }
}

fn publicar(coleta: Coleta) -> Achados {
    const FONTE: &str = "Arquivos que este arquivo carrega";
    if coleta.examinados == 0 && coleta.grandes == 0 && coleta.com_senha == 0 {
        return Achados::nao_se_aplica();
    }
    let numero = |n: usize| Valor::Numero { numero: n as i64 };
    let com_gps = coleta.filhos.iter().filter(|f| f.dados.iter().any(|d| d.campo == "Localização (GPS)")).count();
    let mut achados = Achados::default();
    achados.dados.push(Dado::fato("Arquivos internos examinados", numero(coleta.examinados), FONTE));
    for (campo, n) in [
        ("Figuras internas sem metadado", coleta.imagens_sem_metadado),
        ("Outras entradas sem metadado", coleta.outros_sem_metadado),
        ("Arquivos internos com localização (GPS)", com_gps),
    ] {
        if n > 0 {
            achados.dados.push(Dado::fato(campo, numero(n), FONTE));
        }
    }
    for (papel, alerta, nomes) in coleta.alertas {
        let titulo = Fixo::compor(&[&papel, &": ", &alerta.titulo]);
        let descricao = Fixo::compor(&[&alerta.descricao, &" Isto vale para o arquivo de dentro, e não para o que o carrega."]);
        achados.alertas.push(Alerta::novo(titulo, descricao).com_detalhe(nomes.join("; ")));
    }
    let incompletos = coleta.filhos.iter().filter(|f| !f.incompleto.is_empty()).count();
    for (campo, n) in [
        ("Figuras sem a leitura de texto (limite de quantidade)", coleta.figuras_sem_leitura),
        ("Figuras não examinadas (limite de quantidade)", coleta.figuras_alem),
    ] {
        if n > 0 {
            achados.dados.push(Dado::fato(campo, numero(n), FONTE));
        }
    }
    let mut falhar = |motivo: Fixo| achados.falhas.push(Erro::analise(motivo));
    if incompletos > 0 {
        let quantos = Fixo::contar(incompletos, "arquivo interno não foi examinado", "arquivos internos não foram examinados");
        falhar(Fixo::compor(&[&quantos, &" por inteiro: cada um diz o que faltou"]));
    }
    if coleta.figuras_sem_tempo > 0 {
        let quantas = Fixo::contar(coleta.figuras_sem_tempo, "figura ficou", "figuras ficaram");
        falhar(Fixo::compor(&[&quantas, &" sem a procura de texto e de códigos porque o tempo da análise acabou"]));
    }
    if let Some(motivo) = coleta.sobrou {
        falhar(motivo.into());
    }
    if coleta.grandes > 0 {
        let quantos = Fixo::contar(coleta.grandes, "arquivo interno passa", "arquivos internos passam");
        falhar(Fixo::compor(&[&quantos, &" do limite de tamanho e não foi examinado"]));
    }
    if coleta.com_senha > 0 {
        let quantos = Fixo::contar(coleta.com_senha, "entrada tem senha", "entradas têm senha");
        falhar(Fixo::compor(&[&quantos, &": não foi examinado o que há dentro"]));
    }
    achados.filhos = coleta.filhos;
    for dado in achados.filhos.iter_mut().flat_map(|f| &mut f.dados) {
        dado.liberado &= LIBERAVEIS.contains(&&*dado.campo);
    }
    achados
}

fn motivo(erro: Erro) -> Fixo {
    match erro {
        Erro::Analise { motivo, .. } => motivo,
        _ => "o conteúdo não pôde ser lido".into(),
    }
}

#[cfg(test)]
mod testes {
    use std::io::Write;

    use super::*;

    #[test]
    fn com_o_prazo_no_fim_os_itens_ainda_sao_examinados() {
        let mut png = Vec::new();
        let mut codificador = png::Encoder::new(&mut png, 64, 64);
        codificador.set_color(png::ColorType::Grayscale);
        codificador.write_header().unwrap().write_image_data(&[200; 64 * 64]).unwrap();
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for i in 0..5 {
            zip.start_file(format!("figura{i}.png"), zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(&png).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        prazo::deixar(RESERVA / 2);
        let achados = Dentro.analisar(&Amostra::da_memoria("a.zip", Rc::from(&bytes[..]))).unwrap();
        prazo::deixar(Duration::from_secs(3600));
        let falhas: Vec<String> = achados.falhas.iter().map(ToString::to_string).collect();
        assert!(falhas.iter().any(|f| f.contains("5 figuras ficaram sem a procura de texto")), "{falhas:?}");
        assert!(!falhas.iter().any(|f| f.contains("internos demais")), "{falhas:?}");
        assert!(achados.dados.iter().any(|d| d.campo == "Arquivos internos examinados" && d.valor.to_string() == "5"));
    }
}
