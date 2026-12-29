//! O laudo diz o que foi verificado, o que não se aplica, o que falhou e o que falta.

use nucleo::{Laudo, Situacao};

use crate::comum::{exiftool, laudo_de};
use crate::imagens::jpeg;
use crate::office::zip;

fn situacao(laudo: &Laudo, analisador: &str) -> Situacao {
    laudo.cobertura.iter().find(|c| c.analisador == analisador).unwrap().situacao
}

fn faltas(laudo: &Laudo) -> Vec<&str> {
    laudo.ausencias.iter().map(|a| &*a.o_que).collect()
}

#[test]
fn cada_analisador_diz_o_que_fez() {
    let laudo = laudo_de("nota.txt", b"texto qualquer");
    for analisador in ["PDF", "Office", "ZIP", "C2PA"] {
        assert_eq!(situacao(&laudo, analisador), Situacao::NaoSeAplica, "{analisador}");
    }
    for analisador in ["tipo do arquivo", "integridade", "sistema de arquivos", "origem"] {
        assert_eq!(situacao(&laudo, analisador), Situacao::Verificado, "{analisador}");
    }
    assert!(faltas(&laudo).is_empty());

    let laudo = laudo_de("quebrado.pdf", b"%PDF-1.6\nisto nao e um documento");
    assert_eq!(situacao(&laudo, "PDF"), Situacao::Falhou);
    // Sem conseguir ler, não se afirma que falta alguma coisa.
    assert!(faltas(&laudo).is_empty(), "{:?}", faltas(&laudo));
}

#[test]
fn foto_sem_dados_de_camera_e_documento_sem_autor() {
    if exiftool().is_some() {
        let laudo = laudo_de("foto.jpg", &jpeg());
        assert_eq!(situacao(&laudo, "ExifTool"), Situacao::Verificado);
        assert_eq!(faltas(&laudo), ["Dados da câmera", "Data em que a foto foi tirada"]);
        assert!(laudo.ausencias[0].explicacao.contains("WhatsApp"));
    }
    let docx = zip(&[("[Content_Types].xml", b"<Types/>"), ("word/document.xml", b"<d/>")]);
    let laudo = laudo_de("vazio.docx", &docx);
    assert_eq!(faltas(&laudo), ["Autor do documento", "Data de criação do documento"]);
}

#[test]
fn data_com_o_zero_do_relogio_e_ausencia_e_nao_contradicao() {
    let app = br#"<cp:coreProperties xmlns:cp="c" xmlns:dc="d" xmlns:t="t"><dc:creator>A</dc:creator>
        <t:created>1601-01-01T00:00:00Z</t:created></cp:coreProperties>"#;
    let docx = zip(&[("[Content_Types].xml", b"<Types/>"), ("word/document.xml", b"<d/>"), ("docProps/core.xml", app)]);
    let laudo = laudo_de("zerada.docx", &docx);
    assert_eq!(faltas(&laudo), ["Data de criação de verdade: o campo está com o zero do relógio"]);
    assert!(laudo.contradicoes.is_empty(), "{:?}", laudo.contradicoes);
}

#[test]
fn linha_do_tempo_e_cadeia_num_laudo_de_verdade() {
    let app = br#"<cp:coreProperties xmlns:cp="c" xmlns:dc="d" xmlns:t="t"><dc:creator>Maria</dc:creator>
        <t:created>2024-03-05T14:07:09Z</t:created><t:modified>2024-03-06T08:00:00</t:modified></cp:coreProperties>"#;
    let docx = zip(&[("[Content_Types].xml", b"<Types/>"), ("word/document.xml", b"<d/>"), ("docProps/core.xml", app)]);
    let laudo = laudo_de("a.docx", &docx);

    let marcos: Vec<_> = laudo.linha_do_tempo.iter().filter(|m| !m.do_sistema).collect();
    assert_eq!(marcos.iter().map(|m| &*m.o_que).collect::<Vec<_>>(), ["Data de criação", "Data de modificação"]);
    // Com fuso é um instante; sem fuso, uma faixa de 28 horas.
    assert_eq!(marcos[0].mais_cedo, marcos[0].mais_tarde);
    assert_eq!(marcos[1].mais_cedo.to_owned().local.to_string(), "2024-03-05T18:00:00");
    assert_eq!(marcos[1].mais_tarde.local.to_string(), "2024-03-06T22:00:00");
    assert!(laudo.linha_do_tempo.iter().all(|m| &*m.o_que != "Acessado em"));

    assert_eq!(&*laudo.cadeia[0].frase, "O arquivo declara quando foi criado");
    assert_eq!(laudo.cadeia[0].detalhe.as_deref(), Some("Autor: Maria"));
    assert!(laudo.lacunas.iter().any(|l| &**l == "Não há registro de onde o arquivo veio"));
    let fora = laudo.para_fora().para_json().unwrap();
    assert!(!fora.contains("Autor: Maria"), "{fora}");
    assert_eq!(nucleo::Laudo::de_json(&laudo.para_json().unwrap()).unwrap(), laudo);
}
