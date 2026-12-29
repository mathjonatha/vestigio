//! Documentos do Office atuais (DOCX, XLSX, PPTX): propriedades, macro e vínculos
//! externos. Nada é executado nem buscado.

use super::{Achados, Analisador, office_revisoes};
use crate::amostra::Amostra;
use crate::ole::{self, Ole};
use crate::pacote::{Pacote, fora_do_padrao, parece_zip, tipo_de_office};
use crate::{Alerta, CampoBruto, Dado, Erro, Fixo, TipoSecao, Valor, datas, xml};

pub(crate) struct Office;

const EXTENSOES: &[&str] = &["docx", "docm", "dotx", "dotm", "xlsx", "xlsm", "xltx", "xltm", "pptx", "pptm", "potx", "ppsx"];
const MAX_RELACOES: usize = 500;
const MAX_ESTRANHAS: usize = 20;
const PACOTE: &str = "Conteúdo do pacote do Office";

#[derive(Clone, Copy)]
pub(super) enum Tipo {
    Texto,
    Numero,
    Data,
}

/// Nome no XML, rótulo no laudo e como ler.
pub(super) type Campo = (&'static str, &'static str, Tipo);

pub(super) const PROPRIEDADES: &[(&str, &[Campo])] = &[
    (
        "docProps/core.xml",
        &[
            ("title", "Título", Tipo::Texto),
            ("subject", "Assunto", Tipo::Texto),
            ("creator", "Autor", Tipo::Texto),
            ("lastModifiedBy", "Último editor", Tipo::Texto),
            ("revision", "Número da revisão", Tipo::Numero),
            ("created", "Data de criação", Tipo::Data),
            ("modified", "Data de modificação", Tipo::Data),
            ("lastPrinted", "Última impressão", Tipo::Data),
            ("keywords", "Palavras-chave", Tipo::Texto),
            ("description", "Comentário", Tipo::Texto),
            ("category", "Categoria", Tipo::Texto),
            ("contentStatus", "Situação do conteúdo", Tipo::Texto),
        ],
    ),
    (
        "docProps/app.xml",
        &[
            ("Company", "Empresa", Tipo::Texto),
            ("Manager", "Gerente", Tipo::Texto),
            ("Application", "Programa", Tipo::Texto),
            ("AppVersion", "Versão do programa", Tipo::Texto),
            ("Template", "Modelo usado", Tipo::Texto),
            ("TotalTime", "Tempo de edição (minutos)", Tipo::Numero),
            ("Pages", "Páginas", Tipo::Numero),
            ("Words", "Palavras", Tipo::Numero),
            ("Slides", "Slides", Tipo::Numero),
        ],
    ),
];

impl Analisador for Office {
    fn nome(&self) -> &'static str {
        "Office"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("Office")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        let de_office = amostra.extensao().is_some_and(|e| EXTENSOES.contains(&e.as_str()));
        if de_office && ole::e_ole(&amostra.inicio) {
            let motivo = match ole::classificar(amostra) {
                Ole::Cifrado => "o documento tem senha: não foi aberto",
                Ole::Word | Ole::Excel | Ole::PowerPoint => {
                    "o conteúdo é do formato antigo do Office, apesar da extensão: não foi aberto como documento atual"
                }
                _ => "o contêiner não é um documento do Office atual: não foi aberto",
            };
            return Err(Erro::analise(motivo));
        }
        // DOC, XLS e PPT antigos: os metadados vêm de outro leitor, e o resto ninguém abre.
        // Sem dizer isso, a falta de alertas pareceria conteúdo conferido.
        if !de_office && ole::e_ole(&amostra.inicio) {
            let motivo = match ole::classificar(amostra) {
                Ole::Cifrado => "o documento tem senha: não foi aberto",
                Ole::Word | Ole::Excel | Ole::PowerPoint => {
                    "documento do Office no formato antigo: texto, revisões, macros e arquivos embutidos não foram examinados"
                }
                _ => return Ok(Achados::nao_se_aplica()),
            };
            return Err(Erro::analise(motivo));
        }
        if !parece_zip(&amostra.inicio) {
            return Ok(Achados::nao_se_aplica());
        }
        let mut pacote = match Pacote::abrir(amostra) {
            Ok(pacote) => pacote,
            // Sem saber o que há dentro, só a extensão diz que era um documento.
            Err(e) => return if de_office { Err(e) } else { Ok(Achados::nao_se_aplica()) },
        };
        let nomes: Vec<String> = pacote.nomes().map(|n| n.into_owned()).collect();
        let tipo = tipo_de_office(&nomes);
        let Some(tipo) = tipo else {
            return if de_office {
                Err(Erro::analise("o arquivo tem extensão do Office, mas não tem a estrutura de um documento"))
            } else {
                Ok(Achados::nao_se_aplica())
            };
        };

