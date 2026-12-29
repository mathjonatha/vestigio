use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::ole::{self, Ole};
use crate::{Alerta, Dado, Erro, Fixo, TipoSecao, formatos};

/// Formato real, pela assinatura do conteúdo, comparado com a extensão.
pub(crate) struct Tipo;

/// Extensões diferentes para o mesmo formato. A primeira é a que o `infer` devolve.
const SINONIMOS: &[&[&str]] =
    &[&["jpg", "jpeg", "jpe", "jfif"], &["tif", "tiff"], &["heif", "heic", "hif"], &["mp4", "m4v"], &["htm", "html"], &["mid", "midi"]];

/// Variantes que o conteúdo sozinho não separa (modelos e arquivos com macro).
const VARIANTES: &[(&str, &[&str])] =
    &[("docx", &["docm", "dotx", "dotm"]), ("xlsx", &["xlsm", "xltx", "xltm"]), ("pptx", &["pptm", "potx", "potm", "ppsx", "ppsm"])];

/// Formatos que são um ZIP por dentro e podem ser reconhecidos só como ZIP.
const BASEADOS_EM_ZIP: &[&str] = &["docx", "xlsx", "pptx", "odt", "ods", "odp", "epub", "jar", "apk"];

/// Formatos da v1 que sempre têm assinatura: sem ela, a extensão é suspeita.
const COM_ASSINATURA: &[&str] = &["jpg", "png", "heif", "tif", "pdf", "docx", "xlsx", "pptx", "mp4", "mov", "mp3", "zip"];

/// O que o conteúdo é.
struct Formato {
    nome: String,
    mime: String,
    /// Extensões que combinam com o conteúdo.
    extensoes: Vec<String>,
    /// Algo que vale dizer sobre como o formato foi reconhecido.
    nota: Option<Fixo>,
}

impl Formato {
    fn novo(extensao: &str, mime: &str) -> Self {
        let mut extensoes = vec![extensao.to_owned()];
        if let Some((_, variantes)) = VARIANTES.iter().find(|(e, _)| *e == extensao) {
            extensoes.extend(variantes.iter().map(|v| v.to_string()));
        }
        Self { nome: extensao.to_uppercase(), mime: mime.into(), extensoes, nota: None }
    }
}

impl Analisador for Tipo {
    fn nome(&self) -> &'static str {
        "tipo do arquivo"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Identificacao
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        const FONTE: &str = "Assinatura no início do conteúdo";
        let extensao = amostra.extensao();
        let formato = identificar(amostra);

        let mut achados = Achados::default();
        achados.dados.push(match &formato {
            // Nome e MIME saem das tabelas do programa.
            Some(f) => Dado::fato("Tipo real", format!("{} ({})", f.nome, f.mime), FONTE).liberar(),
            None => Dado::indicio("Tipo real", "Não reconhecido", FONTE),
        });
        if let Some(nota) = formato.as_ref().and_then(|f| f.nota.as_ref()) {
            achados.dados.push(Dado::fato("Observação sobre o formato", nota.clone(), FONTE));
        }
        achados.dados.push(match &extensao {
            // Vem do nome do arquivo, que quem pediu a análise já conhece.
            Some(e) => Dado::fato("Extensão", format!(".{e}"), "Nome do arquivo").liberar(),
            None => Dado::fato("Extensão", "Sem extensão", "Nome do arquivo"),
        });
        let aceitas = formato.as_ref().map(|f| f.extensoes.as_slice());
        if let Some(extensao) = extensao.filter(|e| !combina(aceitas, e)) {
            let detalhe = match &formato {
                Some(f) => format!("O nome termina em .{extensao}, mas o conteúdo é {}.", f.nome),
                None => format!("O nome termina em .{extensao}, mas o conteúdo não tem a assinatura desse formato."),
            };
            let descricao = "O nome do arquivo sugere um formato, e o conteúdo mostra outro.";
            achados.alertas.push(Alerta::novo("A extensão não combina com o conteúdo", descricao).com_detalhe(detalhe));
        }
        Ok(achados)
    }
}

/// O tipo reconhecido pelo conteúdo, para quem decide o que fazer com o arquivo.
pub(super) fn mime_reconhecido(amostra: &Amostra) -> Option<String> {
    identificar(amostra).map(|f| f.mime)
}

