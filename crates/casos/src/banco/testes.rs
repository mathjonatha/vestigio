use super::*;
use crate::migracoes::{MIGRACOES, migrar};

fn laudo(pasta: &Path, nome: &str, conteudo: &[u8]) -> Laudo {
    let arquivo = pasta.join(nome);
    std::fs::write(&arquivo, conteudo).unwrap();
    nucleo::analisar(&arquivo).unwrap()
}

#[test]
fn o_caso_volta_depois_de_fechar() {
    let pasta = tempfile::tempdir().unwrap();
    let primeiro = laudo(pasta.path(), "ata.txt", b"um");
    let id = {
        let mut banco = Banco::abrir(pasta.path()).unwrap();
        let id = banco.criar("Vazamento de março").unwrap();
        banco.guardar(id, &primeiro).unwrap();
        banco.guardar(id, &primeiro).unwrap();
        banco.anotar(id, "ligar para a gráfica").unwrap();
        banco.lembrar_caso(Some(id)).unwrap();
        id
    };

    let mut banco = Banco::abrir(pasta.path()).unwrap();
    assert_eq!(banco.caso_aberto().unwrap(), Some(id));
    let casos = banco.casos().unwrap();
    assert_eq!((casos[0].nome.as_str(), casos[0].arquivos), ("Vazamento de março", 1));
    let salvo = banco.arquivos(id).unwrap().remove(0);
    assert_eq!(salvo.laudo.unwrap(), primeiro);
    assert_eq!(banco.anotacoes(id).unwrap(), "ligar para a gráfica");

    // Um laudo novo do mesmo arquivo passa a valer; o arquivo continua um só.
    let segundo = laudo(pasta.path(), "ata.txt", b"dois");
    banco.guardar(id, &segundo).unwrap();
    assert_eq!(banco.arquivos(id).unwrap().len(), 1);
    assert_eq!(banco.arquivo(id, &segundo.caminho).unwrap().unwrap().laudo.unwrap(), segundo);

    banco.retirar(id, &segundo.caminho).unwrap();
    assert!(banco.arquivos(id).unwrap().is_empty());
    banco.excluir(id).unwrap();
    assert!(banco.casos().unwrap().is_empty());
    assert!(matches!(banco.guardar(id, &segundo), Err(Erro::SemCaso)));
    assert!(pasta.path().join("ata.txt").exists(), "o arquivo analisado não é tocado");
}

#[test]
fn um_banco_da_versao_1_sobe_sem_perder_nada() {
    let pasta = tempfile::tempdir().unwrap();
    {
        let mut conexao = Connection::open(pasta.path().join(NOME_DO_BANCO)).unwrap();
        migrar(&mut conexao, 1).unwrap();
        conexao.execute_batch("INSERT INTO casos (nome, criado_em) VALUES ('antigo', '01/01/2026');").unwrap();
    }
    // Quem só lê não atualiza.
    assert!(Banco::abrir_para_ler(pasta.path()).unwrap().is_none());

    let banco = Banco::abrir(pasta.path()).unwrap();
    let casos = banco.casos().unwrap();
    assert_eq!(casos[0].nome, "antigo");
    assert_eq!(banco.anotacoes(casos[0].id).unwrap(), "");
    let versao: i64 = banco.conexao.query_row("PRAGMA user_version", [], |l| l.get(0)).unwrap();
    assert_eq!(versao as usize, MIGRACOES.len());
}

#[test]
fn versao_mais_nova_e_banco_alheio_ficam_como_estavam() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join(NOME_DO_BANCO);
    drop(Banco::abrir(pasta.path()).unwrap());
    Connection::open(&arquivo).unwrap().execute_batch("PRAGMA user_version = 99; PRAGMA journal_mode = DELETE;").unwrap();
    let antes = std::fs::read(&arquivo).unwrap();
    assert!(matches!(Banco::abrir(pasta.path()), Err(Erro::VersaoNova)));
    assert!(matches!(Banco::abrir_para_ler(pasta.path()), Err(Erro::VersaoNova)));
    assert_eq!(std::fs::read(&arquivo).unwrap(), antes);

    let outra = tempfile::tempdir().unwrap();
    let arquivo = outra.path().join(NOME_DO_BANCO);
    Connection::open(&arquivo).unwrap().execute_batch("CREATE TABLE de_outro_programa (x);").unwrap();
    let antes = std::fs::read(&arquivo).unwrap();
    assert!(matches!(Banco::abrir(outra.path()), Err(Erro::Corrompido)));
    assert_eq!(std::fs::read(&arquivo).unwrap(), antes);
}

