//! Um laudo só com tudo o que tem nome de campo parecido: nenhum achado de uma origem
//! pode passar por outra.

use nucleo::{Certeza, Consulta, Etapa, Laudo, Secao, TipoSecao};

use super::*;

fn dado(campo: &'static str, valor: &str, fonte: &'static str) -> Dado {
    Dado { campo: campo.into(), valor: Valor::Texto(valor.into()), fonte: fonte.into(), certeza: Certeza::Indicio, liberado: false }
}

fn misturado() -> Laudo {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("a.txt");
    std::fs::write(&arquivo, "x").unwrap();
    let mut laudo = nucleo::analisar(&arquivo).unwrap();
    let forte = "Mesmo caminho (correspondência forte)";
    let origem = vec![
        dado("Download 1: correspondência", forte, "Histórico do navegador"),
        dado("Download 1: baixado de", "https://exemplo.invalid/a.txt", "Histórico do navegador"),
        dado("Atalho 1: correspondência", forte, "Atalho deste computador"),
        dado("Excluído 1: correspondência", forte, "Lixeira deste computador"),
        dado("Impressão 1: correspondência", "Só o nome (correspondência fraca)", "Registro de impressão"),
    ];
    let assinaturas = vec![
        dado("Assinatura C2PA", "A assinatura NÃO confere", "C2PA"),
        dado("Assinatura 1: conferência", "Confere com o certificado que veio no arquivo", "Assinatura"),
        dado("Assinatura 1: bytes assinados", "ALTERADOS depois de assinados", "Assinatura"),
        dado("Assinatura 1: titular do certificado", "CN=Pessoa", "Assinatura"),
        dado("Carimbo do tempo 1: conferência", "NÃO confere", "Assinatura"),
        dado("Carimbo do tempo 1: titular do certificado", "CN=Autoridade", "Assinatura"),
    ];
    laudo.secoes.push(Secao { tipo: TipoSecao::Metadados, grupo: Some("PDF".into()), dados: assinaturas });
    laudo.secoes.push(Secao { tipo: TipoSecao::Origem, grupo: None, dados: origem });
    // Refaz os cruzamentos sobre tudo junto.
    Consulta { dados: Vec::new(), falhas: Vec::new() }.acrescentar_a(&mut laudo);
    laudo
}

#[test]
fn cada_origem_fica_com_o_que_e_dela() {
    let laudo = misturado();
    let passos = |etapa| laudo.cadeia.iter().filter(|p| p.etapa == etapa).collect::<Vec<_>>();
    assert_eq!(passos(Etapa::Baixado).len(), 1);
    assert!(passos(Etapa::Baixado)[0].detalhe.as_deref().unwrap_or_default().contains("exemplo.invalid"));
    assert_eq!(passos(Etapa::Assinado)[0].detalhe.as_deref(), Some("CN=Pessoa"));
    assert!(passos(Etapa::Excluido).len() <= 1);

    let achados = achados(&laudo, "A assinatura digital não confere", None);
    let texto = achados.join("\n");
    assert!(texto.contains("ALTERADOS") && texto.contains("Carimbo do tempo 1: conferência"), "{texto}");
    // O certificado confere, mas dizer isso junto do alerta pareceria desmenti-lo.
    assert!(!texto.contains("Confere com"), "{texto}");
    assert!(!texto.contains("C2PA") && !texto.contains("correspondência"), "{texto}");
    let pista = pista("A assinatura digital não confere").unwrap();
    assert!(!pista.leva_a("Assinatura C2PA") && !pista.leva_a("Assinatura do domínio (DKIM)"));
    assert!(pista.leva_a("Assinatura 1: conferência"));
}
