//! O que a tela "Conectar IA" faz. A tela só mostra o [`Quadro`] e chama estes métodos.

use std::io;
use std::path::{Path, PathBuf};

use crate::clientes::{Adaptador, Cliente, Entrada as EntradaDoArquivo, Erro, Pastas};
use crate::config::{Armazem, Config, NOME_DA_PASTA};
use crate::registro::{self, Entrada};
use crate::{caminho, conexao, limite};

/// Quantas chamadas do registro a tela recebe.
const RECENTES: usize = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Situacao {
    NaoInstalado,
    Disponivel,
    Conectado,
    ComErro(String),
}

/// Um programa de IA na tela.
#[derive(Clone, Debug)]
pub struct Linha {
    pub cliente: Cliente,
    pub situacao: Situacao,
    pub arquivo: PathBuf,
    /// O usuário o conectou: as ferramentas respondem a ele.
    pub autorizado: bool,
    /// Há permissão ou entrada a desfazer.
    pub pode_desconectar: bool,
    /// Por que o servidor está recusando tudo deste programa.
    pub bloqueio: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Quadro {
    pub clientes: Vec<Linha>,
    pub pastas: Vec<PathBuf>,
    /// Onde a IA pode gravar laudos.
    pub pasta_de_laudos: Option<PathBuf>,
    /// Da mais nova para a mais antiga.
    pub registro: Vec<Entrada>,
    /// A configuração não se entende, e por isso nada é permitido.
    pub config_ilegivel: bool,
    /// Um arquivo do registro ou dos bloqueios que não se consegue gravar: a IA fica sem
    /// resposta enquanto durar.
    pub arquivo_preso: Option<PathBuf>,
}

impl Quadro {
    /// Os programas com modelo na nuvem que podem receber laudos agora.
    pub fn na_nuvem(&self) -> impl Iterator<Item = &'static str> {
        self.clientes.iter().filter(|l| l.autorizado && !l.cliente.local()).map(|l| l.cliente.nome())
    }
}

/// Deu certo, mas falta algo que o usuário precisa fazer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resultado {
    Feito,
    /// O arquivo do programa não foi alterado: falta colar o trecho nele.
    ColarTrecho {
        motivo: String,
        trecho: String,
    },
}

pub struct Central {
    armazem: Armazem,
    pastas: Pastas,
    executavel: PathBuf,
}

impl Central {
    pub fn nova(armazem: Armazem, pastas: Pastas, executavel: impl Into<PathBuf>) -> Self {
        Self { armazem, pastas, executavel: executavel.into() }
    }

    /// Com as pastas reais do Windows e o programa em execução como servidor.
    pub fn do_sistema() -> io::Result<Self> {
        Ok(Self::nova(Armazem::do_sistema()?, Pastas::do_sistema()?, std::env::current_exe()?))
    }

    pub fn quadro(&self) -> Quadro {
        let lida = self.armazem.ler();
        let config_ilegivel = lida.is_err();
        let config = lida.unwrap_or_default();
        Quadro {
            clientes: Cliente::TODOS.into_iter().map(|c| self.linha(c, &config)).collect(),
            pastas: config.pastas,
            pasta_de_laudos: config.laudos,
            registro: self.registro(),
            config_ilegivel,
            arquivo_preso: limite::preso(self.armazem.pasta()),
        }
    }

    fn linha(&self, cliente: Cliente, config: &Config) -> Linha {
        let copias = self.copias();
        let adaptador = self.adaptador(cliente, &copias);
        let autorizado = config.clientes.iter().any(|c| c == cliente.id());
        let mut presente = false;
        let situacao = match adaptador.estado() {
            _ if !adaptador.detectar() => Situacao::NaoInstalado,
            Err(e) => Situacao::ComErro(e.to_string()),
            Ok(leitura) => match (leitura.entrada, leitura.intocavel) {
                (EntradaDoArquivo::Presente { comando }, _) => {
                    presente = true;
                    if !comando.eq_ignore_ascii_case(&self.executavel.to_string_lossy()) {
                        Situacao::ComErro("A entrada aponta para outro executável. Conecte de novo.".into())
                    } else if !autorizado {
                        Situacao::ComErro("A entrada existe, mas a permissão está desligada. Conecte de novo.".into())
                    } else {
                        Situacao::Conectado
                    }
                }
                (EntradaDoArquivo::Ausente, Some(motivo)) if autorizado => {
                    Situacao::ComErro(format!("Falta colar o trecho: o arquivo não é alterado porque {motivo}."))
                }
                (EntradaDoArquivo::Ausente, _) if autorizado => {
                    Situacao::ComErro("A entrada não está no arquivo. Conecte de novo ou desconecte.".into())
                }
                (EntradaDoArquivo::Ausente, _) => Situacao::Disponivel,
            },
        };
        let bloqueio = limite::bloqueio(self.armazem.pasta(), cliente.id());
        Linha { cliente, situacao, arquivo: adaptador.arquivo(), autorizado, pode_desconectar: autorizado || presente, bloqueio }
    }

