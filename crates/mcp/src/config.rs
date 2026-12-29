//! O que o usuário permitiu. É lido do disco a cada chamada: mudar na tela vale na hora.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::arquivo;

/// Aponta outra pasta de configuração. Os testes usam para nunca tocar a real.
pub const VARIAVEL_PASTA: &str = "VESTIGIO_CONFIG";
pub(crate) const NOME_DA_PASTA: &str = "Vestigio";
/// A pasta de quando o app ainda não tinha nome.
const PASTA_ANTIGA: &str = "Analisador de arquivos";

/// Sem nada aqui, nada é permitido.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Pastas cujos arquivos a IA pode mandar analisar, já no caminho real.
    pub pastas: Vec<PathBuf>,
    /// Identificadores dos programas de IA que o usuário conectou.
    pub clientes: Vec<String>,
    /// Onde a IA pode gravar laudos exportados. Sem ela, não grava.
    pub laudos: Option<PathBuf>,
}

/// As preferências do app. Ficam à parte das permissões.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    /// "claro", "escuro" ou vazio para o do Windows.
    pub tema: String,
    /// O `ExifTool.exe` que o usuário apontou. `None`: o app procura nos lugares conhecidos.
    pub exiftool: Option<PathBuf>,
    /// O usuário desligou a atualização automática.
    pub nao_atualizar: bool,
}

/// A pasta do app em `appdata`. A de antes do nome é renomeada, com os casos dentro; se não
/// puder ser (outro programa a segura), continua valendo até poder.
fn pasta_em(appdata: &Path) -> PathBuf {
    let (nova, antiga) = (appdata.join(NOME_DA_PASTA), appdata.join(PASTA_ANTIGA));
    if !nova.exists() && antiga.is_dir() && std::fs::rename(&antiga, &nova).is_err() {
        return antiga;
    }
    nova
}

/// A pasta do app onde ficam a configuração, o registro e as cópias de segurança.
#[derive(Clone, Debug)]
pub struct Armazem {
    pasta: PathBuf,
}

impl Armazem {
    pub fn em(pasta: impl Into<PathBuf>) -> Self {
        Self { pasta: pasta.into() }
    }

    /// A pasta de [`VARIAVEL_PASTA`] ou `%APPDATA%\Vestigio`.
    pub fn do_sistema() -> io::Result<Self> {
        if let Some(pasta) = std::env::var_os(VARIAVEL_PASTA).filter(|p| !p.is_empty()) {
            return Ok(Self::em(pasta));
        }
        let appdata = std::env::var_os("APPDATA").ok_or_else(|| io::Error::other("a variável APPDATA não existe"))?;
        Ok(Self::em(pasta_em(Path::new(&appdata))))
    }

    pub fn pasta(&self) -> &Path {
        &self.pasta
    }

    /// Ausente ou ilegível vale o padrão: nenhuma preferência dá permissão a nada.
    pub fn ajustes(&self) -> Ajustes {
        let lidos = arquivo::ler(&self.pasta.join("ajustes.json")).ok().flatten();
        lidos.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn gravar_ajustes(&self, ajustes: &Ajustes) -> io::Result<()> {
        let json = serde_json::to_vec_pretty(ajustes).map_err(io::Error::other)?;
        arquivo::gravar(&self.pasta.join("ajustes.json"), &json)
    }

    fn arquivo(&self) -> PathBuf {
        self.pasta.join("mcp.json")
    }

    /// Arquivo ausente é configuração vazia. Arquivo que não se entende é erro, e quem
    /// decide permissão trata o erro como tudo negado.
    pub fn ler(&self) -> io::Result<Config> {
        match arquivo::ler(&self.arquivo())? {
            Some(bytes) => {
                // O Bloco de Notas pode pôr um BOM no começo.
                let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
                // O serde aceitaria uma lista no lugar do objeto; aqui só vale objeto.
                let objeto: serde_json::Map<_, _> = serde_json::from_slice(bytes).map_err(io::Error::other)?;
                serde_json::from_value(objeto.into()).map_err(io::Error::other)
            }
            None => Ok(Config::default()),
        }
    }

    pub fn gravar(&self, config: &Config) -> io::Result<()> {
        let json = serde_json::to_vec_pretty(config).map_err(io::Error::other)?;
        arquivo::gravar(&self.arquivo(), &json)
    }

    /// Lê, muda e grava. Uma configuração que não se entende é posta de lado, não misturada.
    pub fn mudar(&self, mudanca: impl FnOnce(&mut Config)) -> io::Result<()> {
        let mut config = match self.ler() {
            Ok(config) => config,
            Err(_) => {
                std::fs::rename(self.arquivo(), self.pasta.join("mcp.corrompido.json"))?;
                Config::default()
            }
        };
        mudanca(&mut config);
        self.gravar(&config)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_pasta_de_antes_do_nome_vem_junto() {
        let appdata = tempfile::tempdir().unwrap();
        assert_eq!(pasta_em(appdata.path()), appdata.path().join("Vestigio"));
        let antiga = appdata.path().join(PASTA_ANTIGA);
        std::fs::create_dir(&antiga).unwrap();
        std::fs::write(antiga.join("casos.db"), "meus casos").unwrap();
        let nova = pasta_em(appdata.path());
        assert_eq!(std::fs::read_to_string(nova.join("casos.db")).unwrap(), "meus casos");
        assert!(!antiga.exists());
        // Com as duas, vale a nova, e nada é apagado.
        std::fs::create_dir(&antiga).unwrap();
        assert_eq!((pasta_em(appdata.path()), antiga.exists()), (nova, true));
    }

    #[test]
    fn sem_arquivo_nada_e_permitido() {
        let pasta = tempfile::tempdir().unwrap();
        assert_eq!(Armazem::em(pasta.path()).ler().unwrap(), Config::default());
    }

    #[test]
    fn arquivo_corrompido_e_erro_e_e_posto_de_lado_na_mudanca() {
        let pasta = tempfile::tempdir().unwrap();
        let armazem = Armazem::em(pasta.path());
        for ruim in ["{\"clientes\":[\"codex\"]", "[]", "{\"clientes\":\"codex\"}", "{\"outra\":1}", ""] {
            std::fs::write(armazem.arquivo(), ruim).unwrap();
            assert!(armazem.ler().is_err(), "{ruim}");
        }
        std::fs::write(armazem.arquivo(), "\u{feff}{\"clientes\":[\"cursor\"]}").unwrap();
        assert_eq!(armazem.ler().unwrap().clientes, ["cursor"]);
        std::fs::write(armazem.arquivo(), "lixo").unwrap();
        armazem.mudar(|c| c.clientes.push("codex".into())).unwrap();
        assert_eq!(armazem.ler().unwrap().clientes, ["codex"]);
        assert!(pasta.path().join("mcp.corrompido.json").exists());
    }
}