#[test]
fn banco_corrompido_da_mensagem_e_nao_e_apagado() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join(NOME_DO_BANCO);
    let lixo = b"isto nao e um banco de dados ".repeat(200);
    std::fs::write(&arquivo, &lixo).unwrap();
    let erro = Banco::abrir(pasta.path()).err().expect("não pode abrir");
    assert!(matches!(erro, Erro::Corrompido), "{erro}");
    assert_eq!(std::fs::read(&arquivo).unwrap(), lixo);

    // Um banco nosso com páginas estragadas.
    std::fs::remove_file(&arquivo).unwrap();
    let mut banco = Banco::abrir(pasta.path()).unwrap();
    let id = banco.criar("c").unwrap();
    for i in 0..30 {
        banco.guardar(id, &laudo(pasta.path(), &format!("{i}.txt"), b"x")).unwrap();
    }
    banco.conexao.query_row("PRAGMA journal_mode = DELETE", [], |_| Ok(())).unwrap();
    drop(banco);
    let mut bytes = std::fs::read(&arquivo).unwrap();
    for byte in bytes.iter_mut().skip(4096).take(8192) {
        *byte = 0xAA;
    }
    std::fs::write(&arquivo, &bytes).unwrap();
    assert!(Banco::abrir(pasta.path()).is_err());
    assert_eq!(std::fs::read(&arquivo).unwrap(), bytes);
}

#[test]
fn duas_janelas_no_mesmo_banco() {
    let pasta = tempfile::tempdir().unwrap();
    let mut uma = Banco::abrir(pasta.path()).unwrap();
    let mut outra = Banco::abrir(pasta.path()).unwrap();
    let id = uma.criar("junto").unwrap();
    let laudos: Vec<Laudo> = (0..40).map(|i| laudo(pasta.path(), &format!("{i}.txt"), b"x")).collect();
    std::thread::scope(|escopo| {
        let (a, b) = laudos.split_at(20);
        escopo.spawn(|| a.iter().for_each(|l| uma.guardar(id, l).unwrap()));
        escopo.spawn(|| b.iter().for_each(|l| outra.guardar(id, l).unwrap()));
    });
    assert_eq!(uma.arquivos(id).unwrap().len(), 40);
    // Com o banco preso por mais tempo que a espera, o erro diz o que houve.
    let preso = outra.conexao.transaction_with_behavior(TransactionBehavior::Immediate).unwrap();
    assert!(matches!(uma.guardar(id, &laudo(pasta.path(), "novo.txt", b"y")), Err(Erro::Ocupado)));
    drop(preso);
}

/// Um laudo guardado pelo formato 3, de antes dos arquivos de dentro, continua abrindo.
#[test]
fn laudo_de_formato_antigo_continua_abrindo() {
    let pasta = tempfile::tempdir().unwrap();
    let mut banco = Banco::abrir(pasta.path()).unwrap();
    let id = banco.criar("antigo").unwrap();
    let atual = laudo(pasta.path(), "ata.txt", b"um");
    banco.guardar(id, &atual).unwrap();
    // O mesmo laudo como o formato 3 o gravava: sem os campos que vieram depois.
    let mut json: String = banco.conexao.query_row("SELECT json FROM laudos", [], |l| l.get(0)).unwrap();
    let regras = format!("\"regras_de_saida\": {},", nucleo::REGRAS_DE_SAIDA);
    for (de, para) in [("\"versao_formato\": 4", "\"versao_formato\": 3"), (regras.as_str(), "")] {
        assert!(json.contains(de), "{de}");
        json = json.replace(de, para);
    }
    assert!(!json.contains("\"filhos\""));
    banco.conexao.execute("UPDATE laudos SET json = ?1", [&json]).unwrap();
    let lido = banco.arquivos(id).unwrap().remove(0).laudo.unwrap();
    assert_eq!((lido.versao_formato, lido.regras_de_saida, lido.filhos.len()), (3, 0, 0));
    assert_eq!(lido.secoes, atual.secoes);
}

#[test]
fn o_que_vem_adulterado_do_banco_nao_passa_cru() {
    let pasta = tempfile::tempdir().unwrap();
    let mut banco = Banco::abrir(pasta.path()).unwrap();
    let id = banco.criar("c").unwrap();
    let l = laudo(pasta.path(), "a.txt", b"um");
    banco.guardar(id, &l).unwrap();
    let ruim = format!("SEGREDO {}", "A".repeat(100_000));
    banco.conexao.execute("UPDATE laudos SET analisado_em = ?1", [&ruim]).unwrap();
    assert_eq!(banco.caminhos(id, 10).unwrap()[0].1, "data ilegível");
    banco.conexao.execute("UPDATE laudos SET json = ?1", [r#"{"nome": {"SEGREDO": 1}}"#]).unwrap();
    let salvo = banco.arquivo(id, &l.caminho).unwrap().unwrap();
    assert!(salvo.analisado_em == "data ilegível" && !salvo.laudo.unwrap_err().contains("SEGREDO"));
    banco.conexao.execute("UPDATE laudos SET json = zeroblob(9000000)", []).unwrap();
    assert!(banco.arquivo(id, &l.caminho).unwrap().unwrap().laudo.unwrap_err().contains("grande demais"));
}
