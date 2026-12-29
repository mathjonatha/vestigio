use std::path::Path;
use std::time::Duration;

use nucleo::Laudo;
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};

use crate::{Erro, migracoes};

pub const NOME_DO_BANCO: &str = "casos.db";

/// Maior laudo que [`Banco::arquivo`] carrega: um banco adulterado não pode encher a memória
/// de quem só lê um laudo de cada vez.
const MAIOR_LAUDO: i64 = 8 * 1024 * 1024;
/// Espera pela outra janela antes de desistir.
const ESPERA: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CasoInfo {
    pub id: i64,
    pub nome: String,
    pub criado_em: String,
    pub arquivos: usize,
}

/// Um arquivo de um caso com o laudo mais novo dele.
#[derive(Debug)]
pub struct ArquivoSalvo {
    pub caminho: String,
    pub analisado_em: String,
    /// `Err` se o laudo guardado não pôde ser lido: o arquivo não some do caso.
    pub laudo: Result<Laudo, String>,
    pub json: String,
}

pub struct Banco {
    conexao: Connection,
}

impl Banco {
    /// Abre o banco de `pasta`, criando-o ou atualizando o formato dele.
    pub fn abrir(pasta: &Path) -> Result<Self, Erro> {
        std::fs::create_dir_all(pasta).map_err(|_| Erro::SemEscrita)?;
        let mut conexao = Connection::open(pasta.join(NOME_DO_BANCO))?;
        preparar(&conexao)?;
        // Primeiro só se lê: um banco recusado fica como estava.
        if migracoes::conferir(&conexao)? < migracoes::MIGRACOES.len() {
            migracoes::migrar(&mut conexao, migracoes::MIGRACOES.len())?;
        }
        // Com WAL, uma janela lê enquanto a outra grava.
        conexao.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        Ok(Self { conexao })
    }

