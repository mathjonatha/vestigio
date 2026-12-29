//! A marca de download do Windows e o histórico dos navegadores. Os bancos são criados
//! aqui: nenhum teste lê o histórico de verdade da máquina.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use nucleo::{Certeza, Consulta, Laudo, PastasDeNavegadores, TipoSecao, analisar, consultar_navegadores};
use rusqlite::{Connection, params};
use tempfile::TempDir;

use crate::comum::{criar, falhas, laudo_de};

fn marcar(caminho: &Path, conteudo: &[u8]) {
    let mut fluxo = OsString::from(caminho);
    fluxo.push(":Zone.Identifier");
    std::fs::write(PathBuf::from(fluxo), conteudo).unwrap();
}

fn origem(laudo: &Laudo) -> Vec<(String, String)> {
    let secao = laudo.secoes.iter().find(|s| s.tipo == TipoSecao::Origem).unwrap();
    secao.dados.iter().map(|d| (d.campo.to_string(), d.valor.to_string())).collect()
}

#[test]
fn marca_de_download() {
    let (_pasta, caminho) = criar("baixado ação.txt", b"abc");
    marcar(
        &caminho,
        b"[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=https://exemplo.invalid/pagina?a=1\r\n\
          HostUrl=https://cdn.exemplo.invalid/a.txt\r\nLastWriterPackageFamilyName=Pacote\r\n",
    );
    let laudo = analisar(&caminho).unwrap();
    assert!(falhas(&laudo, "origem").is_empty(), "{:?}", laudo.falhas);
    let esperado = [
        ("Marca de download (Zone.Identifier)", "Presente. Qualquer programa pode criar ou editar o conteúdo dela"),
        ("Zona de origem", "3 (internet)"),
        ("Página que indicou o endereço", "https://exemplo.invalid/pagina?a=1"),
        ("Endereço de onde veio", "https://cdn.exemplo.invalid/a.txt"),
    ];
    assert_eq!(origem(&laudo), esperado.map(|(c, v)| (c.to_owned(), v.to_owned())));
    assert!(laudo.campos_brutos.iter().any(|c| c.campo == "LastWriterPackageFamilyName" && c.valor == "Pacote"));
    let secao = laudo.secoes.iter().find(|s| s.tipo == TipoSecao::Origem).unwrap();
    assert_eq!(secao.dados[1].certeza, Certeza::Indicio);
    let liberados: Vec<_> = secao.dados.iter().map(|d| d.liberado).collect();
    // Os endereços ficam no app.
    assert_eq!(liberados, [true, true, false, false]);
}

#[test]
fn sem_marca_o_laudo_diz_que_isso_nao_prova_nada() {
    let laudo = laudo_de("local.txt", b"abc");
    let dados = origem(&laudo);
    assert_eq!(dados.len(), 1);
    assert!(dados[0].1.starts_with("Não encontrada. Isso não prova que o arquivo não foi baixado"), "{dados:?}");
}

#[test]
fn marca_gigante_nao_e_lida() {
    let (_pasta, caminho) = criar("a.txt", b"abc");
    marcar(&caminho, &vec![b'a'; 200 * 1024]);
    let laudo = analisar(&caminho).unwrap();
    assert_eq!(falhas(&laudo, "origem"), ["a marca de download é grande demais para ser verdadeira e não foi lida"]);
}

const URL_PEDIDA: &str = "https://exemplo.invalid/baixar";
const URL_FINAL: &str = "https://cdn.exemplo.invalid/prova.pdf";

/// `inicio` e `fim`: 05/03/2024 14:07:09 e 14:07:10 UTC, em microssegundos desde 1601.
fn chromium(banco: &Path, downloads: &[(&str, i64)]) -> Connection {
    std::fs::create_dir_all(banco.parent().unwrap()).unwrap();
    let conexao = Connection::open(banco).unwrap();
    conexao
        .execute_batch(
            "CREATE TABLE downloads (id INTEGER PRIMARY KEY, target_path TEXT, total_bytes INTEGER,
                 start_time INTEGER, end_time INTEGER, tab_url TEXT, referrer TEXT);
             CREATE TABLE downloads_url_chains (id INTEGER, chain_index INTEGER, url TEXT);",
        )
        .unwrap();
    for (i, (destino, tamanho)) in downloads.iter().enumerate() {
        let id = i as i64 + 1;
        conexao
            .execute(
                "INSERT INTO downloads VALUES (?1, ?2, ?3, 13354121229000000, 13354121230000000,
                     'https://exemplo.invalid/pagina', '')",
                params![id, destino, tamanho],
            )
            .unwrap();
        for (n, url) in [URL_PEDIDA, URL_FINAL].iter().enumerate() {
            conexao.execute("INSERT INTO downloads_url_chains VALUES (?1, ?2, ?3)", params![id, n as i64, url]).unwrap();
        }
    }
    conexao
}

