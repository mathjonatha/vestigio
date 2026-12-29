use nucleo::{Certeza, Laudo};
use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

use crate::comum::{alertas, detalhes, falhas, laudo_de, metadados, valores};

pub fn zip(entradas: &[(&str, &[u8])]) -> Vec<u8> {
    let mut escritor = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let data = zip::DateTime::from_date_and_time(2024, 3, 5, 14, 7, 8).unwrap();
    let opcoes = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated).last_modified_time(data);
    for (nome, conteudo) in entradas {
        escritor.start_file(*nome, opcoes).unwrap();
        std::io::Write::write_all(&mut escritor, conteudo).unwrap();
    }
    escritor.finish().unwrap().into_inner()
}

const CORE: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"
 xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/">
<dc:title>Avaliação de Matemática</dc:title><dc:creator>Maria &amp; João</dc:creator>
<cp:lastModifiedBy>Revisora</cp:lastModifiedBy><cp:revision>7</cp:revision>
<dcterms:created>2024-03-05T14:07:09Z</dcterms:created><dcterms:modified>2024-03-06T08:00:00Z</dcterms:modified>
</cp:coreProperties>"#;

const APP: &str = r#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties">
<Application>Microsoft Office Word</Application><Company>Colégio Exemplo</Company><TotalTime>95</TotalTime><Pages>4</Pages>
<DocSecurity>0</DocSecurity></Properties>"#;

const CUSTOM: &str = r#"<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties"
 xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes">
<property fmtid="{x}" pid="2" name="Cliente"><vt:lpwstr>Escola 12</vt:lpwstr></property></Properties>"#;

const RELS: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink"
 Target="https://exemplo.invalid/pagina" TargetMode="External"/>
<Relationship Id="r2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/attachedTemplate"
 Target="file:///C:/modelos/prova.dotm" TargetMode="External"/>
<Relationship Id="r3" Type="x/styles" Target="styles.xml"/></Relationships>"#;

fn office(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "Office", campo)
}

#[test]
fn propriedades_macro_e_vinculos_de_um_docx() {
    let arquivo = zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("word/document.xml", b"<document/>"),
        ("word/vbaProject.bin", b"macro de mentira"),
        ("word/_rels/settings.xml.rels", RELS.as_bytes()),
        ("docProps/core.xml", CORE.as_bytes()),
        ("docProps/app.xml", APP.as_bytes()),
        ("docProps/custom.xml", CUSTOM.as_bytes()),
    ]);
    let laudo = laudo_de("prova.docx", &arquivo);

    assert!(falhas(&laudo, "Office").is_empty(), "{:?}", laudo.falhas);
    for (campo, esperado) in [
        ("Tipo de documento", "Documento do Word"),
        ("Título", "Avaliação de Matemática"),
        ("Autor", "Maria & João"),
        ("Último editor", "Revisora"),
        ("Número da revisão", "7"),
        ("Data de criação", "05/03/2024 14:07:09 (UTC+00:00)"),
        ("Data de modificação", "06/03/2024 08:00:00 (UTC+00:00)"),
        ("Empresa", "Colégio Exemplo"),
        ("Programa", "Microsoft Office Word"),
        ("Tempo de edição (minutos)", "95"),
        ("Páginas", "4"),
        ("Propriedade personalizada", "Cliente = Escola 12"),
        ("Macro", "Presente"),
        ("Links para a internet", "1"),
        ("Vínculos externos", "1"),
        ("Destino do vínculo", "file:///C:/modelos/prova.dotm"),
    ] {
        assert_eq!(office(&laudo, campo), [esperado], "{campo}");
    }
    assert_eq!(alertas(&laudo), ["O documento contém macro", "Há macro num arquivo cuja extensão não admite macro"]);
    let certeza = |campo: &str| metadados(&laudo, "Office").iter().find(|d| d.campo == campo).unwrap().certeza;
    assert_eq!((certeza("Autor"), certeza("Macro")), (Certeza::Indicio, Certeza::Fato));
    assert!(laudo.campos_brutos.iter().any(|c| c.campo == "DocSecurity" && c.valor == "0"));
    let presos: Vec<_> = metadados(&laudo, "Office")
        .iter()
        .filter(|d| !d.liberado && matches!(d.valor, nucleo::Valor::Texto(_)))
        .map(|d| &*d.campo)
        .collect();
    assert_eq!(presos, ["Título", "Propriedade personalizada", "Destino do vínculo"]);
    // A montagem interna do documento não é listada como um ZIP.
    assert!(metadados(&laudo, "ZIP").is_empty());
}

