use lopdf::{
    Document, EncryptionState, EncryptionVersion, IncrementalDocument, Object, ObjectId, Permissions, Stream, StringFormat, dictionary,
    text_string,
};
use nucleo::{Certeza, Laudo};

use crate::comum::{alertas, falhas, laudo_de, metadados, valores};

const XMP: &str = r#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:xmpMM="http://ns.adobe.com/xap/1.0/mm/" xmp:CreatorTool="Editor XMP">
   <dc:creator><rdf:Seq><rdf:li>João &amp; Maria</rdf:li></rdf:Seq></dc:creator>
   <xmp:CreateDate>2024-03-05T14:07:09-03:00</xmp:CreateDate>
   <xmpMM:DocumentID>uuid:1234</xmpMM:DocumentID>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
<?xpacket end="w"?>"#;

/// PDF com `paginas` páginas e nada mais. Devolve também o catálogo.
pub fn documento(paginas: i64) -> (Document, ObjectId) {
    let mut doc = Document::with_version("1.7");
    let arvore = doc.new_object_id();
    let filhas: Vec<Object> = (0..paginas).map(|_| doc.add_object(dictionary! { "Type" => "Page", "Parent" => arvore }).into()).collect();
    doc.objects.insert(arvore, dictionary! { "Type" => "Pages", "Kids" => filhas, "Count" => paginas }.into());
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => arvore });
    doc.trailer.set("Root", catalogo);
    (doc, catalogo)
}

fn info(doc: &mut Document) {
    let info = doc.add_object(dictionary! {
        "Title" => text_string("Prova de Ciências"),
        "Author" => text_string("João & Maria"),
        "Creator" => text_string("Editor de texto"),
        "Producer" => text_string("Gerador 1.0"),
        "CreationDate" => text_string("D:20240305140709-03'00'"),
        "ModDate" => text_string("D:20240306080000"),
        "Revisor" => text_string("Ana"),
    });
    doc.trailer.set("Info", info);
}

pub fn bytes(mut doc: Document) -> Vec<u8> {
    let mut saida = Vec::new();
    doc.save_to(&mut saida).unwrap();
    saida
}

fn pdf(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "PDF", campo)
}

#[test]
fn metadados_do_info_e_do_xmp() {
    let (mut doc, catalogo) = documento(3);
    info(&mut doc);
    let xmp = doc.add_object(Stream::new(dictionary! { "Type" => "Metadata", "Subtype" => "XML" }, XMP.into()));
    doc.get_dictionary_mut(catalogo).unwrap().set("Metadata", xmp);
    let laudo = laudo_de("prova.pdf", &bytes(doc));

    assert!(falhas(&laudo, "PDF").is_empty(), "{:?}", laudo.falhas);
    assert!(laudo.alertas.is_empty(), "{:?}", laudo.alertas);
    for (campo, esperado) in [
        ("Versão do PDF", &["1.7"][..]),
        ("Marcas de fim (%%EOF)", &["1"]),
        ("Revisões", &[]),
        ("Criptografado", &["Não"]),
        ("Páginas", &["3"]),
        ("Título", &["Prova de Ciências"]),
        ("Autor", &["João & Maria"]),
        ("Programa de origem", &["Editor de texto", "Editor XMP"]),
        ("Produtor", &["Gerador 1.0"]),
        // A data do XMP é igual à do Info e aparece uma vez só.
        ("Data de criação", &["05/03/2024 14:07:09 (UTC-03:00)"]),
        ("Data de modificação", &["06/03/2024 08:00:00 (fuso não informado)"]),
        ("ID do documento", &["uuid:1234"]),
        ("Assinaturas digitais", &["0"]),
        ("Anexos", &["0"]),
        ("JavaScript", &["Não encontrado"]),
    ] {
        assert_eq!(pdf(&laudo, campo), esperado, "{campo}");
    }
    // O programa escrito no Info não é o do XMP: é a única contradição do arquivo.
    let regras: Vec<_> = laudo.contradicoes.iter().map(|c| (&*c.regra, &*c.titulo)).collect();
    assert_eq!(regras, [("info_difere_do_xmp", "Programa de origem: as duas anotações do PDF não dizem o mesmo")]);
    let certeza = |campo: &str| metadados(&laudo, "PDF").iter().find(|d| d.campo == campo).unwrap().certeza;
    assert_eq!(certeza("Páginas"), Certeza::Fato);
    assert_eq!(certeza("Autor"), Certeza::Indicio);
    assert!(laudo.campos_brutos.iter().any(|c| (c.grupo.as_str(), &*c.campo, c.valor.as_str()) == ("PDF Info", "Revisor", "Ana")));
}