fn valores(consulta: &Consulta, campo: &str) -> Vec<String> {
    consulta.dados.iter().filter(|d| d.campo == campo).map(|d| d.valor.to_string()).collect()
}

/// Arquivo de 3 bytes e uma pasta "User Data" vazia.
fn cenario() -> (TempDir, PathBuf, PathBuf, PastasDeNavegadores) {
    let (pasta, arquivo) = criar("Prova Ação.pdf", b"abc");
    let dados = pasta.path().join("User Data");
    let pastas = PastasDeNavegadores { chromium: vec![("Chrome", dados.clone())], firefox: Vec::new() };
    (pasta, arquivo, dados, pastas)
}

#[test]
fn chrome_casa_por_caminho_e_por_nome_e_tamanho() {
    let (_pasta, arquivo, dados, pastas) = cenario();
    let mesmo = arquivo.to_string_lossy().to_uppercase();
    chromium(
        &dados.join("Default").join("History"),
        &[(&mesmo, 999), (r"D:\outra\prova ação.pdf", 3), (r"D:\outra\prova ação.pdf", 4), (r"D:\outra\diferente.pdf", 3)],
    );
    let consulta = consultar_navegadores(&pastas, &arquivo);

    assert!(consulta.falhas.is_empty(), "{:?}", consulta.falhas);
    assert_eq!(valores(&consulta, "Consulta aos navegadores"), ["Feita em Chrome (1 histórico(s)): 2 download(s) correspondente(s)"]);
    assert_eq!(valores(&consulta, "Download 1: correspondência"), ["Mesmo caminho (correspondência forte)"]);
    assert!(valores(&consulta, "Download 2: correspondência")[0].contains("fraca"));
    assert!(valores(&consulta, "Download 3: correspondência").is_empty());
    assert_eq!(valores(&consulta, "Download 1: baixado de"), [URL_FINAL]);
    assert_eq!(valores(&consulta, "Download 1: endereço pedido antes do redirecionamento"), [URL_PEDIDA]);
    assert_eq!(valores(&consulta, "Download 1: página de origem"), ["https://exemplo.invalid/pagina"]);
    let inicio = &valores(&consulta, "Download 1: início")[0];
    let esperado = jiff::Timestamp::from_second(1_709_647_629).unwrap().to_zoned(jiff::tz::TimeZone::system());
    assert!(inicio.starts_with(&esperado.strftime("%d/%m/%Y %H:%M:%S").to_string()), "{inicio}");
    // O que não casa não aparece em lugar nenhum do resultado.
    assert!(!format!("{consulta:?}").contains("diferente.pdf"));

    let mut laudo = analisar(&arquivo).unwrap();
    consulta.acrescentar_a(&mut laudo);
    let secoes: Vec<_> = laudo.secoes.iter().filter(|s| s.tipo == TipoSecao::Origem).collect();
    assert_eq!(secoes.len(), 1);
    assert!(secoes[0].dados.len() > 8);
}

#[test]
fn le_o_diario_wal_sem_tocar_no_banco_original() {
    let (_pasta, arquivo, dados, pastas) = cenario();
    let banco = dados.join("Profile 1").join("History");
    // O navegador aberto: o que ele gravou ainda está só no diário.
    std::fs::create_dir_all(banco.parent().unwrap()).unwrap();
    let preparo = Connection::open(&banco).unwrap();
    preparo.pragma_update(None, "journal_mode", "wal").unwrap();
    preparo.pragma_update(None, "wal_autocheckpoint", 0).unwrap();
    drop(preparo);
    let aberto = chromium(&banco, &[(&arquivo.to_string_lossy(), 3)]);
    aberto.pragma_update(None, "wal_autocheckpoint", 0).unwrap();
    assert!(banco.with_file_name("History-wal").metadata().unwrap().len() > 0);
    let antes = std::fs::read(&banco).unwrap();

    let consulta = consultar_navegadores(&pastas, &arquivo);
    assert!(consulta.falhas.is_empty(), "{:?}", consulta.falhas);
    assert_eq!(valores(&consulta, "Consulta aos navegadores"), ["Feita em Chrome (1 histórico(s)): 1 download(s) correspondente(s)"]);
    assert_eq!(std::fs::read(&banco).unwrap(), antes);
}