#[test]
fn planilha_e_apresentacao_limpas() {
    for (nome, parte, tipo) in
        [("notas.xlsx", "xl/workbook.xml", "Planilha do Excel"), ("aula.pptx", "ppt/presentation.xml", "Apresentação do PowerPoint")]
    {
        let arquivo = zip(&[("[Content_Types].xml", b"<Types/>"), (parte, b"<a/>"), ("docProps/core.xml", CORE.as_bytes())]);
        let laudo = laudo_de(nome, &arquivo);
        assert!(falhas(&laudo, "Office").is_empty() && laudo.alertas.is_empty(), "{:?} {:?}", laudo.falhas, laudo.alertas);
        assert_eq!(office(&laudo, "Tipo de documento"), [tipo]);
        assert_eq!(office(&laudo, "Autor"), ["Maria & João"]);
        assert_eq!(office(&laudo, "Macro"), ["Não encontrada"]);
        assert_eq!(office(&laudo, "Vínculos externos"), ["0"]);
    }
}

#[test]
fn bomba_dentro_do_documento_e_parada_no_teto() {
    let enorme = vec![b' '; 40 * 1024 * 1024];
    let arquivo = zip(&[("[Content_Types].xml", b"<Types/>"), ("word/document.xml", b"<d/>"), ("docProps/core.xml", &enorme)]);
    assert!(arquivo.len() < 100 * 1024);
    let laudo = laudo_de("bomba.docx", &arquivo);
    assert_eq!(falhas(&laudo, "Office"), ["passa do limite de 8388608 bytes descompactados"]);
    assert_eq!(detalhes(&laudo, "Office"), ["docProps/core.xml"]);
    assert_eq!(office(&laudo, "Macro"), ["Não encontrada"]);
    assert_eq!(alertas(&laudo), ["Compactação anormal"]);
}

