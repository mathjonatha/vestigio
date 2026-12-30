//! Os nomes das âncoras do laudo, e a que dado cada alerta leva.

use nucleo::{Dado, Laudo};
use relatorio::leitura;

pub fn secao(prefixo: &str, secao: usize) -> String {
    format!("{prefixo}#s{secao}")
}

/// O começo do nome das linhas de uma seção; a tabela acrescenta `-<linha>`.
pub fn linha(prefixo: &str, secao: usize) -> String {
    format!("{prefixo}#d{secao}")
}

pub fn resumo(prefixo: &str) -> String {
    format!("{prefixo}#resumo")
}

pub fn miniatura(prefixo: &str) -> String {
    format!("{prefixo}#miniatura")
}

pub fn camera(prefixo: &str) -> String {
    format!("{prefixo}#camera")
}

pub fn cadeia(prefixo: &str) -> String {
    format!("{prefixo}#cadeia")
}

pub fn datas(prefixo: &str) -> String {
    format!("{prefixo}#datas")
}

pub fn filhos(prefixo: &str) -> String {
    format!("{prefixo}#filhos")
}

pub fn contradicoes(prefixo: &str) -> String {
    format!("{prefixo}#contradicoes")
}

pub fn cobertura(prefixo: &str) -> String {
    format!("{prefixo}#cobertura")
}

/// A âncora do dado que sustenta o alerta: o campo e, se ele não estiver lá, a seção do
/// analisador. `None` quando não há para onde levar.
pub fn do_alerta(laudo: &Laudo, prefixo: &str, titulo: &str) -> Option<String> {
    let pista = leitura::pista(titulo)?;
    achar(laudo, prefixo, |d| pista.leva_a(&d.campo)).or_else(|| do_analisador(laudo, prefixo, pista.analisador))
}

/// A seção de um analisador, ou a cobertura se ele não deixou dado nenhum.
pub fn do_analisador(laudo: &Laudo, prefixo: &str, nome: &str) -> Option<String> {
    laudo.secoes.iter().position(|s| s.grupo.as_deref() == Some(nome)).map(|i| secao(prefixo, i))
}

/// A âncora de um dado de um arquivo de dentro, como a tabela dele a nomeia.
pub fn do_filho(prefixo: &str, filho: usize, linha: usize) -> String {
    format!("{prefixo}#f{filho}-{linha}")
}

/// A âncora do primeiro dado que atende.
pub fn achar(laudo: &Laudo, prefixo: &str, atende: impl Fn(&Dado) -> bool) -> Option<String> {
    laudo.secoes.iter().enumerate().find_map(|(s, secao)| {
        let d = leitura::juntar(&secao.dados).iter().position(&atende)?;
        Some(format!("{}-{d}", linha(prefixo, s)))
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn leva_o_alerta_ao_dado() {
        let pasta = std::env::temp_dir().join(format!("analisador-alvo-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("foto.jpg");
        std::fs::write(&arquivo, b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n%%EOF\n%%EOF\n").unwrap();
        let laudo = nucleo::analisar(&arquivo).unwrap();
        for alerta in &laudo.alertas {
            let alvo = do_alerta(&laudo, "p", &alerta.titulo);
            assert!(alvo.is_some(), "o alerta \"{}\" não leva a lugar nenhum", &*alerta.titulo);
        }
        assert!(laudo.alertas.len() >= 2, "o exemplo devia ter extensão trocada e regravação");
        std::fs::remove_dir_all(&pasta).unwrap();
    }

    /// O texto achado num anexo aparece junto do alerta e leva até ele.
    #[test]
    fn o_achado_de_um_arquivo_de_dentro_vem_com_o_alerta() {
        let pasta = std::env::temp_dir().join(format!("analisador-anexo-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("a.txt");
        std::fs::write(&arquivo, b"x").unwrap();
        let mut laudo = nucleo::analisar(&arquivo).unwrap();
        let dado = |campo: &'static str, valor: &str| nucleo::Dado {
            campo: campo.into(),
            valor: nucleo::Valor::Texto(valor.into()),
            fonte: "Office, conteúdo do documento".into(),
            certeza: nucleo::Certeza::Indicio,
            liberado: false,
        };
        laudo.filhos = vec![nucleo::Filho {
            dentro_de: None,
            papel: "Anexo do e-mail".into(),
            nome: Some("anexo.docx".into()),
            tipo: "Word".into(),
            tamanho: 1,
            sha256: "0".into(),
            dados: vec![dado("Trechos de texto oculto", "1"), dado("Texto oculto", "Valor: 42 mil")],
            incompleto: Vec::new(),
        }];
        let titulo = "Anexo do e-mail: Há conteúdo guardado que não aparece na leitura normal";
        let linhas = leitura::achados(&laudo, titulo, Some("anexo.docx"));
        assert_eq!(linhas, ["anexo.docx › Texto oculto: Valor: 42 mil"]);
        assert_eq!(leitura::filho_do_alerta(&laudo, titulo, Some("anexo.docx")), Some((0, 1)));
        assert!(leitura::achados(&laudo, titulo, Some("outro.docx")).is_empty());
        std::fs::remove_dir_all(&pasta).unwrap();
    }
}
