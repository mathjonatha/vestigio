//! Um adaptador por programa de IA: onde ele se configura e como a nossa entrada é
//! posta e tirada. Os caminhos saem de [`Pastas`], para os testes usarem pastas próprias.

mod json;
mod toml;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::arquivo;

/// O nome da nossa entrada em todas as configurações. Só ela é mexida.
pub const CHAVE: &str = "vestigio";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cliente {
    ClaudeCode,
    ClaudeDesktop,
    Codex,
    GeminiCli,
    LmStudio,
    Cursor,
    VsCode,
}

impl Cliente {
    pub const TODOS: [Self; 7] =
        [Self::ClaudeCode, Self::ClaudeDesktop, Self::Codex, Self::GeminiCli, Self::LmStudio, Self::Cursor, Self::VsCode];

    /// O valor de `--cliente`.
    pub fn id(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::ClaudeDesktop => "claude-desktop",
            Self::Codex => "codex",
            Self::GeminiCli => "gemini-cli",
            Self::LmStudio => "lm-studio",
            Self::Cursor => "cursor",
            Self::VsCode => "vscode",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Self::ClaudeCode => "Claude Code",
            Self::ClaudeDesktop => "Claude (desktop)",
            Self::Codex => "Codex",
            Self::GeminiCli => "Gemini CLI",
            Self::LmStudio => "LM Studio",
            Self::Cursor => "Cursor",
            Self::VsCode => "VS Code",
        }
    }

    /// O modelo roda neste computador. Na dúvida, o programa conta como nuvem.
    pub fn local(self) -> bool {
        self == Self::LmStudio
    }
}

/// As pastas do Windows de onde se acham as configurações.
#[derive(Clone, Debug)]
pub struct Pastas {
    pub usuario: PathBuf,
    pub appdata: PathBuf,
    pub localappdata: PathBuf,
    /// `CLAUDE_CONFIG_DIR`, se definida.
    pub claude: Option<PathBuf>,
    /// `CODEX_HOME`, se definida.
    pub codex: Option<PathBuf>,
}

impl Pastas {
    pub fn do_sistema() -> io::Result<Self> {
        let variavel = |nome: &str| std::env::var_os(nome).filter(|v| !v.is_empty()).map(PathBuf::from);
        let obrigatoria = |nome: &str| variavel(nome).ok_or_else(|| io::Error::other(format!("a variável {nome} não existe")));
        Ok(Self {
            usuario: obrigatoria("USERPROFILE")?,
            appdata: obrigatoria("APPDATA")?,
            localappdata: obrigatoria("LOCALAPPDATA")?,
            claude: variavel("CLAUDE_CONFIG_DIR"),
            codex: variavel("CODEX_HOME"),
        })
    }

    /// Um conjunto dentro de `raiz`, para testes e capturas.
    pub fn dentro_de(raiz: &Path) -> Self {
        Self { usuario: raiz.join("usuario"), appdata: raiz.join("appdata"), localappdata: raiz.join("local"), claude: None, codex: None }
    }

    /// As pastas de dados das versões do Claude instaladas pela Microsoft Store.
    pub(crate) fn pacotes_claude(&self) -> Vec<PathBuf> {
        let Ok(entradas) = fs::read_dir(self.localappdata.join("Packages")) else { return Vec::new() };
        let mut pacotes: Vec<PathBuf> =
            entradas.filter_map(Result::ok).filter(|e| e.file_name().to_string_lossy().starts_with("Claude_")).map(|e| e.path()).collect();
        pacotes.sort();
        pacotes
    }

    /// Claude Code: escopo do usuário em `~/.claude.json`, ou dentro de `CLAUDE_CONFIG_DIR`.
    /// <https://code.claude.com/docs/en/mcp>
    fn claude_code(&self) -> PathBuf {
        self.claude.as_ref().unwrap_or(&self.usuario).join(".claude.json")
    }

    fn pasta_codex(&self) -> PathBuf {
        self.codex.clone().unwrap_or_else(|| self.usuario.join(".codex"))
    }
}