#[test]
fn acusa_javascript_anexo_assinatura_e_revisoes() {
    let (mut doc, catalogo) = documento(1);
    let acao = doc.add_object(dictionary! { "S" => "JavaScript", "JS" => text_string("app.alert(1)") });
    let arquivo = doc.add_object(Stream::new(dictionary! { "Type" => "EmbeddedFile" }, b"segredo".to_vec()));
    let anexo = doc.add_object(dictionary! {
        "Type" => "Filespec", "F" => text_string("gabarito.xlsx"), "UF" => text_string("gabarito é.xlsx"),
        "EF" => dictionary! { "F" => arquivo },
    });
    let assinatura = doc.add_object(dictionary! {
        "Type" => "Sig", "Filter" => "Adobe.PPKLite", "SubFilter" => "adbe.pkcs7.detached",
        "Name" => text_string("Diretor"), "M" => text_string("D:20240305140709Z"),
        "ByteRange" => vec![0.into(), 10.into(), 20.into(), 30.into()],
        "Contents" => Object::String(vec![0; 16], StringFormat::Hexadecimal),
    });
    let campo = doc.add_object(dictionary! { "FT" => "Sig", "V" => assinatura });
    let catalogo = doc.get_dictionary_mut(catalogo).unwrap();
    catalogo.set("OpenAction", acao);
    catalogo.set("AcroForm", dictionary! { "Fields" => vec![campo.into()] });
    catalogo.set("Names", dictionary! { "EmbeddedFiles" => dictionary! { "Names" => vec![text_string("a"), anexo.into()] } });
    let original = bytes(doc);

    // Uma gravação incremental, como a de quem edita e salva por cima.
    let anterior = Document::load_mem(&original).unwrap();
    let mut incremental = IncrementalDocument::create_from(original, anterior);
    incremental.new_document.add_object(dictionary! { "Type" => "Anotacao" });
    let mut final_ = Vec::new();
    incremental.save_to(&mut final_).unwrap();

    let laudo = laudo_de("assinado.pdf", &final_);
    assert!(falhas(&laudo, "PDF").is_empty(), "{:?}", laudo.falhas);
    for (campo, esperado) in [
        ("Marcas de fim (%%EOF)", "2"),
        ("Revisões", "2"),
        ("JavaScript", "Presente"),
        ("Anexos", "1"),
        ("Nome do anexo", "gabarito é.xlsx"),
        ("Assinaturas digitais", "1"),
        ("Assinatura 1: nome", "Diretor"),
        ("Assinatura 1: data", "05/03/2024 14:07:09 (UTC+00:00)"),
        ("Assinatura 1: formato", "adbe.pkcs7.detached"),
        // A assinatura do arquivo é de mentira: a faixa não é a de uma assinatura.
        ("Assinatura 1: o que ela cobre", "A faixa assinada não é a que uma assinatura normal usa"),
    ] {
        assert_eq!(pdf(&laudo, campo), [esperado], "{campo}");
    }
    let depois = final_.len() as u64 - 50;
    assert_eq!(pdf(&laudo, "Bytes depois do trecho assinado"), [nucleo::Valor::Bytes { bytes: depois }.to_string()]);
    assert_eq!(
        alertas(&laudo),
        [
            "O PDF parece ter sido gravado mais de uma vez",
            "A assinatura digital não confere",
            "Há conteúdo depois da última assinatura",
            "O PDF traz arquivos anexados",
            "O PDF contém JavaScript",
        ]
    );
}

