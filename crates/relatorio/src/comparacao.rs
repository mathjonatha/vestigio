//! O PDF da comparação de dois arquivos. As frases chegam prontas de quem comparou; aqui
//! só se prepara o texto para o papel.

use comparacao::{Camada, Relacao};
use serde::Serialize;

use crate::{Erro, paleta, pdf, texto};

// Os nomes que o motor dá às duas versões: se mudarem, é só aqui.
const A_ANTERIOR: Relacao = Relacao::AVersaoAnteriorDeB;
const B_ANTERIOR: Relacao = Relacao::BVersaoAnteriorDeA;

/// A frase que responde, entendida sozinha: primeiro o que se sabe da relação, e só sem
/// ela a camada. A tela, o PDF e o MCP usam a mesma.
pub fn frase(camada: Camada, relacao: Relacao, incompleto: bool) -> &'static str {
    match (relacao, camada) {
        (A_ANTERIOR, _) => "A é uma versão anterior de B",
        (B_ANTERIOR, _) => "B é uma versão anterior de A",
        (_, Camada::Identicos) => "Os dois arquivos são iguais, byte a byte",
        (_, Camada::MesmoConteudo) => "O conteúdo é o mesmo; mudam os metadados",
        (Relacao::MesmaOrigem, _) => "Há forte indício de origem comum: um vem do outro, ou os dois de um terceiro",
        (_, Camada::PartesIguais) => "Há partes iguais nos dois arquivos",
        (_, Camada::Parecidos) => "Os dois arquivos são parecidos, sem parte idêntica",
        (_, Camada::Nenhuma) if incompleto => "Não foi encontrada relação no que foi lido",
        (_, Camada::Nenhuma) => "Não foi encontrada relação entre os dois",
    }
}

/// A explicação inocente mais comum. Só quando não se sabe de relação nenhuma: com ela,
/// a ressalva contradiria a frase.
pub fn ressalva(camada: Camada, relacao: Relacao) -> Option<&'static str> {
    if relacao != Relacao::SemRelacao {
        return None;
    }
    match camada {
        Camada::PartesIguais | Camada::Parecidos => {
            Some("Semelhança não prova que um veio do outro: um mesmo modelo, com cabeçalho, instruções ou figura em comum, explica isso.")
        }
        Camada::Nenhuma => Some("Não achar relação não prova que não haja: um texto reescrito ou uma foto de tela podem escapar."),
        Camada::Identicos | Camada::MesmoConteudo => None,
    }
}

/// As frases que se leem sem conhecer o formato (páginas, imagem, campos como o autor) e as
/// sobre partes internas, que começam pelo nome da parte (`word/document.xml`).
pub fn separar_partes(itens: &[String]) -> (Vec<String>, Vec<String>) {
    itens.iter().cloned().partition(|i| {
        let assunto = i.split(": ").next().unwrap_or(i);
        !(assunto.contains(['/', '[']) || assunto.ends_with(".xml") || assunto.starts_with("objeto ") || assunto == "partes do formato")
    })
}

/// Todas as camadas e relações do motor, para os testes passarem por cada par.
#[doc(hidden)]
pub const CAMADAS: [Camada; 5] = [Camada::Identicos, Camada::MesmoConteudo, Camada::PartesIguais, Camada::Parecidos, Camada::Nenhuma];
#[doc(hidden)]
pub const RELACOES: [Relacao; 4] = [A_ANTERIOR, B_ANTERIOR, Relacao::MesmaOrigem, Relacao::SemRelacao];

/// Um dos dois arquivos.
#[derive(Clone, Default)]
pub struct Lado {
    pub nome: String,
    pub caminho: String,
    pub sha256: String,
    pub tamanho: u64,
}

#[derive(Clone, Default)]
pub struct DocumentoDeComparacao {
    pub a: Lado,
    pub b: Lado,
    pub frase: String,
    pub ressalva: Option<String>,
    pub motivos: Vec<String>,
    pub diferencas: Vec<String>,
    pub iguais: Vec<String>,
    pub incompleto: Vec<String>,
    /// O que é igual ou difere em partes internas do arquivo; vai no fim.
    pub partes: Vec<String>,
    /// Campo, valor em A e valor em B, só do que difere.
    pub metadados: Vec<[String; 3]>,
}

#[derive(Serialize)]
struct Bloco {
    titulo: &'static str,
    linhas: Vec<String>,
    vazio: &'static str,
}

#[derive(Serialize)]
struct Dados {
    cores: std::collections::BTreeMap<&'static str, String>,
    app: &'static str,
    rodape: String,
    frase: String,
    ressalva: String,
    arquivos: Vec<[String; 2]>,
    blocos: Vec<Bloco>,
    metadados: Vec<[String; 3]>,
    partes: Vec<String>,
}

/// Valores maiores que isto são cortados, com o aviso: a tabela é para comparar.
const LETRAS_POR_VALOR: usize = 2000;

fn preparado(valor: &str) -> String {
    let (mut valor, _) = texto::visivel(valor, pdf::existe);
    if let Some((fim, _)) = valor.char_indices().nth(LETRAS_POR_VALOR) {
        valor.truncate(fim);
        valor.push_str("… [cortado]");
    }
    texto::com_quebras(&valor, 40)
}