    /// Grava a entrada no programa e libera as ferramentas para ele.
    pub fn conectar(&self, cliente: Cliente) -> Result<Resultado, String> {
        let copias = self.copias();
        let adaptador = self.adaptador(cliente, &copias);
        if !adaptador.detectar() {
            return Err(format!("{} não foi encontrado neste computador.", cliente.nome()));
        }
        let executavel = self.executavel.to_string_lossy();
        let resultado = match adaptador.conectar(&executavel) {
            Ok(()) => Resultado::Feito,
            Err(Erro::Manual { motivo, .. }) => Resultado::ColarTrecho { motivo, trecho: adaptador.trecho(&executavel) },
            Err(e) => return Err(e.to_string()),
        };
        self.liberar(cliente)?;
        self.mudar(|c| {
            if !c.clientes.iter().any(|id| id == cliente.id()) {
                c.clientes.push(cliente.id().to_owned());
            }
        })?;
        Ok(resultado)
    }

    /// Primeiro tira a permissão, que vale na hora; depois a entrada no programa.
    pub fn desconectar(&self, cliente: Cliente) -> Result<(), String> {
        self.mudar(|c| c.clientes.retain(|id| id != cliente.id()))?;
        let copias = self.copias();
        self.adaptador(cliente, &copias)
            .desconectar()
            .map_err(|e| format!("A permissão foi desligada, mas a entrada ficou: {e}. Apague-a à mão."))
    }

    /// Tira o bloqueio por excesso de pedidos. Só o usuário faz isto.
    pub fn liberar(&self, cliente: Cliente) -> Result<(), String> {
        limite::liberar(self.armazem.pasta(), cliente.id()).map_err(|e| format!("Não foi possível liberar: {e}."))
    }

    pub fn adicionar_pasta(&self, pasta: &Path) -> Result<(), String> {
        let real = caminho::pasta_real(pasta).ok_or("Escolha uma pasta de um disco deste computador.")?;
        self.mudar(|c| {
            if !c.pastas.contains(&real) {
                c.pastas.push(real);
            }
        })
    }

    pub fn remover_pasta(&self, pasta: &Path) -> Result<(), String> {
        self.mudar(|c| c.pastas.retain(|p| p != pasta))
    }

    /// Escolhe onde a IA pode gravar laudos; `None` tira a permissão de gravar.
    pub fn definir_pasta_de_laudos(&self, pasta: Option<&Path>) -> Result<(), String> {
        let real = match pasta {
            Some(pasta) => Some(caminho::pasta_real(pasta).ok_or("Escolha uma pasta de um disco deste computador.")?),
            None => None,
        };
        self.mudar(|c| c.laudos = real)
    }

    /// Abre o servidor como o programa abriria e faz o handshake.
    pub fn testar(&self, cliente: Cliente) -> Result<(), String> {
        conexao::testar(&self.executavel, cliente.id(), self.armazem.pasta())
    }

    fn mudar(&self, mudanca: impl FnOnce(&mut Config)) -> Result<(), String> {
        self.armazem.mudar(mudanca).map_err(|e| format!("A configuração não pôde ser gravada: {e}."))
    }

    fn copias(&self) -> PathBuf {
        self.armazem.pasta().join("copias")
    }

    fn adaptador<'a>(&'a self, cliente: Cliente, copias: &'a Path) -> Adaptador<'a> {
        Adaptador { cliente, pastas: &self.pastas, copias }
    }

    /// Um programa da Store grava o %APPDATA% numa cópia só dele: o registro das chamadas
    /// feitas pelo Claude da Store pode estar lá, e as duas fontes são juntadas.
    fn registro(&self) -> Vec<Entrada> {
        let mut entradas = registro::ler(self.armazem.pasta(), RECENTES);
        for pacote in self.pastas.pacotes_claude() {
            entradas.extend(registro::ler(&pacote.join(r"LocalCache\Roaming").join(NOME_DA_PASTA), RECENTES));
        }
        entradas.sort();
        entradas.dedup();
        entradas.into_iter().rev().take(RECENTES).collect()
    }
}
