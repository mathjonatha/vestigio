//! Um analisador por assunto. Para criar outro: arquivo novo aqui e uma linha em [`TODOS`].

mod c2pa;
mod camera;
mod caracteres;
mod codigos;
mod dentro;
mod dentro_imagem;
mod email;
mod email_msg;
pub(crate) mod exiftool;
pub(crate) mod figuras;
pub(crate) mod imagem;
mod imagem_jpeg;
pub(crate) mod integridade;
pub(crate) mod leitura;
mod miniatura;
mod nome;
mod ocr;
mod office;
mod office_revisoes;
pub(crate) mod origem;
mod pdf;
mod pdf_assinatura;
mod pdf_conteudo;
mod pdf_documento;
mod pdf_estrutura;
mod pdf_identidade;
mod pdf_oculto;
mod pdf_restos;
mod pdf_texto;
mod pdf_versoes;
pub(crate) mod sistema;
pub(crate) mod tipo;
mod zip;

pub(crate) use pdf::ALERTA_REGRAVADO;
pub(crate) use pdf_documento::Carregado;
pub(crate) use pdf_versoes::ALERTA_RETIRADO;

use crate::amostra::Amostra;
use crate::{Alerta, CampoBruto, Dado, Erro, TipoSecao};

pub(crate) trait Analisador: Sync {
    fn nome(&self) -> &'static str;
    fn secao(&self) -> TipoSecao;

    /// Separa os dados dentro da seção; usado nos metadados, um grupo por analisador.
    fn grupo(&self) -> Option<&'static str> {
        None
    }

    /// Um analisador que não se aplica ao formato devolve [`Achados`] vazio.
    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro>;
}

#[derive(Default)]
pub(crate) struct Achados {
    pub dados: Vec<Dado>,
    pub alertas: Vec<Alerta>,
    /// Campos que só vão no JSON.
    pub brutos: Vec<CampoBruto>,
    /// O que não pôde ser lido, quando o resto foi.
    pub falhas: Vec<Erro>,
    /// O formato não é deste analisador: não é o mesmo que ter olhado e não achado.
    pub nao_se_aplica: bool,
    /// Arquivos de dentro, com os seus próprios dados.
    pub filhos: Vec<crate::Filho>,
}

impl Achados {
    pub fn nao_se_aplica() -> Self {
        Self { nao_se_aplica: true, ..Default::default() }
    }
}

/// Na ordem em que as seções aparecem no laudo.
pub(crate) const TODOS: &[&dyn Analisador] = &[
    &tipo::Tipo,
    &integridade::Integridade,
    &sistema::Sistema,
    &origem::Zona,
    &nome::Nome,
    &pdf::Pdf,
    &pdf_versoes::Versoes,
    &pdf_restos::Restos,
    &pdf_oculto::Oculto,
    &pdf_identidade::Identidade,
    &caracteres::Caracteres,
    &office::Office,
    &imagem::Imagem,
    &codigos::Codigos,
    &ocr::Ocr,
    &email::Email,
    &dentro::Dentro,
    &zip::Zip,
    &c2pa::C2pa,
    &exiftool::ExifTool,
];