/// Onde e como um programa guarda os servidores MCP.
#[derive(Clone, Copy)]
enum Formato {
    /// Objeto `mapa` no JSON. `com_tipo`: a entrada leva `"type": "stdio"`.
    Json { mapa: &'static str, com_tipo: bool },
    /// Tabela `[mcp_servers.<nome>]`.
    Toml,
}

impl Cliente {
    fn formato(self) -> Formato {
        let json = |com_tipo| Formato::Json { mapa: "mcpServers", com_tipo };
        match self {
            Self::ClaudeCode => json(true),
            // <https://modelcontextprotocol.io/docs/develop/connect-local-servers>
            Self::ClaudeDesktop => json(false),
            // <https://learn.chatgpt.com/docs/extend/mcp>
            Self::Codex => Formato::Toml,
            // <https://github.com/google-gemini/gemini-cli/blob/main/docs/tools/mcp-server.md>
            Self::GeminiCli => json(false),
            // <https://lmstudio.ai/docs/app/mcp>: a mesma notação do Cursor.
            Self::LmStudio => json(false),
            // <https://cursor.com/docs/context/mcp>
            Self::Cursor => json(true),
            // <https://code.visualstudio.com/docs/copilot/reference/mcp-configuration>
            Self::VsCode => Formato::Json { mapa: "servers", com_tipo: true },
        }
    }
}

/// O que há no arquivo de configuração sobre nós.
#[derive(Debug, PartialEq, Eq)]
pub enum Entrada {
    Ausente,
    /// O programa que a entrada manda abrir.
    Presente {
        comando: String,
    },
}

/// Situação do arquivo de configuração.
#[derive(Debug)]
pub struct Leitura {
    pub entrada: Entrada,
    /// Por que o app não altera este arquivo, se for o caso.
    pub intocavel: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum Erro {
    /// O arquivo tem comentários ou está inválido e não foi tocado.
    #[error("o arquivo {} não foi alterado porque {motivo}", arquivo.display())]
    Manual { arquivo: PathBuf, motivo: String },
    #[error("não foi possível usar {}: {causa}", arquivo.display())]
    Arquivo { arquivo: PathBuf, causa: io::Error },
}

/// O adaptador de um programa.
pub struct Adaptador<'a> {
    pub cliente: Cliente,
    pub pastas: &'a Pastas,
    /// Onde guardar o que permite desfazer byte a byte.
    pub copias: &'a Path,
}

impl Adaptador<'_> {
    pub fn arquivo(&self) -> PathBuf {
        let p = self.pastas;
        match self.cliente {
            Cliente::ClaudeCode => p.claude_code(),
            // A versão da Store só enxerga a cópia virtualizada de %APPDATA%.
            Cliente::ClaudeDesktop => p
                .pacotes_claude()
                .first()
                .map_or_else(|| p.appdata.clone(), |pacote| pacote.join(r"LocalCache\Roaming"))
                .join(r"Claude\claude_desktop_config.json"),
            Cliente::Codex => p.pasta_codex().join("config.toml"),
            Cliente::GeminiCli => p.usuario.join(r".gemini\settings.json"),
            Cliente::LmStudio => p.usuario.join(r".lmstudio\mcp.json"),
            Cliente::Cursor => p.usuario.join(r".cursor\mcp.json"),
            Cliente::VsCode => p.appdata.join(r"Code\User\mcp.json"),
        }
    }

    pub fn detectar(&self) -> bool {
        let p = self.pastas;
        match self.cliente {
            Cliente::ClaudeCode => p.claude_code().is_file() || p.usuario.join(".claude").is_dir(),
            Cliente::ClaudeDesktop => !p.pacotes_claude().is_empty() || p.appdata.join("Claude").is_dir(),
            Cliente::Codex => p.pasta_codex().is_dir(),
            Cliente::GeminiCli => p.usuario.join(".gemini").is_dir(),
            Cliente::LmStudio => p.usuario.join(".lmstudio").is_dir(),
            Cliente::Cursor => p.usuario.join(".cursor").is_dir(),
            Cliente::VsCode => p.appdata.join(r"Code\User").is_dir(),
        }
    }

    pub fn estado(&self) -> Result<Leitura, Erro> {
        let atual = self.ler()?.unwrap_or_default();
        let lido = match self.cliente.formato() {
            Formato::Json { mapa, .. } => json::ler(&atual, mapa),
            Formato::Toml => toml::ler(&atual),
        };
        Ok(match lido {
            Ok(entrada) => Leitura { entrada, intocavel: None },
            // Com comentários ainda dá para ver se o trecho já foi colado.
            Err(motivo) => {
                let entrada = match self.cliente.formato() {
                    Formato::Json { mapa, .. } => json::ler_com_comentarios(&atual, mapa),
                    Formato::Toml => Entrada::Ausente,
                };
                Leitura { entrada, intocavel: Some(motivo) }
            }
        })
    }

    /// O que colar à mão quando o arquivo não pode ser alterado.
    pub fn trecho(&self, executavel: &str) -> String {
        let argumentos = crate::servidor::argumentos(self.cliente.id());
        match self.cliente.formato() {
            Formato::Json { mapa, com_tipo } => json::trecho(mapa, CHAVE, com_tipo, executavel, &argumentos),
            Formato::Toml => toml::trecho(CHAVE, executavel, &argumentos),
        }
    }

