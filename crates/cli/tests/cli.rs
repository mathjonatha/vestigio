//! O comando de verdade: o uso atual, a exportação e a conferência.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn analisar(pasta: &Path, argumentos: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vestigio-cli")).current_dir(pasta).args(argumentos).output().unwrap()
}

fn texto(saida: &Output) -> String {
    String::from_utf8_lossy(&saida.stdout).into_owned()
}

#[test]
fn json_como_antes_e_exportacao_que_se_confere() {
    let temporaria = tempfile::tempdir().unwrap();
    let pasta = temporaria.path();
    fs::write(pasta.join("a.pdf"), b"%PDF-1.7\n").unwrap();
    fs::write(pasta.join("b.txt"), b"ola").unwrap();
    let aqui = |nome: &str| pasta.join(nome).to_string_lossy().into_owned();

    let json = analisar(pasta, &["a.pdf"]);
    assert!(json.status.success() && texto(&json).contains("\"versao_formato\""));
    assert_eq!(analisar(pasta, &["a.pdf", "b.txt"]).status.code(), Some(2));
    assert_eq!(analisar(pasta, &["a.pdf", "--pdf"]).status.code(), Some(2));

    let (a, b) = (aqui("a.pdf"), aqui("b.txt"));
    let pedido = [a.as_str(), b.as_str(), "--pdf", &aqui("l.pdf"), "--xlsx", &aqui("l.xlsx"), "--manifesto", &aqui("m.json")];
    let feito = analisar(pasta, &pedido);
    assert!(feito.status.success(), "{}", String::from_utf8_lossy(&feito.stderr));
    assert_eq!(texto(&feito).lines().count(), 3);
    assert!(fs::read(pasta.join("l.pdf")).unwrap().starts_with(b"%PDF-"));
    assert_eq!(fs::read(pasta.join("a.pdf")).unwrap(), b"%PDF-1.7\n");
    // Não sobrescreve, nem o laudo nem o arquivo analisado.
    assert!(!analisar(pasta, &pedido).status.success());
    assert!(!analisar(pasta, &[&a, "--pdf", &a]).status.success());

    let conferido = analisar(pasta, &["--conferir", &aqui("m.json")]);
    assert!(conferido.status.success(), "{}", texto(&conferido));
    assert_eq!(texto(&conferido).matches("igual").count(), 4);

    let mut bytes = fs::read(pasta.join("l.xlsx")).unwrap();
    bytes[20] ^= 1;
    fs::write(pasta.join("l.xlsx"), bytes).unwrap();
    fs::remove_file(pasta.join("b.txt")).unwrap();
    let conferido = analisar(pasta, &["--conferir", &aqui("m.json")]);
    assert!(!conferido.status.success());
    assert!(texto(&conferido).contains("MUDOU") && texto(&conferido).contains("AUSENTE"), "{}", texto(&conferido));
}
