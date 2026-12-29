//! O que sai do crate: a planilha lida por outra biblioteca, o manifesto e a paleta.

use std::io::Cursor;

use calamine::{Data as Celula, Reader, Xlsx};
use design_system::captura::cor_no_tema_claro;
use design_system::tokens::Cor;
use nucleo::{Alerta, Certeza, Dado, Data, Laudo, Secao, TipoSecao, Valor};
use relatorio::{Manifesto, Relatorio, Situacao, paleta, sha256};

fn laudo(nome: &str, dados: Vec<(&'static str, Valor)>) -> Laudo {
    let dado = |(campo, valor): (&'static str, Valor)| Dado {
        campo: campo.into(),
        valor,
        fonte: "teste".into(),
        certeza: Certeza::Fato,
        liberado: false,
    };
    Laudo {
        versao_formato: nucleo::VERSAO_FORMATO,
        regras_de_saida: nucleo::REGRAS_DE_SAIDA,
        nome: nome.into(),
        caminho: format!(r"C:\p\{nome}"),
        inalterado: true,
        alertas: vec![Alerta::novo("=SOMA(A1)", "-2+3")],
        secoes: vec![Secao { tipo: TipoSecao::Metadados, grupo: None, dados: dados.into_iter().map(dado).collect() }],
        falhas: Vec::new(),
        campos_brutos: Vec::new(),
        contradicoes: Vec::new(),
        cobertura: Vec::new(),
        ausencias: Vec::new(),
        linha_do_tempo: Vec::new(),
        cadeia: Vec::new(),
        lacunas: Vec::new(),
        filhos: Vec::new(),
    }
}

fn relatorio(laudos: &[Laudo]) -> Relatorio<'_> {
    let quando = jiff::civil::date(2026, 12, 29).at(10, 0, 0, 0).to_zoned(jiff::tz::TimeZone::fixed(jiff::tz::offset(-3)));
    Relatorio { laudos, quando: quando.unwrap(), versao_app: "0.1.0", responsavel: None, caso: Some("Caso: 1/2"), pedido_por_ia: false }
}

fn abrir(bytes: Vec<u8>) -> Xlsx<Cursor<Vec<u8>>> {
    Xlsx::new(Cursor::new(bytes)).unwrap()
}

#[test]
fn a_paleta_e_a_dos_tokens_no_tema_claro() {
    let tokens = [
        (paleta::TEXTO, Cor::Texto),
        (paleta::SECUNDARIO, Cor::TextoSecundario),
        (paleta::APAGADO, Cor::TextoApagado),
        (paleta::SUAVE, Cor::SuperficieSuave),
        (paleta::BORDA, Cor::Borda),
        (paleta::DESTAQUE, Cor::Destaque),
        (paleta::SUCESSO, Cor::Sucesso),
        (paleta::ATENCAO, Cor::Atencao),
        (paleta::PERIGO, Cor::Perigo),
    ];
    for (nossa, token) in tokens {
        let (r, g, b) = cor_no_tema_claro(token);
        let do_token = u32::from_be_bytes([0, r, g, b]);
        assert_eq!(nossa, do_token, "{token:?}: #{nossa:06X} e o token é #{do_token:06X}");
    }
}