fn identificar(amostra: &Amostra) -> Option<Formato> {
    let inicio = amostra.inicio.as_slice();
    // O `infer` chama todo contêiner OLE de instalador (MSI).
    if ole::e_ole(inicio) {
        return Some(formato_ole(ole::classificar(amostra)));
    }
    if let Some(tipo) = infer::get(inicio) {
        return Some(Formato::novo(tipo.extension(), tipo.mime_type()));
    }
    if let Some(antes) = formatos::posicao_do_pdf(inicio) {
        let mut formato = Formato::novo("pdf", "application/pdf");
        if antes > 0 {
            formato.nota = Some(Fixo::compor(&[&"Há ", &antes, &" bytes antes do cabeçalho %PDF-; a norma tolera até 1024"]));
        }
        return Some(formato);
    }
    if formatos::e_bigtiff(inicio) {
        let mut formato = Formato::novo("tif", "image/tiff");
        formato.nota = Some("BigTIFF, a variante do TIFF para arquivos grandes".into());
        return Some(formato);
    }
    if formatos::e_heif(inicio) {
        return Some(Formato::novo("heif", "image/heif"));
    }
    formatos::e_mp3(inicio).then(|| Formato::novo("mp3", "audio/mpeg"))
}

fn formato_ole(ole: Ole) -> Formato {
    let montar = |nome: &str, mime: &str, extensoes: &[&str]| Formato {
        nome: nome.into(),
        mime: mime.into(),
        extensoes: extensoes.iter().map(|e| e.to_string()).collect(),
        nota: None,
    };
    const ANTIGO: &str = "application/x-ole-storage";
    match ole {
        Ole::Word => montar("DOC", "application/msword", &["doc", "dot"]),
        Ole::Excel => montar("XLS", "application/vnd.ms-excel", &["xls", "xlt", "xla"]),
        Ole::PowerPoint => montar("PPT", "application/vnd.ms-powerpoint", &["ppt", "pot", "pps"]),
        Ole::Mensagem => montar("MSG", "application/vnd.ms-outlook", &["msg", "oft"]),
        Ole::Instalador => montar("MSI", "application/x-msi", &["msi", "msp", "mst"]),
        Ole::Cifrado => montar(
            "documento do Office protegido por senha",
            ANTIGO,
            &["docx", "docm", "dotx", "dotm", "xlsx", "xlsm", "xltx", "xltm", "pptx", "pptm", "potx", "potm", "ppsx", "ppsm"],
        ),
        // Sem saber o que é, só se acusa a extensão que nunca é um contêiner OLE.
        Ole::Outro => montar(
            "um contêiner OLE da Microsoft",
            ANTIGO,
            &["doc", "dot", "xls", "xlt", "xla", "ppt", "pot", "pps", "msg", "oft", "msi", "msp", "mst", "vsd", "pub", "mpp", "db"],
        ),
    }
}

fn combina(aceitas: Option<&[String]>, extensao: &str) -> bool {
    let extensao = normalizar(extensao);
    match aceitas {
        Some(aceitas) => {
            aceitas.iter().any(|a| normalizar(a) == extensao)
                || (aceitas.iter().any(|a| a == "zip") && BASEADOS_EM_ZIP.contains(&sem_variante(extensao)))
        }
        None => !COM_ASSINATURA.contains(&extensao),
    }
}

fn normalizar(extensao: &str) -> &str {
    SINONIMOS.iter().find(|grupo| grupo.contains(&extensao)).map_or(extensao, |grupo| grupo[0])
}

fn sem_variante(extensao: &str) -> &str {
    VARIANTES.iter().find(|(_, v)| v.contains(&extensao)).map_or(extensao, |(e, _)| e)
}

#[cfg(test)]
mod testes {
    use super::{Formato, combina};

    #[test]
    fn compara_extensao_com_conteudo() {
        for (real, extensao, esperado) in [
            (Some("jpg"), "jpeg", true),
            (Some("heif"), "heic", true),
            (Some("zip"), "docx", true),
            (Some("zip"), "xlsm", true),
            (Some("docx"), "docm", true),
            (Some("pptx"), "ppsx", true),
            (Some("docx"), "xlsm", false),
            (Some("pdf"), "jpg", false),
            (Some("docx"), "zip", false),
            (None, "txt", true),
            (None, "png", false),
        ] {
            let formato = real.map(|r| Formato::novo(r, ""));
            let aceitas = formato.as_ref().map(|f| f.extensoes.as_slice());
            assert_eq!(combina(aceitas, extensao), esperado, "{real:?} com .{extensao}");
        }
    }
}
