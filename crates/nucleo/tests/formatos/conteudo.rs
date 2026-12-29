//! O texto de um arquivo nunca vira metadado: nem aparece nas seções, nem nos alertas,
//! nem nas falhas. Só no `campos_brutos` do JSON.

use crate::comum::{exiftool, laudo_de};
use crate::office::zip;

const MARCA: &str = "SEGREDO-DA-PROVA-7391";

fn formatos_de_texto() -> Vec<(&'static str, String)> {
    let json = format!(r#"{{"Title":"{MARCA}","Author":"{MARCA}","Description":"{MARCA}","Comment":"{MARCA}"}}"#);
    let svg = format!(r#"<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg"><title>{MARCA}</title><desc>{MARCA}</desc></svg>"#);
    vec![
        ("dados.json", json.clone()),
        ("foto.jpg", json.clone()),
        ("disfarce.pdf", json.clone()),
        // Um JSON que cita o cabeçalho de um PDF é reconhecido como PDF pelo começo.
        ("duas-caras.pdf", format!(r#"{{"Title":"{MARCA}","y":"%PDF-1.4"}}"#)),
        (
            "pagina.html",
            format!(
                r#"<!DOCTYPE html><html><head><title>{MARCA}</title><meta name="author" content="{MARCA}">
                <meta name="description" content="{MARCA}"></head><body>x</body></html>"#
            ),
        ),
        (
            "agenda.ics",
            format!(
                "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nSUMMARY:{MARCA}\r\nDESCRIPTION:{MARCA}\r\n\
                     END:VEVENT\r\nEND:VCALENDAR\r\n"
            ),
        ),
        ("contato.vcf", format!("BEGIN:VCARD\r\nVERSION:3.0\r\nFN:{MARCA}\r\nTITLE:{MARCA}\r\nNOTE:{MARCA}\r\nEND:VCARD\r\n")),
        ("dados.xml", format!(r#"<?xml version="1.0"?><doc><Title>{MARCA}</Title><Author>{MARCA}</Author></doc>"#)),
        ("desenho.svg", svg.clone()),
        ("desenho.png", svg),
        (
            "lista.plist",
            format!(
                r#"<?xml version="1.0"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "x.dtd">
                <plist version="1.0"><dict><key>Title</key><string>{MARCA}</string></dict></plist>"#
            ),
        ),
    ]
}

#[test]
fn texto_de_arquivo_de_texto_so_vai_para_o_json() {
    let com_exiftool = exiftool().is_some();
    for (nome, conteudo) in formatos_de_texto() {
        let laudo = laudo_de(nome, conteudo.as_bytes());
        let visivel = format!("{:?} {:?} {:?}", laudo.secoes, laudo.alertas, laudo.falhas);
        assert!(!visivel.contains(MARCA), "{nome}: {visivel}");
        // O teste só vale se o ExifTool de fato leu o texto.
        if com_exiftool && nome.ends_with(".json") {
            assert!(laudo.campos_brutos.iter().any(|c| c.valor.contains(MARCA)), "{nome}");
        }
    }
}

#[test]
fn partes_do_documento_do_office_nao_viram_metadado() {
    let app = format!(
        r#"<Properties xmlns="p" xmlns:vt="v"><Company>Escola</Company><TitlesOfParts><vt:vector>
        <vt:lpstr>{MARCA}</vt:lpstr></vt:vector></TitlesOfParts></Properties>"#
    );
    let arquivo = zip(&[("[Content_Types].xml", b"<Types/>"), ("word/document.xml", b"<d/>"), ("docProps/app.xml", app.as_bytes())]);
    let laudo = laudo_de("prova.docx", &arquivo);
    let visivel = format!("{:?} {:?} {:?}", laudo.secoes, laudo.alertas, laudo.falhas);
    assert!(!visivel.contains(MARCA), "{visivel}");
}
