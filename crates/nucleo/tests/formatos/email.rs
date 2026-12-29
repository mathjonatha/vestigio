use nucleo::{Certeza, Laudo};
use std::io::Write;

use crate::comum::{alertas, falhas, laudo_de, valores};

const EML: &str = "Return-Path: <retorno@exemplo.invalid>\r\n\
Received: from borda.exemplo.invalid (borda.exemplo.invalid [203.0.113.9])\r\n\
\tby caixa.destino.invalid with ESMTPS; Tue, 5 Mar 2024 14:10:00 -0300\r\n\
Authentication-Results: caixa.destino.invalid; spf=pass smtp.mailfrom=exemplo.invalid; dkim=pass; dmarc=pass\r\n\
Received: from notebook (unknown [198.51.100.7])\r\n\
\tby borda.exemplo.invalid with ESMTPA; Tue, 5 Mar 2024 14:09:55 -0300\r\n\
DKIM-Signature: v=1; a=rsa-sha256; d=exemplo.invalid; b=abc\r\n\
From: Maria Souza <maria@exemplo.invalid>\r\n\
To: =?utf-8?Q?Jo=C3=A3o?= <joao@destino.invalid>\r\n\
Subject: =?utf-8?Q?Prova_de_matem=C3=A1tica?=\r\n\
Date: Tue, 5 Mar 2024 14:09:50 -0300\r\n\
Message-ID: <abc123@exemplo.invalid>\r\n\
X-Mailer: Programa de Teste 1.0\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"parte\"\r\n\r\n\
--parte\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nSegue a prova.\r\n\
--parte\r\nContent-Type: application/octet-stream\r\n\
Content-Disposition: attachment; filename=\"prova.bin\"\r\nContent-Transfer-Encoding: base64\r\n\r\naGVsbG8=\r\n\
--parte--\r\n";

fn email(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "E-mail", campo)
}

#[test]
fn cabecalhos_caminho_e_anexos_de_um_eml() {
    let laudo = laudo_de("prova.eml", EML.as_bytes());
    assert!(falhas(&laudo, "e-mail").is_empty(), "{:?}", laudo.falhas);
    for (campo, esperado) in [
        ("Formato da mensagem", "EML"),
        ("Remetente declarado", "Maria Souza <maria@exemplo.invalid>"),
        ("Destinatários", "João <joao@destino.invalid>"),
        ("Assunto do e-mail", "Prova de matemática"),
        ("ID da mensagem", "abc123@exemplo.invalid"),
        ("Cliente de e-mail", "Programa de Teste 1.0"),
        ("Saltos registrados entre servidores", "2"),
        ("Conferências anotadas pelo servidor", "SPF: passou; DKIM: passou; DMARC: passou"),
        ("Anexos", "1"),
        ("Anexo 1", "prova.bin"),
        ("Anexo 1: tamanho em bytes", "5"),
        ("Anexo 1: SHA-256", "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"),
    ] {
        assert_eq!(email(&laudo, campo), [esperado], "{campo}");
    }
    let primeiro = &email(&laudo, "Salto 1 de 2")[0];
    assert!(primeiro.starts_with("de notebook [198.51.100.7] para borda.exemplo.invalid") && primeiro.contains("inventado"), "{primeiro}");
    let ultimo = &email(&laudo, "Salto 2 de 2")[0];
    assert!(ultimo.contains("o mais confiável"), "{ultimo}");
    assert!(email(&laudo, "Assinatura do domínio (DKIM)")[0].contains("não usa a rede"));
    assert!(alertas(&laudo).is_empty(), "{:?}", alertas(&laudo));
    let marcos: Vec<&str> = laudo.linha_do_tempo.iter().map(|m| &*m.o_que).filter(|o| !o.ends_with(" em")).collect();
    assert!(marcos.contains(&"Data declarada pelo remetente") && marcos.contains(&"Entrega registrada pelo servidor"), "{marcos:?}");
    assert!(laudo.cadeia.iter().any(|p| p.frase.contains("entregue")), "{:?}", laudo.cadeia);
    assert!(laudo.cadeia.iter().any(|p| p.frase.contains("quando foi escrito")));
    assert!(laudo.secoes.iter().flat_map(|s| &s.dados).any(|d| d.campo == "Remetente declarado" && d.certeza == Certeza::Indicio));
}