fn cifrado(senha: &str) -> Vec<u8> {
    let (mut doc, _) = documento(2);
    info(&mut doc);
    let id = || Object::String(vec![7; 16], StringFormat::Literal);
    doc.trailer.set("ID", vec![id(), id()]);
    let estado = EncryptionState::try_from(EncryptionVersion::V2 {
        document: &doc,
        owner_password: "dono",
        user_password: senha,
        key_length: 128,
        permissions: Permissions::all(),
    })
    .unwrap();
    doc.encrypt(&estado).unwrap();
    bytes(doc)
}

#[test]
fn cifrado_sem_senha_de_abertura_e_lido() {
    let laudo = laudo_de("restrito.pdf", &cifrado(""));
    assert!(falhas(&laudo, "PDF").is_empty(), "{:?}", laudo.falhas);
    assert_eq!(pdf(&laudo, "Criptografado"), ["Sim, abre sem senha"]);
    assert_eq!(pdf(&laudo, "Páginas"), ["2"]);
    assert_eq!(pdf(&laudo, "Título"), ["Prova de Ciências"]);
}

#[test]
fn cifrado_com_senha_vira_falha() {
    let laudo = laudo_de("senha.pdf", &cifrado("segredo"));
    assert_eq!(pdf(&laudo, "Criptografado"), ["Sim, e exige senha para abrir"]);
    assert_eq!(falhas(&laudo, "PDF"), ["o PDF exige senha: páginas, metadados e anexos não foram lidos"]);
    assert!(pdf(&laudo, "Título").is_empty() && pdf(&laudo, "Páginas").is_empty());
}

#[test]
fn bomba_de_compactacao_nao_e_expandida() {
    let (mut doc, _) = documento(1);
    let mut conteudo = b"99 0 ".to_vec();
    conteudo.resize(20 * 1024 * 1024, b' ');
    // O `lopdf` não grava fluxos de objetos: o tipo é trocado depois, com o mesmo tamanho.
    let mut bomba = Stream::new(dictionary! { "Type" => "ObjStX", "N" => 1, "First" => 5 }, conteudo);
    bomba.compress().unwrap();
    doc.add_object(bomba);
    let mut arquivo = bytes(doc);
    let posicao = arquivo.windows(6).position(|j| j == b"ObjStX").unwrap();
    arquivo[posicao..posicao + 6].copy_from_slice(b"ObjStm");
    assert!(arquivo.len() < 100 * 1024);

    let laudo = laudo_de("bomba.pdf", &arquivo);
    assert_eq!(falhas(&laudo, "PDF"), ["parte do PDF não foi lida: um bloco de objetos, depois de descompactado, passa do limite"]);
    assert_eq!(pdf(&laudo, "Páginas"), ["1"]);
}

#[test]
fn pdf_corrompido_gera_falha_e_mantem_o_resto() {
    let laudo = laudo_de("quebrado.pdf", b"%PDF-1.6\nisto nao e um documento");
    assert_eq!(pdf(&laudo, "Versão do PDF"), ["1.6"]);
    assert_eq!(falhas(&laudo, "PDF").len(), 1);
    assert!(falhas(&laudo, "PDF")[0].starts_with("a estrutura do PDF não pôde ser lida"), "{:?}", laudo.falhas);
    assert!(laudo.secoes.len() >= 3);
}

#[test]
fn pdf_so_se_aplica_a_pdf() {
    let laudo = laudo_de("nota.pdf", b"apenas texto");
    assert!(metadados(&laudo, "PDF").is_empty() && falhas(&laudo, "PDF").is_empty());
}