    /// Só para ler, sem criar nem atualizar nada. `None` se ainda não há casos.
    pub fn abrir_para_ler(pasta: &Path) -> Result<Option<Self>, Erro> {
        let arquivo = pasta.join(NOME_DO_BANCO);
        if !arquivo.exists() {
            return Ok(None);
        }
        let conexao = Connection::open_with_flags(arquivo, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        preparar(&conexao)?;
        // Um banco de formato antigo espera o app atualizá-lo.
        match migracoes::conferir(&conexao)? {
            v if v == migracoes::MIGRACOES.len() => Ok(Some(Self { conexao })),
            _ => Ok(None),
        }
    }

    pub fn casos(&self) -> Result<Vec<CasoInfo>, Erro> {
        let mut consulta = self.conexao.prepare(
            "SELECT c.id, c.nome, c.criado_em, count(a.id) FROM casos c LEFT JOIN arquivos a ON a.caso = c.id
             GROUP BY c.id ORDER BY c.id DESC",
        )?;
        let linhas = consulta.query_map([], |l| {
            let arquivos: i64 = l.get(3)?;
            Ok(CasoInfo { id: l.get(0)?, nome: l.get(1)?, criado_em: l.get(2)?, arquivos: arquivos.max(0) as usize })
        })?;
        Ok(linhas.collect::<Result<_, _>>()?)
    }

    pub fn criar(&self, nome: &str) -> Result<i64, Erro> {
        self.conexao.execute("INSERT INTO casos (nome, criado_em) VALUES (?1, ?2)", params![nome, agora()])?;
        Ok(self.conexao.last_insert_rowid())
    }

    pub fn renomear(&self, caso: i64, nome: &str) -> Result<(), Erro> {
        existe(self.conexao.execute("UPDATE casos SET nome = ?2 WHERE id = ?1", params![caso, nome])?)
    }

    /// Apaga o caso, os laudos e as anotações dele. Os arquivos analisados não são tocados.
    pub fn excluir(&self, caso: i64) -> Result<(), Erro> {
        existe(self.conexao.execute("DELETE FROM casos WHERE id = ?1", [caso])?)
    }

    /// Guarda o laudo de um arquivo no caso. Um laudo igual ao último não é repetido.
    pub fn guardar(&mut self, caso: i64, laudo: &Laudo) -> Result<(), Erro> {
        let json = laudo.para_json().map_err(|e| Erro::Outro(e.to_string()))?;
        let transacao = self.conexao.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if transacao.query_row("SELECT 1 FROM casos WHERE id = ?1", [caso], |_| Ok(())).optional()?.is_none() {
            return Err(Erro::SemCaso);
        }
        transacao.execute("INSERT OR IGNORE INTO arquivos (caso, caminho) VALUES (?1, ?2)", params![caso, laudo.caminho])?;
        let arquivo: i64 =
            transacao.query_row("SELECT id FROM arquivos WHERE caso = ?1 AND caminho = ?2", params![caso, laudo.caminho], |l| l.get(0))?;
        let ultimo: Option<String> = transacao
            .query_row("SELECT json FROM laudos WHERE arquivo = ?1 ORDER BY id DESC LIMIT 1", [arquivo], |l| l.get(0))
            .optional()?;
        if ultimo.as_deref() != Some(&json) {
            let valores = params![arquivo, agora(), json];
            transacao.execute("INSERT INTO laudos (arquivo, analisado_em, json) VALUES (?1, ?2, ?3)", valores)?;
        }
        transacao.commit()?;
        Ok(())
    }

    /// Os arquivos do caso, na ordem em que entraram.
    pub fn arquivos(&self, caso: i64) -> Result<Vec<ArquivoSalvo>, Erro> {
        let mut consulta = self.conexao.prepare(
            "SELECT a.caminho, l.analisado_em, l.json FROM arquivos a
             JOIN laudos l ON l.id = (SELECT max(id) FROM laudos WHERE arquivo = a.id)
             WHERE a.caso = ?1 ORDER BY a.id",
        )?;
        let linhas = consulta.query_map([caso], |l| Ok((l.get(0)?, l.get(1)?, l.get::<_, String>(2)?)))?;
        linhas.map(|linha| Ok(salvo(linha?))).collect()
    }

    /// O laudo mais novo de um arquivo do caso.
    pub fn arquivo(&self, caso: i64, caminho: &str) -> Result<Option<ArquivoSalvo>, Erro> {
        let linha = self
            .conexao
            .query_row(
                "SELECT a.caminho, substr(l.analisado_em, 1, 40),
                        CASE WHEN octet_length(l.json) <= ?3 THEN l.json END
                 FROM arquivos a
                 JOIN laudos l ON l.id = (SELECT max(id) FROM laudos WHERE arquivo = a.id)
                 WHERE a.caso = ?1 AND a.caminho = ?2",
                params![caso, caminho, MAIOR_LAUDO],
                |l| Ok((l.get::<_, String>(0)?, l.get::<_, String>(1)?, l.get::<_, Option<String>>(2)?)),
            )
            .optional()?;
        Ok(linha.map(|(caminho, data, json)| match json {
            Some(json) => salvo((caminho, data, json)),
            None => ArquivoSalvo {
                caminho,
                analisado_em: data_conferida(&data),
                laudo: Err("o laudo guardado é grande demais para ser entregue; analise o arquivo de novo".into()),
                json: String::new(),
            },
        }))
    }

    /// Os caminhos do caso e a data do último laudo de cada um, sem ler os laudos.
    /// No máximo `maximo` deles.
    pub fn caminhos(&self, caso: i64, maximo: usize) -> Result<Vec<(String, String)>, Erro> {
        let mut consulta = self.conexao.prepare(
            "SELECT substr(a.caminho, 1, 4000),
                    (SELECT substr(analisado_em, 1, 40) FROM laudos WHERE arquivo = a.id ORDER BY id DESC LIMIT 1)
             FROM arquivos a WHERE a.caso = ?1 ORDER BY a.id LIMIT ?2",
        )?;
        let limite = i64::try_from(maximo).unwrap_or(i64::MAX);
        let linhas = consulta.query_map(params![caso, limite], |l| Ok((l.get(0)?, l.get::<_, Option<String>>(1)?.unwrap_or_default())))?;
        linhas.map(|linha| linha.map(|(c, data): (String, String)| (c, data_conferida(&data))).map_err(Erro::from)).collect()
    }

    /// Tira um arquivo do caso, com os laudos dele. O arquivo no disco não é tocado.
    pub fn retirar(&self, caso: i64, caminho: &str) -> Result<(), Erro> {
        self.conexao.execute("DELETE FROM arquivos WHERE caso = ?1 AND caminho = ?2", params![caso, caminho])?;
        Ok(())
    }

    pub fn anotacoes(&self, caso: i64) -> Result<String, Erro> {
        let linha = self.conexao.query_row("SELECT anotacoes FROM casos WHERE id = ?1", [caso], |l| l.get(0)).optional()?;
        linha.ok_or(Erro::SemCaso)
    }

    pub fn anotar(&self, caso: i64, texto: &str) -> Result<(), Erro> {
        existe(self.conexao.execute("UPDATE casos SET anotacoes = ?2 WHERE id = ?1", params![caso, texto])?)
    }

    /// O caso que estava aberto, para reabrir.
    pub fn caso_aberto(&self) -> Result<Option<i64>, Erro> {
        let valor: Option<String> =
            self.conexao.query_row("SELECT valor FROM lembrancas WHERE chave = 'caso_aberto'", [], |l| l.get(0)).optional()?;
        Ok(valor.and_then(|v| v.parse().ok()))
    }

    pub fn lembrar_caso(&self, caso: Option<i64>) -> Result<(), Erro> {
        match caso {
            Some(id) => self.conexao.execute(
                "INSERT INTO lembrancas (chave, valor) VALUES ('caso_aberto', ?1)
                 ON CONFLICT (chave) DO UPDATE SET valor = excluded.valor",
                [id.to_string()],
            )?,
            None => self.conexao.execute("DELETE FROM lembrancas WHERE chave = 'caso_aberto'", [])?,
        };
        Ok(())
    }
}

fn preparar(conexao: &Connection) -> Result<(), Erro> {
    conexao.busy_timeout(ESPERA)?;
    // O banco é um arquivo que outro programa pode ter trocado.
    conexao.execute_batch("PRAGMA trusted_schema = OFF; PRAGMA foreign_keys = ON;")?;
    Ok(())
}

fn salvo((caminho, analisado_em, json): (String, String, String)) -> ArquivoSalvo {
    let laudo = match Laudo::de_json(&json) {
        Ok(l) if l.versao_formato > nucleo::VERSAO_FORMATO => Err("este laudo foi guardado por uma versão mais nova do app".to_owned()),
        Ok(l) => Ok(l),
        // O erro do leitor repete o valor que não entendeu: fica de fora.
        Err(_) => Err("o laudo guardado não pôde ser lido".to_owned()),
    };
    ArquivoSalvo { caminho, analisado_em: data_conferida(&analisado_em), laudo, json }
}

/// A data do banco, escrita de novo pelo programa. O banco é um arquivo que outro programa
/// pode ter mudado: o que não for uma data não passa.
fn data_conferida(texto: &str) -> String {
    const FORMATO: &str = "%d/%m/%Y %H:%M:%S";
    jiff::civil::DateTime::strptime(FORMATO, texto).map_or_else(|_| "data ilegível".to_owned(), |d| d.strftime(FORMATO).to_string())
}

fn existe(mudadas: usize) -> Result<(), Erro> {
    if mudadas == 0 { Err(Erro::SemCaso) } else { Ok(()) }
}

fn agora() -> String {
    jiff::Zoned::now().strftime("%d/%m/%Y %H:%M:%S").to_string()
}

#[cfg(test)]
mod testes;