/// O PDF da comparação. `quando` é o momento da geração.
pub fn comparacao_pdf(documento: &DocumentoDeComparacao, quando: &jiff::Zoned) -> Result<Vec<u8>, Erro> {
    pdf::gerar(include_str!("comparacao.typ"), dados_de(documento, quando), quando)
}

fn dados_de(documento: &DocumentoDeComparacao, quando: &jiff::Zoned) -> Vec<u8> {
    let lista = |itens: &[String]| itens.iter().map(|i| preparado(i)).collect();
    let arquivo = |letra: &str, l: &Lado| {
        let sobre = format!("{}\n{}\n{} bytes\nSHA-256 {}", l.nome, l.caminho, l.tamanho, l.sha256);
        [letra.to_owned(), preparado(&sobre)]
    };
    let dados = Dados {
        cores: paleta::TODAS.iter().map(|(nome, cor)| (*nome, format!("#{cor:06x}"))).collect(),
        app: crate::APP,
        rodape: format!("Comparação gerada em {}", quando.strftime("%d/%m/%Y %H:%M:%S (UTC%:z)")),
        frase: preparado(&documento.frase),
        ressalva: documento.ressalva.as_deref().map(preparado).unwrap_or_default(),
        arquivos: vec![arquivo("A", &documento.a), arquivo("B", &documento.b)],
        blocos: vec![
            Bloco { titulo: "Por que", linhas: lista(&documento.motivos), vazio: "Nenhum motivo registrado." },
            Bloco { titulo: "O que difere", linhas: lista(&documento.diferencas), vazio: "Nada a listar." },
            Bloco { titulo: "O que é igual", linhas: lista(&documento.iguais), vazio: "Nada a listar." },
            Bloco { titulo: "O que não foi lido", linhas: lista(&documento.incompleto), vazio: "Tudo o que se compara foi lido." },
        ],
        metadados: documento.metadados.iter().map(|l| l.each_ref().map(|v| preparado(v))).collect(),
        partes: lista(&documento.partes),
    };
    // Só textos e listas de textos: não há como falhar.
    serde_json::to_vec(&dados).unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Texto de arquivo entra como texto: nada dele é lido como código do typst.
    #[test]
    fn gera_o_pdf_com_texto_hostil() {
        let lado = |nome: &str| Lado { nome: nome.into(), caminho: "C:\\#panic()".into(), sha256: "a".repeat(64), tamanho: 1 };
        let documento = DocumentoDeComparacao {
            a: lado("#eval(\"1\")\u{202e}.pdf"),
            b: lado("b.pdf"),
            frase: "O conteúdo é o mesmo.".into(),
            diferencas: vec!["x".repeat(9000)],
            metadados: vec![["Autor".into(), "Ana".into(), String::new()]],
            ..Default::default()
        };
        let bytes = comparacao_pdf(&documento, &jiff::Zoned::now()).unwrap();
        assert!(bytes.starts_with(b"%PDF") && bytes.len() > 2_000);
    }

    /// Cada camada com cada relação: a frase, a ressalva e o PDF não se contradizem.
    #[test]
    fn nenhuma_combinacao_se_contradiz() {
        for camada in CAMADAS {
            for relacao in RELACOES {
                for incompleto in [false, true] {
                    let (dita, ressalva) = (frase(camada, relacao, incompleto), ressalva(camada, relacao));
                    let caso = format!("{camada:?} {relacao:?}: {dita} / {ressalva:?}");
                    if relacao != Relacao::SemRelacao {
                        assert!(!dita.contains("Não foi encontrada") && ressalva.is_none(), "{caso}");
                    } else {
                        assert!(!dita.contains("versão anterior") && !dita.contains("origem comum"), "{caso}");
                    }
                    if [A_ANTERIOR, B_ANTERIOR].contains(&relacao) {
                        assert!(dita.ends_with(if relacao == A_ANTERIOR { "de B" } else { "de A" }), "{caso}");
                    }
                }
                let documento = DocumentoDeComparacao {
                    frase: frase(camada, relacao, false).into(),
                    ressalva: ressalva(camada, relacao).map(str::to_owned),
                    partes: vec!["word/document.xml".into()],
                    ..Default::default()
                };
                let texto = crate::pdf::texto_de_modelo(include_str!("comparacao.typ"), dados_de(&documento, &jiff::Zoned::now()));
                // O PDF quebra as linhas: compara sem os espaços.
                let junto = |t: &str| t.chars().filter(|c| !c.is_whitespace() && *c != '\u{200b}').collect::<String>();
                let texto = junto(&texto);
                assert!(texto.contains(&junto(&documento.frase)) && texto.contains("Partesdoarquivo"), "{texto}");
                assert_eq!(texto.contains("Nãoacharrelação"), documento.ressalva.as_deref().is_some_and(|r| r.starts_with("Não achar")));
            }
        }
    }

    #[test]
    fn separa_paginas_de_partes_internas() {
        let itens = [
            "página 1",
            "word/document.xml",
            "páginas: 1 em A, 2 em B",
            "autor: Ana em A, C:/Bruno em B",
            "a imagem difere: nos pontos",
            "objeto 3: só em A",
        ]
        .map(String::from);
        let (legiveis, partes) = separar_partes(&itens);
        assert_eq!((legiveis.len(), partes), (4, vec!["word/document.xml".to_owned(), "objeto 3: só em A".to_owned()]));
    }
}
