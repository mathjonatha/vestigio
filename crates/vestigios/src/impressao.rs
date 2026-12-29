//! O registro de impressão do Windows (evento 307 de `PrintService/Operational`), lido
//! pelo `wevtutil` do sistema. O app nunca liga o registro nem muda nada nele.

use std::path::PathBuf;
use std::process::Command;

use quick_xml::events::Event;
use quick_xml::reader::Reader;

const REGISTRO: &str = "Microsoft-Windows-PrintService/Operational";
/// Os eventos mais novos que se examinam.
const MAX_EVENTOS: usize = 2_000;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Impresso {
    /// `SystemTime` do evento, em UTC.
    pub quando: String,
    pub documento: String,
    pub usuario: String,
    pub impressora: String,
    pub paginas: String,
}

fn wevtutil(argumentos: &[&str]) -> Result<String, &'static str> {
    let raiz = std::env::var_os("SystemRoot").ok_or("a pasta do Windows não foi encontrada")?;
    let programa = PathBuf::from(raiz).join("System32").join("wevtutil.exe");
    let saida = Command::new(programa).args(argumentos).output().map_err(|_| "o leitor de registros do Windows não abriu")?;
    if !saida.status.success() {
        return Err("o Windows não deixou ler o registro de impressão com este usuário");
    }
    Ok(String::from_utf8_lossy(&saida.stdout).into_owned())
}

/// Se o registro está ligado, e os eventos de impressão dele.
pub fn do_sistema() -> Result<(bool, String), &'static str> {
    let situacao = wevtutil(&["gl", REGISTRO])?;
    let ligado = situacao.lines().any(|l| l.trim().eq_ignore_ascii_case("enabled: true"));
    let quantos = format!("/c:{MAX_EVENTOS}");
    let eventos = wevtutil(&["qe", REGISTRO, "/q:*[System[(EventID=307)]]", "/f:xml", "/rd:true", &quantos])?;
    Ok((ligado, eventos))
}

/// Os eventos, um depois do outro, sem raiz comum.
pub fn ler(xml: &str) -> Vec<Impresso> {
    let mut leitor = Reader::from_str(xml);
    leitor.config_mut().check_end_names = false;
    let mut eventos = Vec::new();
    let mut atual = Impresso::default();
    let mut campo = String::new();
    while eventos.len() < MAX_EVENTOS {
        match leitor.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                campo = e.local_name().as_ref().to_owned();
                if campo == "TimeCreated" {
                    let hora = e.attributes().flatten().find(|a| a.key.as_ref() == "SystemTime");
                    atual.quando = hora.map(|a| a.value.into_owned()).unwrap_or_default();
                }
            }
            Ok(Event::Text(t)) => guardar(&mut atual, &campo, &t),
            Ok(Event::GeneralRef(r)) => {
                let nome = r.to_string();
                let letra = quick_xml::escape::resolve_predefined_entity(&nome).map(str::to_owned);
                let letra = letra.or_else(|| r.resolve_char_ref().ok().flatten().map(String::from));
                guardar(&mut atual, &campo, &letra.unwrap_or_default());
            }
            Ok(Event::End(e)) => {
                campo.clear();
                if e.local_name().as_ref() == "Event" {
                    eventos.push(std::mem::take(&mut atual));
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    eventos
}

/// Os parâmetros do evento 307: documento, usuário, impressora e páginas.
fn guardar(impresso: &mut Impresso, campo: &str, texto: &str) {
    let destino = match campo {
        "Param2" => &mut impresso.documento,
        "Param3" => &mut impresso.usuario,
        "Param5" => &mut impresso.impressora,
        "Param8" => &mut impresso.paginas,
        _ => return,
    };
    destino.push_str(texto);
}