#[test]
fn documento_corrompido_ou_com_senha_gera_falha() {
    let mut cortado = zip(&[("[Content_Types].xml", b"<Types/>"), ("word/document.xml", b"<d/>")]);
    cortado.truncate(cortado.len() / 2);
    let laudo = laudo_de("cortado.docx", &cortado);
    assert_eq!(falhas(&laudo, "Office").len(), 1);
    assert!(falhas(&laudo, "Office")[0].starts_with("o ZIP não pôde ser aberto"), "{:?}", laudo.falhas);
    assert!(laudo.secoes.len() >= 3);

    let laudo = laudo_de("senha.docx", b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1\0\0\0\0\0\0\0\0");
    assert_eq!(falhas(&laudo, "Office"), ["o contêiner não é um documento do Office atual: não foi aberto"]);

    let laudo = laudo_de(
        "ruim.docx",
        &zip(&[("[Content_Types].xml", b"<Types/>"), ("word/document.xml", b"<a/>"), ("docProps/core.xml", b"<a><b>")]),
    );
    assert_eq!(falhas(&laudo, "Office"), ["XML inválido: o documento está incompleto"]);
    assert_eq!(detalhes(&laudo, "Office"), ["docProps/core.xml"]);
}

#[test]
fn macro_na_extensao_certa_nao_e_disfarce_nem_extensao_falsa() {
    for (nome, parte) in [("a.docm", "word/document.xml"), ("a.xlsm", "xl/workbook.xml"), ("a.pptm", "ppt/presentation.xml")] {
        let pasta = parte.split('/').next().unwrap();
        let macro_ = format!("{pasta}/vbaProject.bin");
        let arquivo = zip(&[("[Content_Types].xml", b"<Types/>"), (parte, b"<a/>"), (&macro_, b"x")]);
        let laudo = laudo_de(nome, &arquivo);
        assert_eq!(alertas(&laudo), ["O documento contém macro"], "{nome}");
    }
}

const W: &str = r#"xmlns:w="urn:w" xmlns:w14="urn:w14" xmlns:w15="urn:w15" xmlns:wp="urn:wp""#;

pub fn docx(corpo: &str, partes: &[(&str, &str)]) -> Vec<u8> {
    let documento = format!("<w:document {W}><w:body>{corpo}</w:body></w:document>");
    let mut entradas = vec![("[Content_Types].xml", b"<Types/>".as_slice()), ("word/document.xml", documento.as_bytes())];
    entradas.extend(partes.iter().map(|(n, c)| (*n, c.as_bytes())));
    zip(&entradas)
}

const ESCONDIDO: &str = "Há conteúdo guardado que não aparece na leitura normal";

#[test]
fn revisoes_comentarios_pessoas_e_texto_oculto_de_um_docx() {
    let corpo = r#"<w:p><w:r><w:t>Texto normal</w:t></w:r>
<w:del w:id="1" w:author="Ana" w:date="2024-03-05T10:00:00Z"><w:r><w:delText>gabarito: B</w:delText></w:r></w:del>
<w:ins w:id="2" w:author="Bia" w:date="2024-03-07T11:30:00Z"><w:r><w:t>gabarito: C</w:t></w:r></w:ins></w:p>
<w:p><w:r><w:rPr><w:vanish/></w:rPr><w:t>resposta </w:t></w:r><w:r><w:rPr><w:vanish w:val="true"/></w:rPr><w:t>escondida</w:t></w:r>
<w:r><w:rPr><w:vanish w:val="0"/></w:rPr><w:t>visível</w:t></w:r>
<w:r><w:rPr><w:rPrChange w:author="Caio" w:date="2024-03-06T00:00:00Z"><w:rPr><w:vanish/></w:rPr></w:rPrChange></w:rPr><w:t>era oculto</w:t></w:r></w:p>
<wp:docPr id="1" name="x" descr="C:\Users\joana.silva\Desktop\figura.png"/>"#;
    let comentarios = format!(
        r#"<w:comments {W}><w:comment w:id="0" w:author="Davi" w:date="2024-03-08T09:00:00Z"><w:p><w:r><w:t>Trocar a</w:t></w:r></w:p><w:p><w:r><w:t>questão 3</w:t></w:r></w:p></w:comment></w:comments>"#
    );
    let pessoas = format!(
        r#"<w15:people {W}><w15:person w15:author="Davi"><w15:presenceInfo w15:providerId="AD" w15:userId="S::davi@exemplo.invalid::1"/></w15:person></w15:people>"#
    );
    let ajustes = format!(
        r#"<w:settings {W}><w:trackRevisions/><w:rsids><w:rsidRoot w:val="00AA11BB"/><w:rsid w:val="00AA11BB"/><w:rsid w:val="00CC22DD"/></w:rsids><w15:docId w15:val="{{1234}}"/></w:settings>"#
    );
    let partes = [("word/comments.xml", &*comentarios), ("word/people.xml", &pessoas), ("word/settings.xml", &ajustes)];
    let laudo = laudo_de("prova.docx", &docx(corpo, &partes));
    assert!(falhas(&laudo, "Office").is_empty(), "{:?}", laudo.falhas);
    for (campo, esperado) in [
        ("Trecho apagado", "gabarito: B (por Ana, em 2024-03-05)"),
        ("Trecho inserido", "gabarito: C (por Bia, em 2024-03-07)"),
        ("Texto oculto", "resposta escondida"),
        ("Comentário de revisão", "Trocar a questão 3 (por Davi, em 2024-03-08)"),
        ("Conta registrada no documento", "Davi — AD: S::davi@exemplo.invalid::1"),
        ("Nome de usuário num caminho do computador", "joana.silva"),
        ("Sessões de edição registradas (RSID)", "2"),
        ("Primeira sessão de edição (rsidRoot)", "00AA11BB"),
        ("Controle de alterações", "Ligado"),
        ("Outras alterações controladas (formatação, parágrafos, texto movido)", "1"),
    ] {
        assert_eq!(office(&laudo, campo), [esperado], "{campo}");
    }
    assert_eq!(office(&laudo, "Autor de revisão ou comentário"), ["Ana", "Bia", "Caio", "Davi"]);
    assert_eq!(alertas(&laudo), [ESCONDIDO]);
    // O Word grava a hora local com "Z": o fuso não é presumido.
    let marco = laudo.linha_do_tempo.iter().find(|m| m.o_que == "Primeira alteração controlada").unwrap();
    assert_eq!((marco.quando.local.to_string().as_str(), marco.quando.fuso), ("2024-03-05T10:00:00", None));
    assert!(laudo.cadeia.iter().any(|p| p.frase.contains("revisões ou comentários")));
    assert!(metadados(&laudo, "Office").iter().all(|d| d.campo != "Trecho apagado" || d.certeza == Certeza::Indicio));
}

#[test]
fn docx_comum_nao_ganha_achado_de_revisao() {
    let corpo = r#"<w:p><w:pPr><w:rPr><w:vanish/></w:rPr></w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t>Só texto</w:t></w:r></w:p>
<wp:docPr id="1" name="x" descr="Foto de um site https://exemplo.invalid/users/maria/1.png"/>"#;
    let laudo = laudo_de("prova.docx", &docx(corpo, &[]));
    assert!(falhas(&laudo, "Office").is_empty(), "{:?}", laudo.falhas);
    assert!(alertas(&laudo).is_empty(), "{:?}", alertas(&laudo));
    let campos: Vec<&str> = metadados(&laudo, "Office").iter().map(|d| &*d.campo).collect();
    assert_eq!(campos, ["Tipo de documento", "Macro", "Links para a internet", "Vínculos externos"]);
}

#[test]
fn abas_linhas_e_comentarios_de_uma_planilha() {
    let pasta = r#"<workbook><sheets><sheet name="Prova" sheetId="1"/><sheet name="Gabarito" sheetId="2" state="hidden"/>
<sheet name="Notas" sheetId="3" state="veryHidden"/></sheets></workbook>"#;
    let folha = r#"<worksheet><cols><col min="3" max="9" hidden="1"/></cols><sheetData><row r="1"/><row r="2" hidden="1"/></sheetData></worksheet>"#;
    let comentarios = r#"<comments><authors><author>Eva</author></authors><commentList>
<comment ref="A1" authorId="0"><text><r><t>conferir</t></r></text></comment></commentList></comments>"#;
    let arquivo = zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("xl/workbook.xml", pasta.as_bytes()),
        ("xl/worksheets/sheet1.xml", folha.as_bytes()),
        ("xl/comments1.xml", comentarios.as_bytes()),
    ]);
    let laudo = laudo_de("notas.xlsx", &arquivo);
    assert!(falhas(&laudo, "Office").is_empty(), "{:?}", laudo.falhas);
    assert_eq!(office(&laudo, "Aba oculta"), ["Gabarito", "Notas (muito oculta)"]);
    assert_eq!(office(&laudo, "Linhas ocultas"), ["1"]);
    assert_eq!(office(&laudo, "Faixas de colunas ocultas"), ["1"]);
    assert_eq!(office(&laudo, "Comentário de revisão"), ["conferir (por Eva)"]);
    assert_eq!(alertas(&laudo), [ESCONDIDO]);
}

