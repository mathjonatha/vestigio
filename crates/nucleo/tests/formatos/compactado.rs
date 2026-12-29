use crate::comum::{alertas, falhas, laudo_de, metadados, valores};
use crate::office::zip;

#[test]
fn lista_entradas_com_data_sem_fuso() {
    let laudo = laudo_de("material.zip", &zip(&[("leia.txt", b"abc"), ("pasta/ação.txt", b"abcdef")]));
    assert!(falhas(&laudo, "ZIP").is_empty() && laudo.alertas.is_empty(), "{:?} {:?}", laudo.falhas, laudo.alertas);
    assert_eq!(valores(&laudo, "ZIP", "Entradas"), ["2"]);
    assert_eq!(valores(&laudo, "ZIP", "Tamanho declarado sem compactação"), ["9 bytes"]);
    assert_eq!(valores(&laudo, "ZIP", "Entrada 1"), ["leia.txt · 3 bytes (5 compactado) · 05/03/2024 14:07:08 (fuso não informado)"]);
    assert!(valores(&laudo, "ZIP", "Entrada 2")[0].starts_with("pasta/ação.txt · 6 bytes"));
}

#[test]
fn acusa_nomes_suspeitos_e_bomba_sem_extrair() {
    let zeros = vec![0; 4 * 1024 * 1024];
    let arquivo = zip(&[("../fora.txt", b"x"), ("zeros.bin", &zeros)]);
    let laudo = laudo_de("suspeito.zip", &arquivo);
    assert_eq!(alertas(&laudo), ["O ZIP tem nomes suspeitos", "Compactação anormal"]);
    assert_eq!(laudo.alertas[0].descricao, "1 entrada(s) com nome que engana ou que sairia da pasta ao extrair.");
    assert_eq!(laudo.alertas[0].detalhe.as_deref(), Some("../fora.txt (sai da pasta de destino)"));
    assert!(laudo.alertas[1].descricao.starts_with("Uma entrada declara 4194304 bytes"), "{}", laudo.alertas[1].descricao);
    assert_eq!(laudo.alertas[1].detalhe.as_deref(), Some("zeros.bin"));
}

#[test]
fn lista_longa_e_cortada_com_aviso() {
    let nomes: Vec<String> = (0..250).map(|i| format!("{i}.txt")).collect();
    let entradas: Vec<(&str, &[u8])> = nomes.iter().map(|n| (n.as_str(), &b"a"[..])).collect();
    let laudo = laudo_de("muitos.zip", &zip(&entradas));
    assert_eq!(valores(&laudo, "ZIP", "Entradas"), ["250"]);
    assert_eq!(metadados(&laudo, "ZIP").iter().filter(|d| d.campo.starts_with("Entrada ")).count(), 200);
    assert_eq!(alertas(&laudo), ["A lista de entradas do ZIP foi cortada"]);
}

#[test]
fn zip_corrompido_gera_falha() {
    let laudo = laudo_de("quebrado.zip", b"PK\x03\x04 isto nao e um zip");
    assert_eq!(falhas(&laudo, "ZIP"), ["o ZIP não pôde ser aberto: o arquivo está corrompido ou incompleto"]);
    assert!(metadados(&laudo, "ZIP").is_empty() && laudo.secoes.len() >= 3);
}

#[test]
fn content_types_avulso_nao_esconde_a_lista() {
    let entradas: [(&str, &[u8]); 3] = [("[Content_Types].xml", b"<Types/>"), ("word/document.xml", b"<d/>"), ("segredo.exe", b"MZ")];
    for quantas in [2, 3] {
        let laudo = laudo_de("disfarce.zip", &zip(&entradas[..quantas]));
        // Com tudo no lugar é um documento; com algo fora, é um ZIP e a lista aparece.
        assert_eq!(valores(&laudo, "ZIP", "Entradas").len(), usize::from(quantas == 3), "{quantas}");
    }
    let laudo = laudo_de("disfarce.zip", &zip(&[("[Content_Types].xml", b"<Types/>"), ("segredo.exe", b"MZ")]));
    assert_eq!(valores(&laudo, "ZIP", "Entradas"), ["2"]);
}

#[test]
fn acusa_nomes_repetidos() {
    // O gravador recusa repetir um nome: os dois são trocados depois, com o mesmo tamanho.
    let mut arquivo = zip(&[("a.txt", b"primeiro"), ("b.txt", b"segundo")]);
    for i in 0..arquivo.len() - 4 {
        if &arquivo[i..i + 5] == b"b.txt" {
            arquivo[i] = b'a';
        }
    }
    let laudo = laudo_de("repetido.zip", &arquivo);
    assert_eq!(alertas(&laudo), ["O ZIP tem entradas com o mesmo nome"]);
}

#[test]
fn zip_comum_nao_passa_pelo_exiftool() {
    let laudo = laudo_de("material.zip", &zip(&[("leia.txt", b"abc")]));
    assert!(metadados(&laudo, "ExifTool").is_empty() && falhas(&laudo, "ExifTool").is_empty());
    assert!(!laudo.campos_brutos.iter().any(|c| c.grupo == "ZIP" || c.grupo == "ExifTool"), "{:?}", laudo.campos_brutos);
}
