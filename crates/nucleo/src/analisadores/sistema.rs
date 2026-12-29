use std::io;
use std::time::SystemTime;

use jiff::{Timestamp, tz::TimeZone};

use super::{Achados, Analisador};
use crate::amostra::Amostra;
use crate::{Dado, Data, Erro, TipoSecao, Valor};

/// O que o sistema de arquivos sabe: tamanho e datas desta cópia.
pub(crate) struct Sistema;

impl Analisador for Sistema {
    fn nome(&self) -> &'static str {
        "sistema de arquivos"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Sistema
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        // As datas são desta cópia no disco e mudam ao copiar ou com programas comuns.
        const FONTE: &str = "Sistema de arquivos, sobre esta cópia";
        let Some(m) = &amostra.metadados else { return Ok(Achados::nao_se_aplica()) };
        let mut dados = vec![Dado::fato("Tamanho", Valor::Bytes { bytes: m.len() }, "Sistema de arquivos")];
        for (campo, data) in [("Criado em", m.created()), ("Modificado em", m.modified()), ("Acessado em", m.accessed())] {
            if let Some(data) = local_com_fuso(data) {
                dados.push(Dado::indicio(campo, data, FONTE));
            }
        }
        Ok(Achados { dados, ..Default::default() })
    }
}

/// Data local com o fuso, para não haver dúvida. `None` quando o disco não informa.
fn local_com_fuso(data: io::Result<SystemTime>) -> Option<Data> {
    let instante = Timestamp::try_from(data.ok()?).ok()?;
    let local = instante.to_zoned(TimeZone::system());
    Some(Data { local: local.datetime(), fuso: Some(local.offset()) })
}