#[test]
fn slides_ocultos_anotacoes_e_comentarios_de_uma_apresentacao() {
    let apresentacao = r#"<p:presentation xmlns:p="urn:p" xmlns:r="urn:r"><p:sldIdLst><p:sldId id="256" r:id="rId3"/><p:sldId id="257" r:id="rId2"/></p:sldIdLst></p:presentation>"#;
    let rels = r#"<Relationships><Relationship Id="rId2" Type="s" Target="slides/slide1.xml"/><Relationship Id="rId3" Type="s" Target="slides/slide2.xml"/></Relationships>"#;
    let anotacao = r#"<p:notes xmlns:p="urn:p" xmlns:a="urn:a"><a:p><a:r><a:t>Lembrar do gabarito</a:t></a:r><a:fld type="slidenum"><a:t>7</a:t></a:fld></a:p></p:notes>"#;
    let autores = r#"<p:cmAuthorLst xmlns:p="urn:p"><p:cmAuthor id="0" name="Fabi"/></p:cmAuthorLst>"#;
    let comentario = r#"<p:cmLst xmlns:p="urn:p"><p:cm authorId="0" dt="2024-04-01T08:00:00.000"><p:pos x="1" y="1"/><p:text>rever</p:text></p:cm></p:cmLst>"#;
    let arquivo = zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("ppt/presentation.xml", apresentacao.as_bytes()),
        ("ppt/_rels/presentation.xml.rels", rels.as_bytes()),
        ("ppt/slides/slide1.xml", br#"<p:sld xmlns:p="urn:p" show="0"/>"#),
        ("ppt/slides/slide2.xml", br#"<p:sld xmlns:p="urn:p"/>"#),
        ("ppt/notesSlides/notesSlide1.xml", anotacao.as_bytes()),
        ("ppt/commentAuthors.xml", autores.as_bytes()),
        ("ppt/comments/comment1.xml", comentario.as_bytes()),
    ]);
    let laudo = laudo_de("aula.pptx", &arquivo);
    assert!(falhas(&laudo, "Office").is_empty(), "{:?}", laudo.falhas);
    // O slide1.xml é o segundo a aparecer.
    assert_eq!(office(&laudo, "Slide oculto"), ["slide 2"]);
    assert_eq!(office(&laudo, "Anotação de slide"), ["Lembrar do gabarito"]);
    assert_eq!(office(&laudo, "Comentário de revisão"), ["rever (por Fabi, em 2024-04-01)"]);
    assert_eq!(alertas(&laudo), [ESCONDIDO]);
}

