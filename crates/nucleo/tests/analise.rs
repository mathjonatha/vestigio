//! Análise completa sobre arquivos criados aqui. Nunca use provas de clientes nos testes.

use std::path::PathBuf;

use nucleo::{Certeza, Erro, Laudo, VERSAO_FORMATO, Valor, analisar};
use tempfile::TempDir;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

fn criar(nome: &str, conteudo: &[u8]) -> (TempDir, PathBuf) {
    let pasta = tempfile::tempdir().unwrap();
    let caminho = pasta.path().join(nome);
    std::fs::write(&caminho, conteudo).unwrap();
    (pasta, caminho)
}

fn valor(laudo: &Laudo, campo: &str) -> String {
    laudo.secoes.iter().flat_map(|s| &s.dados).find(|d| d.campo == campo).unwrap().valor.to_string()
}

#[test]
fn laudo_de_um_arquivo_comum() {
    let (_pasta, caminho) = criar("ação.txt", b"abc");
    let laudo = analisar(&caminho).unwrap();
    assert_eq!(laudo.nome, "ação.txt");
    assert!(laudo.inalterado && laudo.alertas.is_empty());
    // Sem o ExifTool instalado, a única falha permitida é a falta dele.
    let instalado = std::env::var_os("LOCALAPPDATA").is_some_and(|l| PathBuf::from(l).join(r"Programs\ExifTool\ExifTool.exe").is_file());
    let falhas: Vec<_> = laudo.falhas.iter().map(|f| &*f.analisador).collect();
    assert_eq!(falhas, if instalado { vec![] } else { vec!["ExifTool"] });
    assert_eq!(valor(&laudo, "Tamanho"), "3 bytes");
    // Valor publicado do SHA-256 de "abc" (FIPS 180-2).
    assert_eq!(valor(&laudo, "SHA-256"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(std::fs::read(&caminho).unwrap(), b"abc");
}

#[test]
fn acusa_extensao_falsa() {
    let (_pasta, caminho) = criar("foto.jpg", PNG);
    let laudo = analisar(&caminho).unwrap();
    assert_eq!(valor(&laudo, "Tipo real"), "PNG (image/png)");
    assert_eq!(laudo.alertas.len(), 1);
}

#[test]
fn arquivo_vazio_gera_laudo() {
    let (_pasta, caminho) = criar("vazio", b"");
    let laudo = analisar(&caminho).unwrap();
    assert_eq!(valor(&laudo, "Extensão"), "Sem extensão");
    assert!(laudo.alertas.is_empty());
}

#[test]
fn datas_sao_indicio_e_hash_e_fato() {
    let (_pasta, caminho) = criar("a.png", PNG);
    let laudo = analisar(&caminho).unwrap();
    let certeza = |campo: &str| laudo.secoes.iter().flat_map(|s| &s.dados).find(|d| d.campo == campo).unwrap().certeza;
    assert_eq!(certeza("Modificado em"), Certeza::Indicio);
    assert_eq!(certeza("SHA-256"), Certeza::Fato);
}

#[test]
fn json_vai_e_volta() {
    let (_pasta, caminho) = criar("a.png", PNG);
    let laudo = analisar(&caminho).unwrap();
    assert_eq!(Laudo::de_json(&laudo.para_json().unwrap()).unwrap(), laudo);
}

#[test]
fn pasta_e_caminho_inexistente_sao_erros() {
    let pasta = tempfile::tempdir().unwrap();
    assert!(matches!(analisar(pasta.path()), Err(Erro::NaoEArquivo(_))));
    assert!(matches!(analisar(&pasta.path().join("nada")), Err(Erro::Leitura { .. })));
}

#[test]
fn abre_laudo_da_versao_anterior() {
    let laudo = Laudo::de_json(include_str!("fixtures/laudo-v1.json")).unwrap();
    assert_eq!(laudo.versao_formato, 1);
    assert_eq!(valor(&laudo, "Tamanho"), "16 bytes");
    assert_eq!(valor(&laudo, "Criado em"), "28/12/2026 22:57:14 (UTC-03:00)");
    // Salvo de novo, continua legível.
    assert_eq!(Laudo::de_json(&laudo.para_json().unwrap()).unwrap(), laudo);
}

#[test]
fn laudo_novo_guarda_tipos_e_versao() {
    let (_pasta, caminho) = criar("a.png", PNG);
    let laudo = analisar(&caminho).unwrap();
    let dado = |campo: &str| laudo.secoes.iter().flat_map(|s| &s.dados).find(|d| d.campo == campo).unwrap().valor.clone();
    assert_eq!(laudo.versao_formato, VERSAO_FORMATO);
    assert_eq!(dado("Tamanho"), Valor::Bytes { bytes: PNG.len() as u64 });
    assert!(matches!(dado("Modificado em"), Valor::Data { data } if data.fuso.is_some()));
}

#[test]
fn so_o_que_foi_liberado_sai_do_app() {
    let (_pasta, caminho) = criar("a.png", PNG);
    let mut laudo = analisar(&caminho).unwrap();
    let tipo = &mut laudo.secoes[0].dados[0];
    assert!(tipo.liberado);
    tipo.liberado = false;
    assert_eq!(Laudo::de_json(&laudo.para_json().unwrap()).unwrap(), laudo);
    let fora = laudo.para_fora();
    assert_eq!(fora.secoes[0].dados[0].valor.to_string(), "omitido: só no app");
    assert_eq!(valor(&fora, "SHA-256"), valor(&laudo, "SHA-256"));
    // Datas e números saem sem precisar de marca.
    assert_eq!(valor(&fora, "Tamanho"), valor(&laudo, "Tamanho"));
}

#[test]
fn abre_laudo_com_a_marca_antiga() {
    let json = r#"{"nome":"a","caminho":"a","inalterado":true,"falhas":[],"alertas":[{"titulo":"t","descricao":"d"}],
        "secoes":[{"tipo":"sistema","dados":[{"campo":"c","valor":"v","fonte":"f","certeza":"fato","sensivel":true}]}]}"#;
    let laudo = Laudo::de_json(json).unwrap();
    // Sem a marca nova, um texto antigo não sai.
    assert!(!laudo.secoes[0].dados[0].liberado);
    assert_eq!(laudo.alertas[0].detalhe, None);
}

#[test]
fn abre_laudo_da_versao_2() {
    let laudo = Laudo::de_json(include_str!("fixtures/laudo-v2.json")).unwrap();
    assert_eq!(laudo.versao_formato, 2);
    assert_eq!(valor(&laudo, "Tamanho"), "16 bytes");
    assert!(laudo.contradicoes.is_empty());
    assert_eq!(Laudo::de_json(&laudo.para_json().unwrap()).unwrap(), laudo);
}

/// Bloqueado por outro programa, a frase diz o que fazer.
#[test]
fn arquivo_bloqueado_por_outro_programa() {
    use std::os::windows::fs::OpenOptionsExt;
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("preso.txt");
    std::fs::write(&arquivo, "x").unwrap();
    let _preso = std::fs::OpenOptions::new().read(true).share_mode(0).open(&arquivo).unwrap();
    let erro = analisar(&arquivo).unwrap_err().to_string();
    assert!(erro.contains("Outro programa está usando"), "{erro}");
}
