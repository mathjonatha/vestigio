//! O formato do banco, um passo por versão. Um passo publicado não muda mais: o que
//! faltar vai num passo novo, no fim da lista.

use rusqlite::{Connection, TransactionBehavior};

use crate::Erro;

/// Marca no cabeçalho do SQLite que o banco é deste app ("ANAQ").
const MARCA: i64 = 0x414E_4151;

pub(crate) const MIGRACOES: &[&str] = &[
    // 1: casos, arquivos e laudos.
    "CREATE TABLE casos (
        id INTEGER PRIMARY KEY,
        nome TEXT NOT NULL,
        criado_em TEXT NOT NULL
    );
    CREATE TABLE arquivos (
        id INTEGER PRIMARY KEY,
        caso INTEGER NOT NULL REFERENCES casos(id) ON DELETE CASCADE,
        caminho TEXT NOT NULL,
        UNIQUE (caso, caminho)
    );
    CREATE TABLE laudos (
        id INTEGER PRIMARY KEY,
        arquivo INTEGER NOT NULL REFERENCES arquivos(id) ON DELETE CASCADE,
        analisado_em TEXT NOT NULL,
        json TEXT NOT NULL
    );
    CREATE INDEX laudos_do_arquivo ON laudos (arquivo, id);",
    // 2: anotações e o que o app lembra entre uma abertura e outra.
    "ALTER TABLE casos ADD COLUMN anotacoes TEXT NOT NULL DEFAULT '';
    CREATE TABLE lembrancas (chave TEXT PRIMARY KEY, valor TEXT NOT NULL);",
];

/// Confere se o banco é nosso e de que versão é, sem escrever nada.
pub(crate) fn conferir(conexao: &Connection) -> Result<usize, Erro> {
    let versao: i64 = conexao.query_row("PRAGMA user_version", [], |l| l.get(0))?;
    let marca: i64 = conexao.query_row("PRAGMA application_id", [], |l| l.get(0))?;
    let tabelas: i64 = conexao.query_row("SELECT count(*) FROM sqlite_master", [], |l| l.get(0))?;
    let novo = versao == 0 && marca == 0 && tabelas == 0;
    if !novo && marca != MARCA {
        return Err(Erro::Corrompido);
    }
    let versao = usize::try_from(versao).map_err(|_| Erro::Corrompido)?;
    if versao > MIGRACOES.len() {
        return Err(Erro::VersaoNova);
    }
    if !novo {
        let estado: String = conexao.query_row("PRAGMA quick_check(1)", [], |l| l.get(0))?;
        if estado != "ok" {
            return Err(Erro::Corrompido);
        }
    }
    Ok(versao)
}

/// Leva o banco até `ate` passos, todos numa transação: ou vai tudo, ou nada.
pub(crate) fn migrar(conexao: &mut Connection, ate: usize) -> Result<(), Erro> {
    let transacao = conexao.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Outra janela pode ter migrado enquanto esta esperava a vez.
    let versao = conferir(&transacao)?;
    if versao >= ate {
        return Ok(());
    }
    for passo in &MIGRACOES[versao..ate] {
        transacao.execute_batch(passo)?;
    }
    transacao.execute_batch(&format!("PRAGMA application_id = {MARCA}; PRAGMA user_version = {ate};"))?;
    transacao.commit()?;
    Ok(())
}