#[test]
fn nada_vira_formula_e_numeros_e_datas_sao_de_verdade() {
    let sem_fuso = Data { local: jiff::civil::date(2026, 3, 11).at(9, 30, 0, 0), fuso: None };
    let antiga = Data { local: jiff::civil::date(1899, 1, 1).at(0, 0, 0, 0), fuso: None };
    let perigosos = ["=CMD|'/C calc'!A0", "+1+1", "-2", "@SOMA(A1)", "a\0b\u{1}c\u{202e}"];
    let mut dados: Vec<(&'static str, Valor)> = perigosos.iter().map(|p| ("texto", Valor::from(*p))).collect();
    dados.extend([
        ("tamanho", Valor::Bytes { bytes: 1234 }),
        ("número enorme", Valor::Numero { numero: 1_234_567_890_123_456_789 }),
        ("hash", "0123456789012345678901234567890123456789".into()),
        ("data", sem_fuso.into()),
        ("antiga", antiga.into()),
        ("longo", "á".repeat(40_000).into()),
    ]);
    let laudos = [laudo("=x.pdf", dados)];
    let mut planilha = abrir(relatorio::xlsx(&relatorio(&laudos)).unwrap());
    assert_eq!(
        planilha.sheet_names(),
        ["Resumo", "Dados", "Alertas", "História", "Linha do tempo", "Arquivos de dentro", "Contradições", "Cobertura", "Sobre"]
    );
    for aba in planilha.sheet_names() {
        let formulas = planilha.worksheet_formula(&aba).unwrap();
        assert!(formulas.used_cells().all(|(_, _, f)| f.is_empty()), "fórmula em {aba}");
    }
    let folha = planilha.worksheet_range("Dados").unwrap();
    let valor = |linha: u32| folha.get_value((linha + 2, 3)).unwrap().clone();
    let texto = |linha| match valor(linha) {
        Celula::String(t) => t,
        outro => panic!("linha {linha}: {outro:?}"),
    };
    for (i, perigoso) in perigosos.iter().take(4).enumerate() {
        assert_eq!(texto(i as u32), *perigoso);
    }
    assert_eq!(texto(4), "a[U+0000]b[U+0001]c[U+202E]");
    assert_eq!(valor(5), Celula::Float(1234.0));
    assert_eq!(texto(6), "1.234.567.890.123.456.789", "o Excel arredondaria");
    assert_eq!(texto(7), "0123456789012345678901234567890123456789");
    assert!(matches!(valor(8), Celula::DateTime(d) if d.as_f64().fract() > 0.39), "{:?}", valor(8));
    assert_eq!(texto(9), "01/01/1899 00:00:00 (fuso não informado)");
    let cortado = texto(10);
    assert!(cortado.encode_utf16().count() <= 32_767 && cortado.contains("40000 caracteres"), "{}", cortado.len());
    let sobre: Vec<String> = planilha.worksheet_range("Sobre").unwrap().cells().map(|(_, _, c)| c.to_string()).collect();
    assert!(sobre.iter().any(|l| l.contains("Valor cortado em Dados")), "{sobre:?}");
}

#[test]
fn um_duzentos_e_nenhum() {
    let laudos: Vec<Laudo> = (0..200).map(|i| laudo(&format!("{i}.pdf"), vec![("a", "b".into())])).collect();
    let mut planilha = abrir(relatorio::xlsx(&relatorio(&laudos)).unwrap());
    assert_eq!(planilha.worksheet_range("Resumo").unwrap().height(), 202);
    assert_eq!(planilha.worksheet_range("Dados").unwrap().height(), 202);
    let mut vazio = laudo("vazio.bin", Vec::new());
    vazio.alertas.clear();
    vazio.secoes.clear();
    assert!(relatorio::xlsx(&relatorio(&[vazio])).is_ok());
    assert!(relatorio::xlsx(&relatorio(&[])).is_err() && relatorio::pdf(&relatorio(&[])).is_err());
}

#[test]
fn o_pdf_tem_metadados_e_estrutura() {
    let laudos = [laudo("prova.pdf", vec![("a", "b".into())])];
    let pdf = relatorio::pdf(&relatorio(&laudos)).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let procurar = |trecho: &[u8]| pdf.windows(trecho.len()).any(|j| j == trecho);
    assert!(procurar(b"/StructTreeRoot"), "sem marcação de estrutura para leitor de tela");
    assert!(procurar(b"/Title"));
}

#[test]
fn o_nome_vem_do_caso_ou_do_arquivo() {
    let laudos = [laudo("prova final.pdf", Vec::new()), laudo("b.pdf", Vec::new())];
    assert_eq!(relatorio(&laudos).nome_base(), "laudo-Caso- 1-2-2026-12-29");
    let mut sem_caso = relatorio(&laudos[..1]);
    sem_caso.caso = None;
    assert_eq!(sem_caso.nome_base(), "laudo-prova final-2026-12-29");
}

#[test]
fn manifesto_acusa_um_byte_trocado() {
    let hash = "9cd7cf199d804501d42bdac4121fab7239452011cc3d994be69cf5078218cad1";
    let mut um = laudo("a.pdf", vec![("SHA-256", hash.into())]);
    um.secoes[0].tipo = TipoSecao::Integridade;
    let laudos = [um];
    let saida = b"conteudo do laudo".to_vec();
    let manifesto = Manifesto::novo(&relatorio(&laudos), &[("laudo.pdf", &saida)]);
    let lido = Manifesto::de_json(&manifesto.para_json()).unwrap();
    assert_eq!(lido, manifesto);
    assert_eq!(lido.entradas[0].sha256, hash);

    let conferir = |bytes: &[u8]| -> Vec<Situacao> {
        let situacoes = lido.conferir(|_, saida| saida.then(|| sha256(bytes)));
        situacoes.into_iter().map(|(_, s)| s).collect()
    };
    assert_eq!(conferir(&saida), [Situacao::Ausente, Situacao::Igual]);
    let mut trocado = saida.clone();
    trocado[0] ^= 1;
    assert_eq!(conferir(&trocado), [Situacao::Ausente, Situacao::Mudou]);
}

#[test]
fn exportar_nunca_passa_por_cima() {
    use std::collections::HashMap;
    use std::io::ErrorKind;

    let laudos = [laudo("a.pdf", Vec::new())];
    let mut pasta: HashMap<String, Vec<u8>> = HashMap::from([("laudo-Caso- 1-2-2026-12-29.pdf".into(), b"meu".to_vec())]);
    let formatos = [relatorio::Formato::Pdf, relatorio::Formato::Planilha];
    let mut criar = |nome: &str, bytes: &[u8]| {
        if pasta.contains_key(nome) {
            return Err(ErrorKind::AlreadyExists.into());
        }
        pasta.insert(nome.to_owned(), bytes.to_vec());
        Ok(())
    };
    let feitos = relatorio::exportar(&relatorio(&laudos), &formatos, true, &mut criar).unwrap();
    let nomes: Vec<&str> = feitos.iter().map(|d| d.nome.as_str()).collect();
    assert_eq!(nomes[0], "laudo-Caso- 1-2-2026-12-29 (2).pdf");
    assert_eq!(nomes.len(), 3);
    assert_eq!(pasta["laudo-Caso- 1-2-2026-12-29.pdf"], b"meu");
    for feito in &feitos {
        assert_eq!(sha256(&pasta[&feito.nome]), feito.sha256);
    }
    let manifesto = Manifesto::de_json(std::str::from_utf8(&pasta[nomes[2]]).unwrap()).unwrap();
    assert_eq!(manifesto.saidas.iter().map(|a| a.caminho.as_str()).collect::<Vec<_>>(), nomes[..2]);
    assert!(relatorio::exportar(&relatorio(&laudos), &formatos, false, |_, _| Err(ErrorKind::PermissionDenied.into())).is_err());
}

#[test]
fn planilha_tem_contradicoes_cobertura_e_a_versao_para_ia_omite() {
    let mut um = laudo("a.pdf", vec![("Autor", "Fulana de Tal".into())]);
    um.contradicoes.push(nucleo::Contradicao {
        regra: "r".into(),
        titulo: "Datas que não combinam".into(),
        evidencias: um.secoes[0].dados.clone(),
        explicacao: "Relógio errado.".into(),
        forca: nucleo::Forca::Forte,
    });
    um.cadeia.push(nucleo::Passo {
        etapa: nucleo::Etapa::Feito,
        frase: "O arquivo declara quando foi criado".into(),
        detalhe: Some("Autor: Fulana de Tal".into()),
        quando: None,
        fonte: "Metadados".into(),
        peso: nucleo::Peso::IndicioFraco,
        nao_mostra: "Quem fez".into(),
    });
    um.ausencias.push(nucleo::Ausencia { o_que: "Assinatura".into(), explicacao: "Comum.".into() });
    um.cobertura.push(nucleo::Cobertura { analisador: "PDF".into(), situacao: nucleo::Situacao::Verificado });
    let laudos = [um];
    let celulas = |relatorio: &Relatorio, aba: &str| {
        let mut planilha = abrir(relatorio::xlsx(relatorio).unwrap());
        planilha.worksheet_range(aba).unwrap().cells().map(|(_, _, c)| c.to_string()).collect::<Vec<_>>()
    };
    let mut pedido = relatorio(&laudos);
    let contradicoes = celulas(&pedido, "Contradições");
    for trecho in ["Datas que não combinam", "forte", "Fulana de Tal", "Relógio errado."] {
        assert!(contradicoes.iter().any(|c| c == trecho), "{trecho}: {contradicoes:?}");
    }
    let cobertura = celulas(&pedido, "Cobertura");
    assert!(cobertura.iter().any(|c| c == "PDF") && cobertura.iter().any(|c| c == "Não encontrado"));

    assert!(celulas(&pedido, "História").iter().any(|c| c.contains("Fulana")));
    assert!(celulas(&pedido, "Alertas").iter().any(|c| c.contains("O que foi achado")));

    pedido.pedido_por_ia = true;
    for aba in ["Resumo", "Dados", "Alertas", "História", "Linha do tempo", "Arquivos de dentro", "Contradições", "Cobertura", "Sobre"] {
        assert!(!celulas(&pedido, aba).iter().any(|c| c.contains("Fulana")), "{aba}");
    }
    assert!(celulas(&pedido, "Resumo").iter().any(|c| c.contains("a pedido de uma IA")));
    assert!(celulas(&pedido, "Sobre").iter().any(|c| c.contains("a pedido de uma IA")));
}

#[test]
fn uma_pasta_com_o_nome_do_laudo_leva_ao_proximo_nome() {
    let pasta = tempfile::tempdir().unwrap();
    std::fs::create_dir(pasta.path().join("laudo.pdf")).unwrap();
    let erro = relatorio::gravar_novo(pasta.path(), "laudo.pdf", b"x").unwrap_err();
    assert_eq!(erro.kind(), std::io::ErrorKind::AlreadyExists);
    relatorio::gravar_novo(pasta.path(), "laudo (2).pdf", b"x").unwrap();
}
