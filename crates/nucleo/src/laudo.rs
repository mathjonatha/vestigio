use serde::{Deserialize, Serialize};

use crate::texto::IntoValor;
use crate::{Data, Erro, Fixo, Valor};

/// Versão do formato JSON do laudo. A 1 não tinha o campo e guardava todo valor como texto;
/// a 3 acrescentou os cruzamentos; a 4, os arquivos de dentro.
pub const VERSAO_FORMATO: u32 = 4;

/// Número das regras do que pode sair do app (o `liberado` de cada dado e o que
/// [`Laudo::para_fora`] tira). Aumente a cada mudança delas: um laudo guardado com outro
/// número não vai para a IA (docs/arquitetura.md).
pub const REGRAS_DE_SAIDA: u32 = 6;

/// Resultado da análise de um arquivo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Laudo {
    #[serde(default = "versao_sem_campo")]
    pub versao_formato: u32,
    /// As regras de saída com que o laudo foi feito; 0 nos de antes de existirem.
    #[serde(default)]
    pub regras_de_saida: u32,
    pub nome: String,
    pub caminho: String,
    /// O SHA-256 era o mesmo antes e depois da análise.
    pub inalterado: bool,
    pub alertas: Vec<Alerta>,
    pub secoes: Vec<Secao>,
    /// Analisadores que não terminaram. O laudo mostra o que faltou em vez de esconder.
    pub falhas: Vec<Falha>,
    /// O que os leitores acharam e não tem lugar nas seções. Só aparece no JSON.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub campos_brutos: Vec<CampoBruto>,
    /// O que não combina entre os dados acima.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contradicoes: Vec<Contradicao>,
    /// O que cada analisador conseguiu fazer com este arquivo.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cobertura: Vec<Cobertura>,
    /// O que se esperava de um arquivo deste tipo e não está nele.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ausencias: Vec<Ausencia>,
    /// Todas as datas do laudo, da mais antiga à mais nova.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linha_do_tempo: Vec<Marco>,
    /// A história do arquivo, em passos.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cadeia: Vec<Passo>,
    /// O que não se sabe sobre essa história.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lacunas: Vec<Fixo>,
    /// Figuras, anexos e entradas que o arquivo carrega. O que se sabe de cada um é
    /// dele, e não do arquivo analisado: nada daqui entra nos cruzamentos.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filhos: Vec<Filho>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filho {
    /// Posição, em [`Laudo::filhos`], de quem o contém; `None` é o próprio arquivo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dentro_de: Option<usize>,
    /// Que lugar ele ocupa: figura, anexo, entrada...
    pub papel: Fixo,
    /// Nome ou caminho dentro de quem o contém. Só no app.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nome: Option<String>,
    pub tipo: Fixo,
    pub tamanho: u64,
    pub sha256: String,
    pub dados: Vec<Dado>,
    /// O que neste arquivo não foi examinado. Vazio quer dizer que o exame foi inteiro:
    /// só então `dados` sem nada é "nada encontrado".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub incompleto: Vec<Fixo>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marco {
    /// Como o arquivo registra, com ou sem fuso.
    pub quando: Data,
    /// A faixa de tempo que isso pode ser, em hora universal. Com fuso, as duas são iguais.
    pub mais_cedo: Data,
    pub mais_tarde: Data,
    /// O campo do laudo de onde a data saiu.
    pub o_que: Fixo,
    pub fonte: Fixo,
    /// Data do sistema de arquivos, sobre esta cópia, e não sobre o documento.
    pub do_sistema: bool,
    pub certeza: Certeza,
    /// A data aparece numa contradição.
    pub contradito: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passo {
    pub etapa: Etapa,
    /// Frase de um modelo do programa.
    pub frase: Fixo,
    /// Nomes, programas e endereços tirados do arquivo ou do computador. Só no app.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detalhe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quando: Option<Data>,
    pub fonte: Fixo,
    pub peso: Peso,
    /// O que este passo não mostra.
    pub nao_mostra: Fixo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Etapa {
    Feito,
    GravadoDeNovo,
    Assinado,
    Baixado,
    Guardado,
    /// Aberto, impresso e excluído vêm do que este computador guarda, a pedido do usuário.
    Aberto,
    Impresso,
    Excluido,
    /// Uma mensagem que chegou ao destinatário.
    Entregue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Peso {
    Fato,
    IndicioForte,
    IndicioFraco,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cobertura {
    pub analisador: Fixo,
    pub situacao: Situacao,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Situacao {
    Verificado,
    /// O formato não tem o que este analisador lê.
    NaoSeAplica,
    /// Não leu, ou só leu uma parte: ver as falhas.
    Falhou,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ausencia {
    pub o_que: Fixo,
    /// O motivo mais comum.
    pub explicacao: Fixo,
}

/// Dois ou mais dados que não combinam. É um indício a investigar, nunca uma conclusão.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contradicao {
    /// Identificador estável da regra.
    pub regra: Fixo,
    pub titulo: Fixo,
    /// Os dados que não combinam, cada um com a sua fonte.
    pub evidencias: Vec<Dado>,
    /// A explicação inocente mais comum.
    pub explicacao: Fixo,
    pub forca: Forca,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Forca {
    Fraca,
    Media,
    Forte,
}

/// Um campo do arquivo como o leitor o devolveu, sem tradução. É sempre indício.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampoBruto {
    /// Grupo dentro do arquivo, por exemplo `XMP-dc`.
    pub grupo: String,
    pub campo: String,
    pub valor: String,
}

/// Algo que merece a atenção de quem lê o laudo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alerta {
    pub titulo: Fixo,
    pub descricao: Fixo,
    /// O que do arquivo completa a descrição (nomes, por exemplo). Só no app.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detalhe: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Falha {
    pub analisador: Fixo,
    pub motivo: Fixo,
    /// Onde no arquivo, ou o que ele tinha. Só no app.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detalhe: Option<String>,
}

impl Alerta {
    pub fn novo(titulo: impl Into<Fixo>, descricao: impl Into<Fixo>) -> Self {
        Self { titulo: titulo.into(), descricao: descricao.into(), detalhe: None }
    }

    pub fn com_detalhe(self, detalhe: String) -> Self {
        Self { detalhe: Some(detalhe), ..self }
    }
}

impl Falha {
    pub fn nova(analisador: impl Into<Fixo>, motivo: impl Into<Fixo>) -> Self {
        Self { analisador: analisador.into(), motivo: motivo.into(), detalhe: None }
    }

    pub fn com_detalhe(self, detalhe: String) -> Self {
        Self { detalhe: Some(detalhe), ..self }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Secao {
    pub tipo: TipoSecao,
    /// Quem leu os metadados ("PDF", "Office"...). As outras seções não têm grupo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grupo: Option<String>,
    pub dados: Vec<Dado>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoSecao {
    Identificacao,
    Integridade,
    Sistema,
    /// De onde o arquivo veio.
    Origem,
    Metadados,
}

/// Um dado do laudo, sempre com a fonte e o grau de certeza.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dado {
    pub campo: Fixo,
    pub valor: Valor,
    /// De onde o valor saiu.
    pub fonte: Fixo,
    pub certeza: Certeza,
    /// Um valor de texto lido do arquivo só sai do app (MCP) se for liberado: texto do
    /// programa, ou um metadado declarado como título, autor ou programa.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub liberado: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Certeza {
    /// Medido no próprio arquivo; qualquer pessoa chega ao mesmo valor.
    Fato,
    /// Pode faltar, estar errado ou ter sido alterado.
    Indicio,
}

/// Teto do que um valor liberado leva para fora.
const MAX_PARA_FORA: usize = 300;
const OMITIDO: &str = "omitido: só no app";

impl Dado {
    pub(crate) fn fato(campo: impl Into<Fixo>, valor: impl IntoValor, fonte: impl Into<Fixo>) -> Self {
        let (valor, liberado) = valor.converter();
        Self { campo: campo.into(), valor, fonte: fonte.into(), certeza: Certeza::Fato, liberado }
    }

    pub(crate) fn indicio(campo: impl Into<Fixo>, valor: impl IntoValor, fonte: impl Into<Fixo>) -> Self {
        Self { certeza: Certeza::Indicio, ..Self::fato(campo, valor, fonte) }
    }

    /// Para o texto do arquivo que pode sair: metadado declarado ou formato conferido.
    pub(crate) fn liberar(self) -> Self {
        Self { liberado: true, ..self }
    }

    /// Deixa o dado como ele pode sair do app.
    fn preparar_para_fora(&mut self) {
        let Valor::Texto(texto) = &mut self.valor else { return };
        if !self.liberado || !pode_sair(&self.campo, texto) {
            *texto = OMITIDO.into();
        } else if let Some((fim, _)) = texto.char_indices().nth(MAX_PARA_FORA) {
            texto.truncate(fim);
            texto.push('…');
        }
    }
}

/// Vale mesmo para o que um leitor liberou. O título e o assunto costumam ser preenchidos
/// sozinhos com a primeira linha do documento, ou com o título do primeiro slide; um nome
/// de pessoa, de empresa ou de programa com cara de frase também é texto de fora do lugar.
fn pode_sair(campo: &str, texto: &str) -> bool {
    match campo {
        "Título" | "Título declarado" | "Assunto" => false,
        "Autor"
        | "Último editor"
        | "Empresa"
        | "Programa"
        | "Programa de origem"
        | "Produtor"
        | "Programa que gerou as credenciais"
        | "Fabricante da câmera"
        | "Câmera"
        | "Lente" => texto.chars().count() <= MAX_NOME && !texto.contains(['\n', '\r']),
        _ => true,
    }
}

/// Mais comprido que isto não é nome.
const MAX_NOME: usize = 80;

fn versao_sem_campo() -> u32 {
    1
}

impl Laudo {
    pub fn para_json(&self) -> Result<String, Erro> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// O laudo como pode sair do app: sem os campos brutos e os detalhes, e sem o texto
    /// do arquivo que não foi liberado. O nome e o caminho ficam.
    pub fn para_fora(&self) -> Self {
        let mut laudo = self.clone();
        laudo.campos_brutos.clear();
        crate::deste_computador::esquecer(&mut laudo);
        laudo.alertas.iter_mut().for_each(|a| a.detalhe = None);
        laudo.falhas.iter_mut().for_each(|f| f.detalhe = None);
        laudo.cadeia.iter_mut().for_each(|p| p.detalhe = None);
        let evidencias = laudo.contradicoes.iter_mut().flat_map(|c| &mut c.evidencias);
        let dados = laudo.secoes.iter_mut().flat_map(|s| &mut s.dados).chain(evidencias);
        dados.for_each(Dado::preparar_para_fora);
        for filho in &mut laudo.filhos {
            filho.nome = None;
            filho.dados.iter_mut().for_each(Dado::preparar_para_fora);
        }
        laudo
    }

    pub fn de_json(json: &str) -> Result<Self, Erro> {
        Ok(serde_json::from_str(json)?)
    }
}
