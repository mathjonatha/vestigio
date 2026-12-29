//! Quem sonda demais é bloqueado, e só o usuário libera. O estado fica em disco: vale para
//! todos os servidores do mesmo cliente e sobrevive a reabrir.
//!
//! Cada servidor grava por uma fila única, em lotes: uma rajada pede a trava uma vez, e não
//! uma por chamada. **Sem registro não há resposta:** se o registro ou o estado não pode ser
//! gravado, a chamada falha, e o que não foi gravado continua contado na memória.

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::sync::oneshot;

use crate::arquivo;
use crate::registro::{self, Entrada};

/// Em quantos segundos as chamadas são contadas.
const JANELA: i64 = 10 * 60;
const RECUSAS: usize = 60;
/// Chamadas que não analisam arquivo, como listar os analisadores.
const SEM_ANALISE: usize = 120;
/// As outras chamadas que não analisam: fila cheia, teto de laudos, laudo guardado. Folgado
/// para a rajada legítima de uma pasta inteira, e o bastante para o registro não se encher.
const OUTRAS: usize = 500;
/// Documentos gravados por exportação na mesma janela. Passar recusa, sem bloquear.
pub(crate) const LAUDOS: usize = 100;
/// Comparações na mesma janela. Cada uma responde se um palpite se parece com o outro
/// arquivo: sem teto, dá para adivinhar um texto aos poucos. Passar recusa, sem bloquear.
pub(crate) const COMPARACOES: usize = 40;
/// Chamadas gravadas de cada vez: com a trava presa por muito tempo, outro servidor desiste.
const LOTE: usize = 100;
/// Esperas entre as tentativas de gravar: um antivírus segura o arquivo por pouco tempo.
const TENTATIVAS: [u64; 3] = [20, 60, 150];
/// Ferramenta e resultado das chamadas de um bloqueado: todas iguais, viram uma linha só.
const BLOQUEADA: (&str, &str) = ("qualquer", "recusado: este programa está bloqueado");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Conta {
    /// Não pesa no limite.
    Nada,
    Recusa,
    SemAnalise,
    /// Ver [`OUTRAS`].
    Folgada,
    /// Documentos que vão ser gravados.
    Laudos(usize),
    /// Uma comparação de dois arquivos; ver [`COMPARACOES`].
    Comparacao,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Registro {
    Feito,
    /// O cliente já estava bloqueado: a resposta é a mesma para qualquer pedido.
    Bloqueado,
    /// Passaria do teto de laudos, ou de comparações, da janela.
    Teto,
}

#[derive(Debug)]
pub(crate) struct Chamada {
    pub ferramenta: String,
    pub arquivo: String,
    pub resultado: String,
    pub conta: Conta,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Estado {
    recusas: Vec<i64>,
    sem_analise: Vec<i64>,
    outras: Vec<i64>,
    laudos: Vec<i64>,
    comparacoes: Vec<i64>,
    bloqueio: Option<String>,
}

impl Estado {
    fn somar(&mut self, outro: &Estado) {
        self.recusas.extend(&outro.recusas);
        self.sem_analise.extend(&outro.sem_analise);
        self.outras.extend(&outro.outras);
        self.laudos.extend(&outro.laudos);
        self.comparacoes.extend(&outro.comparacoes);
        self.bloqueio = self.bloqueio.take().or_else(|| outro.bloqueio.clone());
    }

    fn esquecer(&mut self, antes_de: i64) {
        let listas = [&mut self.recusas, &mut self.sem_analise, &mut self.outras, &mut self.laudos, &mut self.comparacoes];
        for lista in listas {
            lista.retain(|&quando| quando > antes_de);
        }
    }
}

type Estados = BTreeMap<String, Estado>;

fn caminho(pasta: &Path) -> PathBuf {
    pasta.join("bloqueios.json")
}

fn tentar<T>(mut operacao: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    for espera in TENTATIVAS {
        match operacao() {
            Ok(feito) => return Ok(feito),
            Err(_) => std::thread::sleep(Duration::from_millis(espera)),
        }
    }
    operacao()
}

fn ler(pasta: &Path) -> io::Result<Estados> {
    match tentar(|| arquivo::ler(&caminho(pasta)))? {
        Some(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::other),
        None => Ok(Estados::new()),
    }
}

fn gravar(pasta: &Path, estados: &Estados) -> io::Result<()> {
    let json = serde_json::to_vec(estados).map_err(io::Error::other)?;
    tentar(|| arquivo::gravar(&caminho(pasta), &json))
}

/// Por que o cliente está bloqueado. Estado ilegível bloqueia todos.
pub(crate) fn bloqueio(pasta: &Path, cliente: &str) -> Option<String> {
    match ler(pasta) {
        Ok(estados) => estados.get(cliente).and_then(|e| e.bloqueio.clone()),
        Err(_) => Some("o estado dos bloqueios está ilegível".into()),
    }
}

/// Só o usuário chama, pela tela.
pub(crate) fn liberar(pasta: &Path, cliente: &str) -> io::Result<()> {
    let _trava = registro::travar(pasta)?;
    let mut estados = ler(pasta).unwrap_or_default();
    estados.remove(cliente);
    gravar(pasta, &estados)
}

/// O arquivo do estado ou do registro que o servidor não conseguiria gravar agora.
pub(crate) fn preso(pasta: &Path) -> Option<PathBuf> {
    // Trocar o estado por um novo exige poder apagar o antigo; o registro, só escrever.
    const ESCREVER: u32 = 0x4000_0000;
    const APAGAR: u32 = 0x0001_0000;
    let registro = registro::atual(pasta).map(|a| (a, ESCREVER));
    [Some((caminho(pasta), ESCREVER | APAGAR)), registro].into_iter().flatten().find_map(|(arquivo, acesso)| {
        let abre = OpenOptions::new().access_mode(acesso).share_mode(7).open(&arquivo);
        match abre {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Some(arquivo),
            _ => None,
        }
    })
}

/// Quem grava o registro e a contagem de um cliente.
struct Escrivao {
    pasta: PathBuf,
    cliente: String,
    /// O que foi contado e o disco não aceitou.
    pendente: Estado,
}

impl Escrivao {
    fn novo(pasta: PathBuf, cliente: String) -> Self {
        Self { pasta, cliente, pendente: Estado::default() }
    }

    /// Registra e conta as chamadas, numa operação só entre processos. Ou todas ficam
    /// gravadas, ou todas falham, menos as de um bloqueado: a resposta dele é sempre a
    /// mesma, e vale mesmo que o disco não aceite.
    fn gravar(&mut self, chamadas: &[Chamada]) -> Vec<io::Result<Registro>> {
        let trava = tentar(|| registro::travar(&self.pasta));
        let lidos = trava.as_ref().ok().map(|_| ler(&self.pasta));
        let (mut estados, falha) = match lidos {
            Some(Ok(estados)) => (estados, None),
            Some(Err(e)) => (Estados::new(), Some(e)),
            None => (Estados::new(), trava.as_ref().err().map(|e| io::Error::new(e.kind(), e.to_string()))),
        };
        let agora = jiff::Timestamp::now().as_second();
        self.pendente.esquecer(agora - JANELA);
        let mut estado = estados.remove(&self.cliente).unwrap_or_default();
        estado.esquecer(agora - JANELA);
        estado.somar(&self.pendente);

        let mut entradas = Vec::new();
        let respostas: Vec<Registro> = chamadas.iter().map(|c| self.contar(&mut estado, c, agora, &mut entradas)).collect();
        if let Some(erro) = falha {
            return responder(respostas, Some(&erro));
        }

        let registrado = entradas.iter().try_for_each(|e| tentar(|| registro::acrescentar(&self.pasta, e)));
        estados.insert(self.cliente.clone(), estado);
        // O estado é gravado sempre: um arquivo que não aceita gravação precisa aparecer.
        let contado = gravar(&self.pasta, &estados);
        if contado.is_ok() {
            self.pendente = Estado::default();
        }
        responder(respostas, registrado.and(contado).err().as_ref())
    }

    /// Aplica uma chamada ao estado e junta as linhas dela ao registro.
    fn contar(&mut self, estado: &mut Estado, c: &Chamada, agora: i64, entradas: &mut Vec<Entrada>) -> Registro {
        let cliente = self.cliente.clone();
        let linha = move |ferramenta: &str, arquivo: &str, resultado: &str| Entrada::agora(&cliente, ferramenta, arquivo, resultado);
        if estado.bloqueio.is_some() {
            entradas.push(linha(BLOQUEADA.0, "", BLOQUEADA.1));
            return Registro::Bloqueado;
        }
        let (limite, motivo) = match c.conta {
            Conta::Recusa => (RECUSAS, "pedidos recusados"),
            Conta::SemAnalise => (SEM_ANALISE, "chamadas sem análise"),
            Conta::Folgada => (OUTRAS, "chamadas sem análise"),
            Conta::Laudos(quantos) => {
                if estado.laudos.len() + quantos > LAUDOS {
                    return self.acima_do_teto(estado, c, "recusado: teto de laudos exportados", agora, entradas);
                }
                for lista in [&mut estado.laudos, &mut self.pendente.laudos] {
                    lista.extend(std::iter::repeat_n(agora, quantos));
                }
                entradas.push(linha(&c.ferramenta, &c.arquivo, &c.resultado));
                return Registro::Feito;
            }
            Conta::Comparacao => {
                if estado.comparacoes.len() >= COMPARACOES {
                    return self.acima_do_teto(estado, c, "recusado: teto de comparações", agora, entradas);
                }
                estado.comparacoes.push(agora);
                self.pendente.comparacoes.push(agora);
                entradas.push(linha(&c.ferramenta, &c.arquivo, &c.resultado));
                return Registro::Feito;
            }
            Conta::Nada => {
                entradas.push(linha(&c.ferramenta, &c.arquivo, &c.resultado));
                return Registro::Feito;
            }
        };
        entradas.push(linha(&c.ferramenta, &c.arquivo, &c.resultado));
        let (lista, pendente) = match c.conta {
            Conta::Recusa => (&mut estado.recusas, &mut self.pendente.recusas),
            Conta::Folgada => (&mut estado.outras, &mut self.pendente.outras),
            _ => (&mut estado.sem_analise, &mut self.pendente.sem_analise),
        };
        lista.push(agora);
        pendente.push(agora);
        if lista.len() >= limite {
            let quando = jiff::Zoned::now().strftime("%d/%m/%Y %H:%M").to_string();
            let motivo = format!("{limite} {motivo} em {} minutos ({quando})", JANELA / 60);
            entradas.push(linha(&c.ferramenta, "", &format!("bloqueado: {motivo}")));
            estado.bloqueio = Some(motivo.clone());
            self.pendente.bloqueio = Some(motivo);
        }
        Registro::Feito
    }

    /// A recusa por teto entra no registro e conta como chamada sem análise.
    fn acima_do_teto(&mut self, estado: &mut Estado, c: &Chamada, motivo: &str, agora: i64, entradas: &mut Vec<Entrada>) -> Registro {
        let pedido =
            Chamada { ferramenta: c.ferramenta.clone(), arquivo: c.arquivo.clone(), resultado: motivo.into(), conta: Conta::Folgada };
        match self.contar(estado, &pedido, agora, entradas) {
            Registro::Feito => Registro::Teto,
            bloqueado => bloqueado,
        }
    }
}

fn responder(respostas: Vec<Registro>, falha: Option<&io::Error>) -> Vec<io::Result<Registro>> {
    let copia = |e: &io::Error| io::Error::new(e.kind(), e.to_string());
    respostas
        .into_iter()
        .map(|r| match falha {
            Some(erro) if r != Registro::Bloqueado => Err(copia(erro)),
            _ => Ok(r),
        })
        .collect()
}

type Resposta = oneshot::Sender<io::Result<Registro>>;

/// A fila de gravação de um servidor.
pub(crate) struct Anotador {
    fila: Sender<(Chamada, Resposta)>,
}

impl Anotador {
    pub fn novo(pasta: PathBuf, cliente: String) -> Self {
        let (fila, chegada) = channel();
        std::thread::spawn(move || atender(Escrivao::novo(pasta, cliente), &chegada));
        Self { fila }
    }

    pub async fn anotar(&self, chamada: Chamada) -> io::Result<Registro> {
        let fechada = || io::Error::other("a fila do registro fechou");
        let (resposta, espera) = oneshot::channel();
        self.fila.send((chamada, resposta)).map_err(|_| fechada())?;
        espera.await.map_err(|_| fechada())?
    }
}

/// Grava o que estiver na fila, um lote por vez, até o servidor fechar.
fn atender(mut escrivao: Escrivao, chegada: &Receiver<(Chamada, Resposta)>) {
    while let Ok(primeira) = chegada.recv() {
        let (chamadas, respostas): (Vec<Chamada>, Vec<Resposta>) =
            std::iter::once(primeira).chain(chegada.try_iter().take(LOTE - 1)).unzip();
        let feitos = escrivao.gravar(&chamadas);
        if let Some(Err(erro)) = feitos.iter().find(|f| f.is_err()) {
            eprintln!("não foi possível gravar o registro: {erro}");
        }
        for (resposta, feito) in respostas.into_iter().zip(feitos) {
            let _ = resposta.send(feito);
        }
    }
}

#[cfg(test)]
mod testes;