#[test]
fn xmp_com_filtro_crypt_de_identidade_e_lido() {
    let (mut doc, catalogo) = documento(1);
    let xmp = doc.add_object(Stream::new(dictionary! { "Type" => "Metadata", "Filter" => "Crypt" }, XMP.into()));
    doc.get_dictionary_mut(catalogo).unwrap().set("Metadata", xmp);
    let laudo = laudo_de("cripto.pdf", &bytes(doc));
    assert!(falhas(&laudo, "PDF").is_empty(), "{:?}", laudo.falhas);
    assert_eq!(pdf(&laudo, "ID do documento"), ["uuid:1234"]);
}

#[test]
fn o_que_o_exiftool_repete_fica_so_no_json() {
    let (mut doc, _) = documento(1);
    info(&mut doc);
    let laudo = laudo_de("prova.pdf", &bytes(doc));
    if !falhas(&laudo, "ExifTool").is_empty() {
        eprintln!("AVISO: ExifTool não instalado; teste de repetição PULADO.");
        return;
    }
    // Tudo o que o ExifTool leu aqui o leitor de PDF já mostrou igual.
    assert!(metadados(&laudo, "ExifTool").is_empty(), "{:?}", metadados(&laudo, "ExifTool"));
    assert!(laudo.campos_brutos.iter().any(|c| c.grupo == "ExifTool, repetido" && c.valor == "João & Maria"));
}

#[test]
fn credenciais_c2pa_quebradas_no_pdf_sao_falha() {
    let (mut doc, catalogo) = documento(1);
    let arquivo = doc.add_object(Stream::new(dictionary! { "Type" => "EmbeddedFile" }, b"manifesto".to_vec()));
    let anexo = doc.add_object(dictionary! {
        "Type" => "Filespec", "F" => text_string("credenciais.c2pa"), "AFRelationship" => "C2PA_Manifest",
        "EF" => dictionary! { "F" => arquivo },
    });
    doc.get_dictionary_mut(catalogo).unwrap().set("AF", vec![anexo.into()]);
    let laudo = laudo_de("credenciais.pdf", &bytes(doc));
    assert_eq!(pdf(&laudo, "Credenciais de conteúdo (C2PA)"), ["Presentes"]);
    assert!(falhas(&laudo, "PDF").is_empty(), "{:?}", laudo.falhas);
    let quebradas = "o arquivo tem sinais de credenciais C2PA, mas elas estão quebradas e não puderam ser conferidas";
    assert_eq!(falhas(&laudo, "C2PA"), [quebradas]);
    // Rotulado como manifesto sem o ser, continua sendo um anexo como outro.
    assert!(alertas(&laudo).contains(&"O PDF traz arquivos anexados"), "{:?}", laudo.alertas);
}

#[test]
fn datas_que_se_contradizem_num_pdf() {
    let (mut doc, _) = documento(1);
    let info = doc.add_object(dictionary! {
        "CreationDate" => text_string("D:20240305140709-03'00'"),
        "ModDate" => text_string("D:20240101080000-03'00'"),
    });
    doc.trailer.set("Info", info);
    let laudo = laudo_de("datas.pdf", &bytes(doc));
    let regras: Vec<_> = laudo.contradicoes.iter().map(|c| &*c.regra).collect();
    assert_eq!(regras, ["modificado_antes_de_criado"]);
}

/// Uma página com as linhas pedidas, e o identificador do fluxo de conteúdo.
fn com_texto(linhas: &[&str], autor: &str) -> (Vec<u8>, ObjectId) {
    let (mut doc, _) = documento(1);
    let fonte =
        doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding" });
    let conteudo = doc.add_object(Stream::new(dictionary! {}, pagina(linhas)));
    let (_, id) = doc.get_pages().pop_first().unwrap();
    let pagina = doc.get_dictionary_mut(id).unwrap();
    pagina.set("Contents", conteudo);
    pagina.set("Resources", dictionary! { "Font" => dictionary! { "F1" => fonte } });
    let info = doc.add_object(dictionary! { "Author" => text_string(autor) });
    doc.trailer.set("Info", info);
    (bytes(doc), conteudo)
}