        let mut achados = Achados::default();
        achados.dados.push(Dado::fato("Tipo de documento", tipo, PACOTE));
        for &(entrada, campos) in PROPRIEDADES {
            if let Err(e) = propriedades(&mut pacote, entrada, campos, &mut achados) {
                achados.falhas.push(e);
            }
        }
        if let Err(e) = personalizadas(&mut pacote, &mut achados) {
            achados.falhas.push(e);
        }
        macros(&nomes, amostra.extensao().as_deref(), &mut achados);
        vinculos(&mut pacote, &nomes, &mut achados);
        // Os nomes das partes não diferenciam maiúsculas; daqui em diante, em minúsculas.
        let minusculos: Vec<String> = nomes.iter().map(|n| n.to_ascii_lowercase()).collect();
        office_revisoes::ler(&mut pacote, &minusculos, &mut achados);
        let estranhas = fora_do_padrao(&nomes);
        if !estranhas.is_empty() {
            // Lido, mas o que ele declara não é dado como metadado de um documento.
            achados.dados.iter_mut().filter(|d| d.campo != "Tipo de documento").for_each(|d| d.liberado = false);
            let numero = Valor::Numero { numero: estranhas.len() as i64 };
            achados.dados.push(Dado::fato("Entradas fora do padrão do Office", numero, PACOTE));
            for nome in estranhas.iter().take(MAX_ESTRANHAS) {
                achados.dados.push(Dado::fato("Entrada fora do padrão", (*nome).clone(), PACOTE));
            }
        }
        Ok(achados)
    }
}

fn elementos(pacote: &mut Pacote, entrada: &str) -> Result<Vec<xml::Elemento>, Erro> {
    match pacote.ler(entrada)? {
        Some(bytes) => xml::ler(&bytes).map_err(|e| e.em(entrada)),
        None => Ok(Vec::new()),
    }
}

fn propriedades(pacote: &mut Pacote, entrada: &'static str, campos: &[Campo], achados: &mut Achados) -> Result<(), Erro> {
    propriedades_de(elementos(pacote, entrada)?, entrada, campos, achados);
    Ok(())
}

/// As propriedades de uma das partes, também de um documento que está dentro de outro.
pub(super) fn propriedades_de(elementos: Vec<xml::Elemento>, entrada: &'static str, campos: &[Campo], achados: &mut Achados) {
    // As propriedades são os filhos diretos da raiz; o resto são listas internas.
    let filhos: Vec<_> = elementos.into_iter().filter(|e| e.caminho.len() == 2).collect();
    for &(nome, rotulo, tipo) in campos {
        for elemento in filhos.iter().filter(|e| e.caminho[1] == nome && !e.texto.is_empty()) {
            let texto = elemento.texto.as_str();
            let valor = match tipo {
                Tipo::Texto => texto.into(),
                Tipo::Numero => texto.parse().map_or_else(|_| texto.into(), |numero| Valor::Numero { numero }),
                Tipo::Data => datas::ou_texto(texto, datas::iso8601),
            };
            let dado = Dado::indicio(rotulo, valor, Fixo::compor(&[&"Office, ", &entrada]));
            let declarado = match rotulo {
                "Autor" | "Último editor" | "Empresa" | "Programa" => true,
                "Versão do programa" => texto.chars().all(|c| c.is_ascii_digit() || c == '.'),
                _ => false,
            };
            achados.dados.push(if declarado { dado.liberar() } else { dado });
        }
    }
    for elemento in filhos.iter().filter(|e| !e.texto.is_empty() && !campos.iter().any(|c| c.0 == e.caminho[1])) {
        let campo = elemento.caminho[1].clone();
        achados.brutos.push(CampoBruto { grupo: entrada.into(), campo, valor: elemento.texto.clone() });
    }
}