/// O Google Docs grava `customXML`, e outros programas variam as maiúsculas das partes.
#[test]
fn maiusculas_no_nome_das_partes_nao_impedem_a_leitura() {
    let documento = format!(
        r#"<w:document {W}><w:body><w:p><w:del w:author="A"><w:r><w:delText>trecho velho</w:delText></w:r></w:del></w:p></w:body></w:document>"#
    );
    for variacao in [
        ["customXML/item1.xml", "word/document.xml", "docProps/core.xml", "[Content_Types].xml"],
        ["CustomXml/item1.xml", "Word/Document.xml", "docprops/Core.xml", "[content_types].xml"],
        ["docMetadata/x.xml", "word/document2.xml", "docProps/core.xml", "[Content_Types].xml"],
    ] {
        let arquivo =
            zip(&[(variacao[3], b"<Types/>"), (variacao[0], b"<a/>"), (variacao[1], documento.as_bytes()), (variacao[2], CORE.as_bytes())]);
        let laudo = laudo_de("prova.docx", &arquivo);
        assert!(falhas(&laudo, "Office").is_empty(), "{variacao:?}: {:?}", laudo.falhas);
        assert_eq!(office(&laudo, "Autor"), ["Maria & João"], "{variacao:?}");
        assert_eq!(office(&laudo, "Trecho apagado"), ["trecho velho (por A)"], "{variacao:?}");
        assert!(office(&laudo, "Entradas fora do padrão do Office").is_empty(), "{variacao:?}");
        assert!(laudo.para_fora().para_json().unwrap().contains("Maria & João"), "{variacao:?}");
    }
}

#[test]
fn entrada_estranha_nao_impede_a_leitura_mas_segura_o_que_iria_para_a_ia() {
    let arquivo = zip(&[
        ("[Content_Types].xml", b"<Types/>"),
        ("word/document.xml", b"<document/>"),
        ("docProps/core.xml", CORE.as_bytes()),
        ("CANARIO-segredo/notas.txt", b"x"),
    ]);
    let laudo = laudo_de("prova.docx", &arquivo);
    assert!(falhas(&laudo, "Office").is_empty(), "{:?}", laudo.falhas);
    assert_eq!(office(&laudo, "Autor"), ["Maria & João"]);
    assert_eq!(office(&laudo, "Entrada fora do padrão"), ["CANARIO-segredo/notas.txt"]);
    let fora = laudo.para_fora().para_json().unwrap();
    for texto in ["Maria", "Matemática", "Revisora", "CANARIO"] {
        assert!(!fora.contains(texto), "{texto}");
    }
}

#[test]
fn so_vinculo_para_endereco_de_rede_alerta() {
    let rels = |alvo: &str| {
        format!(r#"<Relationships><Relationship Id="r1" Type="x/mailMergeSource" Target="{alvo}" TargetMode="External"/></Relationships>"#)
    };
    let com = |alvo: &str| {
        let relacoes = rels(alvo);
        let arquivo = zip(&[
            ("[Content_Types].xml", b"<Types/>"),
            ("word/document.xml", b"<d/>"),
            ("word/_rels/settings.xml.rels", relacoes.as_bytes()),
        ]);
        laudo_de("m.docx", &arquivo)
    };
    let local = com("file:///C:\\Users\\joana\\Desktop\\lista.xlsx");
    assert!(alertas(&local).is_empty(), "{:?}", local.alertas);
    assert_eq!(office(&local, "Vínculos externos"), ["1"]);
    assert_eq!(office(&local, "Nome de usuário num caminho do computador"), ["joana"]);
    assert!(!local.para_fora().para_json().unwrap().contains("joana"));
    for alvo in ["https://exemplo.invalid/lista.xlsx", "\\\\servidor\\turmas\\lista.xlsx"] {
        let laudo = com(alvo);
        assert_eq!(alertas(&laudo), ["O documento tem vínculos externos"], "{alvo}");
        assert_eq!(office(&laudo, "Vínculos para endereço de rede"), ["1"]);
    }
}