#[test]
fn firefox() {
    let (pasta, arquivo, _, _) = cenario();
    let perfis = pasta.path().join("Profiles");
    let perfil = perfis.join("abc.default");
    std::fs::create_dir_all(&perfil).unwrap();
    let uri = format!(
        "file:///{}",
        arquivo.to_string_lossy().replace('\\', "/").replace(' ', "%20").replace('ç', "%C3%A7").replace('ã', "%C3%A3")
    );
    let conexao = Connection::open(perfil.join("places.sqlite")).unwrap();
    conexao
        .execute_batch(
            "CREATE TABLE moz_places (id INTEGER PRIMARY KEY, url TEXT);
             CREATE TABLE moz_anno_attributes (id INTEGER PRIMARY KEY, name TEXT);
             CREATE TABLE moz_annos (place_id INTEGER, anno_attribute_id INTEGER, content TEXT, dateAdded INTEGER);
             INSERT INTO moz_anno_attributes VALUES (1, 'downloads/destinationFileURI'), (2, 'downloads/metaData');",
        )
        .unwrap();
    conexao.execute("INSERT INTO moz_places VALUES (1, ?1)", [URL_FINAL]).unwrap();
    conexao.execute("INSERT INTO moz_annos VALUES (1, 1, ?1, 1709647629000000)", [&uri]).unwrap();
    conexao.execute(r#"INSERT INTO moz_annos VALUES (1, 2, '{"state":1,"endTime":1709647630000,"fileSize":3}', 0)"#, []).unwrap();
    drop(conexao);

    let pastas = PastasDeNavegadores { chromium: Vec::new(), firefox: vec![perfis] };
    let consulta = consultar_navegadores(&pastas, &arquivo);
    assert!(consulta.falhas.is_empty(), "{:?}", consulta.falhas);
    assert_eq!(valores(&consulta, "Download 1: correspondência"), ["Mesmo caminho (correspondência forte)"]);
    assert_eq!(valores(&consulta, "Download 1: baixado de"), [URL_FINAL]);
    assert_eq!(valores(&consulta, "Download 1: início").len() + valores(&consulta, "Download 1: fim").len(), 2);
}

#[test]
fn banco_ruim_vira_falha_e_nada_encontrado_e_dito() {
    let (_pasta, arquivo, dados, pastas) = cenario();
    let vazio = consultar_navegadores(&pastas, &arquivo);
    assert_eq!(valores(&vazio, "Consulta aos navegadores"), ["Feita: nenhum histórico de navegador foi encontrado neste computador"]);

    std::fs::create_dir_all(dados.join("Default")).unwrap();
    std::fs::write(dados.join("Default").join("History"), b"isto nao e um banco").unwrap();
    // Uma visão no lugar da tabela poderia rodar sem fim: é recusada.
    let armadilha = chromium(&dados.join("Profile 2").join("History"), &[]);
    armadilha
        .execute_batch(
            "DROP TABLE downloads;
             CREATE VIEW downloads AS WITH RECURSIVE n(id) AS (SELECT 1 UNION ALL SELECT id + 1 FROM n)
                 SELECT id, '' target_path, 0 total_bytes, 0 start_time, 0 end_time, '' tab_url, '' referrer FROM n;",
        )
        .unwrap();
    drop(armadilha);
    chromium(&dados.join("Profile 3").join("History"), &[]);

    let consulta = consultar_navegadores(&pastas, &arquivo);
    let motivos: Vec<_> = consulta.falhas.iter().map(|f| &*f.motivo).collect();
    let ilegivel = "o histórico não pôde ser lido: a base de dados do navegador está incompleta ou tem outro formato";
    assert_eq!(motivos, [ilegivel, ilegivel]);
    let onde: Vec<_> = consulta.falhas.iter().filter_map(|f| f.detalhe.as_deref()).collect();
    assert_eq!(onde, ["Chrome (perfil Default)", "Chrome (perfil Profile 2)"]);
    let resultado = &valores(&consulta, "Consulta aos navegadores")[0];
    assert!(resultado.starts_with("Feita em Chrome (1 histórico(s)): nenhum download correspondente"), "{resultado}");
}