fn pagina(linhas: &[&str]) -> Vec<u8> {
    let mut texto = String::from("BT /F1 12 Tf 50 700 Td ");
    for linha in linhas {
        texto.push_str(&format!("({linha}) Tj 0 -20 Td "));
    }
    texto.push_str("ET");
    texto.into_bytes()
}

/// Acrescenta ao fim uma gravação que troca o texto e o autor.
fn salvar_por_cima(original: Vec<u8>, conteudo: ObjectId, linhas: &[&str], autor: &str) -> Vec<u8> {
    let anterior = Document::load_mem(&original).unwrap();
    let mut incremental = IncrementalDocument::create_from(original, anterior);
    let novo = &mut incremental.new_document;
    novo.objects.insert(conteudo, Stream::new(dictionary! {}, pagina(linhas)).into());
    let info = novo.add_object(dictionary! { "Author" => text_string(autor) });
    novo.trailer.set("Info", info);
    let mut saida = Vec::new();
    incremental.save_to(&mut saida).unwrap();
    saida
}

fn versao(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "Versões do PDF", campo)
}

#[test]
fn recupera_o_texto_e_o_autor_de_antes() {
    let (original, conteudo) = com_texto(&["Prova de historia", "Gabarito: A"], "Ana");
    let segunda = salvar_por_cima(original, conteudo, &["Prova de historia", "Gabarito: B"], "Beto");
    let terceira = salvar_por_cima(segunda, conteudo, &["Prova de historia"], "Beto");
    let laudo = laudo_de("editado.pdf", &terceira);

    assert!(falhas(&laudo, "versões do PDF").is_empty(), "{:?}", laudo.falhas);
    assert_eq!(versao(&laudo, "Versões recuperadas"), ["3"]);
    assert_eq!(versao(&laudo, "Versão 1 → 2: Texto que saiu"), ["Gabarito: A"]);
    assert_eq!(versao(&laudo, "Versão 1 → 2: Texto que entrou"), ["Gabarito: B"]);
    assert_eq!(versao(&laudo, "Versão 2 → 3: Texto que saiu"), ["Gabarito: B"]);
    assert_eq!(versao(&laudo, "Versão 1 → 2: Autor"), [r#"de "Ana" para "Beto""#]);
    assert!(versao(&laudo, "Versão 1 → 2: Data de modificação").is_empty());
    assert_eq!(versao(&laudo, "Versão 1 → 2: Resumo"), ["1 linha saiu, 1 linha entrou, 1 dado declarado mudou, páginas: 1 → 1"]);
    // Primeiro os resumos, depois o que saiu, o mais recente antes.
    let ordem: Vec<_> = metadados(&laudo, "Versões do PDF").iter().map(|d| &*d.campo).collect();
    assert_eq!(
        ordem,
        [
            "Versões recuperadas",
            "Versão 2 → 3: Resumo",
            "Versão 1 → 2: Resumo",
            "Versão 2 → 3: Texto que saiu",
            "Versão 1 → 2: Texto que saiu",
            "Versão 1 → 2: Texto que entrou",
            "Versão 1 → 2: Autor",
        ]
    );
    // Um alerta só: o de "gravado mais de uma vez" diria o mesmo com menos.
    assert_eq!(alertas(&laudo), ["Há texto retirado que continua dentro do PDF"]);
    let fora = laudo.para_fora().para_json().unwrap();
    assert!(!fora.contains("Gabarito") && !fora.contains("Ana"), "{fora}");
    assert!(fora.contains("1 linha saiu"));
}

#[test]
fn pdf_de_uma_gravacao_so_nao_tem_versoes() {
    let (arquivo, _) = com_texto(&["Uma linha"], "Ana");
    let laudo = laudo_de("novo.pdf", &arquivo);
    assert!(metadados(&laudo, "Versões do PDF").is_empty() && falhas(&laudo, "versões do PDF").is_empty());
    let situacao = laudo.cobertura.iter().find(|c| c.analisador == "versões do PDF").unwrap().situacao;
    assert_eq!(situacao, nucleo::Situacao::NaoSeAplica);
}