#[test]
fn dmarc_reprovado_avisa_e_texto_qualquer_nao_e_email() {
    let reprovado = EML.replace("dmarc=pass", "dmarc=fail");
    let laudo = laudo_de("x.eml", reprovado.as_bytes());
    assert_eq!(alertas(&laudo), ["O servidor registrou falha na autenticação do remetente"]);
    // Sem a extensão, o começo do arquivo basta.
    assert_eq!(email(&laudo_de("sem-extensao", EML.as_bytes()), "Anexos"), ["1"]);

    let laudo = laudo_de("ata.txt", b"From: a reuniao de ontem\r\nficou decidido que...\r\n");
    assert!(email(&laudo, "Formato da mensagem").is_empty());
    let laudo = laudo_de("vazio.eml", b"apenas um texto\r\n");
    assert_eq!(falhas(&laudo, "e-mail").len(), 1);
}

/// Um MSG mínimo, montado com as entradas que o Outlook usa.
pub fn msg(transporte: Option<&str>) -> Vec<u8> {
    let mut arquivo = cfb::CompoundFile::create(std::io::Cursor::new(Vec::new())).unwrap();
    let largo = |t: &str| t.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
    let mut propriedades = vec![0; 32];
    // PR_CLIENT_SUBMIT_TIME: 2024-03-05T17:00:00Z.
    let filetime = (1_709_658_000u64 + 11_644_473_600) * 10_000_000;
    propriedades.extend([0x40, 0, 0x39, 0, 0, 0, 0, 0]);
    propriedades.extend(filetime.to_le_bytes());
    let mut fluxos = vec![
        ("/__properties_version1.0".to_owned(), propriedades),
        ("/__substg1.0_0037001F".to_owned(), largo("Gabarito")),
        ("/__substg1.0_0C1A001F".to_owned(), largo("Ana")),
        ("/__substg1.0_0C1F001F".to_owned(), largo("ana@exemplo.invalid")),
        ("/__attach_version1.0_#00000000/__substg1.0_3707001F".to_owned(), largo("folha.txt")),
        ("/__attach_version1.0_#00000000/__substg1.0_37010102".to_owned(), b"hello".to_vec()),
    ];
    if let Some(transporte) = transporte {
        fluxos.push(("/__substg1.0_007D001F".to_owned(), largo(transporte)));
    }
    arquivo.create_storage("/__attach_version1.0_#00000000").unwrap();
    for (caminho, bytes) in fluxos {
        arquivo.create_stream(&caminho).unwrap().write_all(&bytes).unwrap();
    }
    arquivo.flush().unwrap();
    arquivo.into_inner().into_inner()
}

#[test]
fn msg_com_e_sem_cabecalhos_de_transporte() {
    let laudo = laudo_de("prova.msg", &msg(None));
    assert!(falhas(&laudo, "e-mail").is_empty(), "{:?}", laudo.falhas);
    assert_eq!(email(&laudo, "Formato da mensagem"), ["MSG (Outlook)"]);
    assert_eq!(email(&laudo, "Remetente declarado"), ["Ana <ana@exemplo.invalid>"]);
    assert_eq!(email(&laudo, "Assunto do e-mail"), ["Gabarito"]);
    assert_eq!(email(&laudo, "Anexo 1"), ["folha.txt"]);
    assert!(email(&laudo, "Caminho da mensagem")[0].contains("não guarda"));
    assert!(laudo.linha_do_tempo.iter().any(|m| m.o_que == "Envio registrado pelo Outlook"));

    let cabecalhos = EML.split("MIME-Version").next().unwrap();
    let laudo = laudo_de("prova.msg", &msg(Some(cabecalhos)));
    assert_eq!(email(&laudo, "Saltos registrados entre servidores"), ["2"]);
    assert!(email(&laudo, "Caminho da mensagem").is_empty());
}