/// Propriedades criadas por quem editou ou por um sistema de documentos.
fn personalizadas(pacote: &mut Pacote, achados: &mut Achados) -> Result<(), Erro> {
    const ENTRADA: &str = "docProps/custom.xml";
    let mut nome = None;
    for elemento in elementos(pacote, ENTRADA)? {
        match elemento.caminho.len() {
            2 => nome = elemento.atributo("name").map(str::to_owned),
            // O valor é o filho tipado da propriedade (vt:lpwstr, vt:filetime...).
            3 => {
                if let Some(nome) = nome.take().filter(|_| !elemento.texto.is_empty()) {
                    let valor = datas::ou_texto(&elemento.texto, datas::iso8601);
                    // O nome da propriedade é escrito por quem fez o documento: vai no valor.
                    let valor = format!("{nome} = {valor}");
                    let fonte = Fixo::compor(&[&"Office, ", &ENTRADA]);
                    achados.dados.push(Dado::indicio("Propriedade personalizada", valor, fonte));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn macros(nomes: &[String], extensao: Option<&str>, achados: &mut Achados) {
    let tem = nomes.iter().any(|nome| {
        let nome = nome.to_ascii_lowercase();
        nome.ends_with("vbaproject.bin") || nome.starts_with("xl/macrosheets/")
    });
    achados.dados.push(Dado::fato("Macro", if tem { "Presente" } else { "Não encontrada" }, PACOTE));
    if tem {
        let descricao = "Há código que o Office pode executar. É um indício que merece atenção, não prova de má intenção. \
                        O app não executa nada.";
        achados.alertas.push(Alerta::novo("O documento contém macro", descricao));
    }
    // Só as extensões com "m" (e os formatos binários) avisam o usuário de que há macro.
    const SEM_MACRO: &[&str] = &["docx", "dotx", "xlsx", "xltx", "pptx", "potx", "ppsx"];
    let disfarce = extensao.filter(|_| tem).and_then(|e| SEM_MACRO.iter().find(|s| **s == e));
    if let Some(&extensao) = disfarce {
        let descricao = Fixo::compor(&[
            &"O nome termina em .",
            &extensao,
            &", que o Office reserva para documentos sem macro. Há indício de que o nome foi trocado para disfarçar o \
              conteúdo.",
        ]);
        achados.alertas.push(Alerta::novo("Há macro num arquivo cuja extensão não admite macro", descricao));
    }
}

/// Vínculos para fora do documento: modelo remoto, planilha de outro lugar, imagem na
/// internet. Os links comuns, de clicar, são contados à parte.
fn vinculos(pacote: &mut Pacote, nomes: &[String], achados: &mut Achados) {
    let relacoes: Vec<_> = nomes.iter().filter(|n| n.ends_with(".rels")).collect();
    if relacoes.len() > MAX_RELACOES {
        let motivo = Fixo::compor(&[&"só ", &MAX_RELACOES, &" das ", &relacoes.len(), &" listas de vínculos foram lidas"]);
        achados.falhas.push(Erro::analise(motivo));
    }
    let (mut externos, mut links) = (Vec::new(), 0);
    for entrada in relacoes.into_iter().take(MAX_RELACOES) {
        match elementos(pacote, entrada) {
            Ok(lista) => {
                for relacao in lista.iter().filter(|e| e.atributo("TargetMode") == Some("External")) {
                    if relacao.atributo("Type").is_some_and(|t| t.ends_with("/hyperlink")) {
                        links += 1;
                    } else {
                        externos.push(relacao.atributo("Target").unwrap_or_default().to_owned());
                    }
                }
            }
            Err(e) => achados.falhas.push(e),
        }
    }

    let numero = |n: usize| Valor::Numero { numero: n as i64 };
    let de_rede = externos.iter().filter(|d| para_a_rede(d)).count();
    achados.dados.push(Dado::fato("Links para a internet", numero(links), PACOTE));
    achados.dados.push(Dado::fato("Vínculos externos", numero(externos.len()), PACOTE));
    for destino in &externos {
        achados.dados.push(Dado::indicio("Destino do vínculo", destino.clone(), "Office, lista de vínculos"));
    }
    // Um caminho do próprio computador não avisa ninguém: fica nos dados.
    if de_rede > 0 {
        achados.dados.push(Dado::fato("Vínculos para endereço de rede", numero(de_rede), PACOTE));
        let descricao = Fixo::compor(&[
            &"Há ",
            &Fixo::contar(de_rede, "vínculo para um endereço de rede", "vínculos para endereços de rede"),
            &" (modelo, imagem ou dados de fora) que o Office pode buscar ao abrir o arquivo, o que pode revelar quem o \
              abriu. O app não busca nenhum.",
        ]);
        achados.alertas.push(Alerta::novo("O documento tem vínculos externos", descricao));
    }
}

/// O destino está noutro computador: endereço da internet ou compartilhamento de rede. Um
/// caminho com letra de unidade, ou relativo, é do computador de quem montou o documento.
fn para_a_rede(destino: &str) -> bool {
    let destino = destino.trim().replace('\\', "/").to_ascii_lowercase();
    if ["http://", "https://", "ftp://", "smb:"].iter().any(|p| destino.starts_with(p)) {
        return true;
    }
    let com_unidade = |c: &str| c.as_bytes().get(1).is_some_and(|&b| b == b':' || b == b'|');
    if let Some(resto) = destino.strip_prefix("file:") {
        let caminho = resto.trim_start_matches('/');
        // `file:///` é o próprio computador; com duas barras, ou mais de três, há servidor.
        let barras = resto.len() - caminho.len();
        return !com_unidade(caminho) && !caminho.starts_with("localhost/") && barras >= 2 && barras != 3;
    }
    destino.starts_with("//") && !destino.starts_with("//?/")
}

#[cfg(test)]
mod testes {
    use super::para_a_rede;

    #[test]
    fn so_o_que_esta_noutro_computador_e_de_rede() {
        for rede in [
            "https://exemplo.invalid/m.dotx",
            r"\\servidor\pasta\dados.xlsx",
            "file://servidor/pasta/a.dotx",
            r"file:///\\servidor\a.dotx",
            "file:////servidor/a.dotx",
            "//servidor/a",
        ] {
            assert!(para_a_rede(rede), "{rede}");
        }
        for local in [
            "file:///C:\\Users\\a\\Desktop\\lista.docx",
            "file:///C:/modelos/prova.dotm",
            "file://C:/x",
            "C:\\x\\y",
            "../dados/lista.xlsx",
            "lista.xlsx",
            "file:///home/a/x",
            "mailto:a@exemplo.invalid",
        ] {
            assert!(!para_a_rede(local), "{local}");
        }
    }
}
