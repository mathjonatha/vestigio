//! O nome que o programa de origem costuma dar ao arquivo. Qualquer pessoa renomeia:
//! é um indício fraco de por onde ele passou.

use jiff::civil::DateTime;

use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::{Dado, Data, Erro, TipoSecao, Valor};

pub(crate) struct Nome;

const FONTE: &str = "Padrão do nome do arquivo";

/// Começo do nome, em minúsculas, e o que costuma dar nomes assim. `#` é um algarismo.
const PADROES: &[(&str, &str)] = &[
    ("img-########-wa####", "WhatsApp no Android"),
    ("vid-########-wa####", "WhatsApp no Android"),
    ("aud-########-wa####", "WhatsApp no Android"),
    ("ptt-########-wa####", "WhatsApp no Android (mensagem de voz)"),
    ("doc-########-wa####", "WhatsApp no Android"),
    ("whatsapp image ####-##-## at ##.##.##", "WhatsApp no computador ou na web"),
    ("whatsapp video ####-##-## at ##.##.##", "WhatsApp no computador ou na web"),
    ("whatsapp audio ####-##-## at ##.##.##", "WhatsApp no computador ou na web"),
    ("imagem do whatsapp de ####-##-##", "WhatsApp no computador ou na web"),
    ("photo_####-##-##_##-##-##", "Telegram no computador"),
    ("signal-####-##-##", "Signal"),
    ("captura de tela ####-##-## ######", "Captura de tela do Windows"),
    ("captura de tela (#", "Captura de tela do Windows"),
    ("screenshot ####-##-## ######", "Captura de tela do Windows"),
    ("screenshot (#", "Captura de tela do Windows"),
    ("screenshot_########-######", "Captura de tela do Android"),
    ("screenshot_####-##-##-##-##-##", "Captura de tela do Android"),
    ("captura de tela ####-##-## às ##.##.##", "Captura de tela do macOS"),
    ("screenshot ####-##-## at ##.##.##", "Captura de tela do macOS"),
    ("camscanner ", "CamScanner (digitalização pelo celular)"),
];

fn casa(nome: &str, padrao: &str) -> bool {
    let mut letras = nome.chars();
    padrao.chars().all(|p| letras.next().is_some_and(|c| if p == '#' { c.is_ascii_digit() } else { c == p }))
}

/// Os algarismos do trecho que casou, lidos como AAAAMMDD[hhmmss].
fn data_no_nome(trecho: &str) -> Option<Data> {
    let algarismos: Vec<u8> = trecho.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').collect();
    let numero = |de: usize, n: usize| algarismos.get(de..de + n).map(|p| p.iter().fold(0i16, |t, &d| t * 10 + i16::from(d)));
    let parte = |de| numero(de, 2).and_then(|n| i8::try_from(n).ok());
    let hora = |de| if algarismos.len() >= 14 { parte(de) } else { Some(0) };
    let ano = numero(0, 4).filter(|a| (2000..2100).contains(a))?;
    let local = DateTime::new(ano, parte(4)?, parte(6)?, hora(8)?, hora(10)?, hora(12)?, 0).ok()?;
    Some(Data { local, fuso: None })
}

impl Analisador for Nome {
    fn nome(&self) -> &'static str {
        "nome do arquivo"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Origem
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        let nome = amostra.nome().to_lowercase();
        let Some(&(padrao, programa)) = PADROES.iter().find(|(padrao, _)| casa(&nome, padrao)) else {
            return Ok(Achados::default());
        };
        let mut achados = Achados::default();
        achados.dados.push(Dado::indicio("Nome no padrão de", programa, FONTE));
        let trecho: String = nome.chars().take(padrao.chars().count()).collect();
        if let Some(data) = data_no_nome(&trecho) {
            achados.dados.push(Dado::indicio("Data escrita no nome", Valor::Data { data }, FONTE));
        }
        Ok(achados)
    }
}