    /// Põe ou atualiza a nossa entrada.
    pub fn conectar(&self, executavel: &str) -> Result<(), Erro> {
        let antes = self.ler()?;
        let texto = antes.as_deref().unwrap_or_default();
        let argumentos = crate::servidor::argumentos(self.cliente.id());
        let novo = match self.cliente.formato() {
            Formato::Json { mapa, com_tipo } => json::por(texto, mapa, CHAVE, com_tipo, executavel, &argumentos),
            Formato::Toml => toml::por(texto, CHAVE, executavel, &argumentos),
        }
        .map_err(|motivo| self.manual(motivo))?;
        if antes.as_deref() == Some(&novo) {
            return Ok(());
        }
        let ja_tinha = !matches!(self.estado()?.entrada, Entrada::Ausente);
        self.guardar(antes.as_deref(), ja_tinha, &novo)?;
        self.trocar(antes.as_deref(), Some(&novo))
    }

    /// Tira a nossa entrada. Se ninguém mais mudou o arquivo desde que conectamos, ele
    /// volta a ser, byte a byte, o que era.
    pub fn desconectar(&self) -> Result<(), Erro> {
        let Some(atual) = self.ler()? else { return self.esquecer() };
        let ((copia_antes, copia_depois), erro) = (self.copias_de(), |causa| self.erro(causa));
        let depois = arquivo::ler(&copia_depois).map_err(erro)?;
        if depois.as_deref() == Some(&atual) {
            let antes = arquivo::ler(&copia_antes).map_err(erro)?;
            self.trocar(Some(&atual), antes.as_deref())?;
        } else if !matches!(self.estado()?.entrada, Entrada::Ausente) {
            let novo = match self.cliente.formato() {
                Formato::Json { mapa, .. } => json::tirar(&atual, mapa, CHAVE),
                Formato::Toml => toml::tirar(&atual, CHAVE),
            }
            .map_err(|motivo| self.manual(motivo))?;
            self.trocar(Some(&atual), Some(&novo))?;
        }
        self.esquecer()
    }

    fn ler(&self) -> Result<Option<Vec<u8>>, Erro> {
        arquivo::ler(&self.arquivo()).map_err(|causa| self.erro(causa))
    }

    /// Cópias: `antes` é o arquivo original (ausente se não existia) e `depois` o que gravamos.
    fn copias_de(&self) -> (PathBuf, PathBuf) {
        let base = |sufixo| self.copias.join(format!("{}.{sufixo}", self.cliente.id()));
        (base("antes"), base("depois"))
    }

    fn guardar(&self, antes: Option<&[u8]>, ja_tinha: bool, novo: &[u8]) -> Result<(), Erro> {
        let (copia_antes, copia_depois) = self.copias_de();
        let erro = |causa| self.erro(causa);
        // Reconectando, a cópia original continua valendo se o arquivo é o que deixamos.
        if ja_tinha && arquivo::ler(&copia_depois).map_err(erro)?.as_deref() != antes {
            return self.esquecer();
        }
        if !ja_tinha {
            match antes {
                Some(bytes) => arquivo::gravar(&copia_antes, bytes).map_err(erro)?,
                None => arquivo::apagar(&copia_antes).map_err(erro)?,
            }
        }
        arquivo::gravar(&copia_depois, novo).map_err(erro)
    }

    fn esquecer(&self) -> Result<(), Erro> {
        let (antes, depois) = self.copias_de();
        arquivo::apagar(&depois).and_then(|()| arquivo::apagar(&antes)).map_err(|causa| self.erro(causa))
    }

    /// Grava `novo` (ou apaga), desde que o arquivo ainda seja o que foi lido.
    fn trocar(&self, lido: Option<&[u8]>, novo: Option<&[u8]>) -> Result<(), Erro> {
        if self.ler()?.as_deref() != lido {
            return Err(self.erro(io::Error::other("outro programa mudou o arquivo agora há pouco; tente de novo")));
        }
        let destino = self.arquivo();
        match novo {
            Some(bytes) => arquivo::gravar(&destino, bytes),
            None => arquivo::apagar(&destino),
        }
        .map_err(|causa| self.erro(causa))
    }

    fn erro(&self, causa: io::Error) -> Erro {
        Erro::Arquivo { arquivo: self.arquivo(), causa }
    }

    fn manual(&self, motivo: String) -> Erro {
        Erro::Manual { arquivo: self.arquivo(), motivo }
    }
}
