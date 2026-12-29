//! Percorre pastas fora da thread da tela. Só lista nomes: nada é aberto. Atalhos e junções
//! não são seguidos, ou a varredura sairia da pasta escolhida ou entraria em laço.

use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};

/// Teto de arquivos de uma varredura.
pub const MAXIMO: usize = 5_000;
/// Arquivos entregues de cada vez.
const LOTE: usize = 100;

pub enum Passo {
    Achados(Vec<PathBuf>),
    Fim {
        /// Há mais arquivos do que o teto.
        cortada: bool,
        /// Pastas que não puderam ser lidas.
        ilegiveis: usize,
    },
}

pub struct Varredura {
    cancelar: Arc<AtomicBool>,
    chegada: Receiver<Passo>,
}

impl Varredura {
    /// `avisar` é chamado quando há um passo para [`Varredura::proximo`].
    pub fn iniciar(pastas: Vec<PathBuf>, maximo: usize, avisar: impl Fn() + Send + 'static) -> Self {
        let cancelar = Arc::new(AtomicBool::new(false));
        let (envio, chegada) = channel();
        let pedido = Arc::clone(&cancelar);
        std::thread::spawn(move || {
            let mandar = |passo| {
                let foi = envio.send(passo).is_ok();
                avisar();
                foi
            };
            percorrer(pastas, maximo, &pedido, mandar);
        });
        Self { cancelar, chegada }
    }

    pub fn cancelar(&self) {
        self.cancelar.store(true, Ordering::Relaxed);
    }

    pub fn proximo(&self) -> Option<Passo> {
        self.chegada.try_recv().ok()
    }
}

/// Em largura e em ordem de nome, para o mesmo pedido listar sempre igual.
fn percorrer(pastas: Vec<PathBuf>, maximo: usize, cancelar: &AtomicBool, mandar: impl Fn(Passo) -> bool) {
    let mut fila: VecDeque<PathBuf> = pastas.into();
    let mut lote = Vec::new();
    let (mut total, mut ilegiveis, mut cortada) = (0, 0, false);
    'pastas: while let Some(pasta) = fila.pop_front() {
        let Ok(itens) = fs::read_dir(&pasta) else {
            ilegiveis += 1;
            continue;
        };
        let mut itens: Vec<_> = itens.filter_map(Result::ok).collect();
        itens.sort_by_key(fs::DirEntry::file_name);
        for item in itens {
            if cancelar.load(Ordering::Relaxed) {
                return;
            }
            // O tipo vem da própria listagem: o atalho não é seguido para saber o que é.
            match item.file_type() {
                Ok(tipo) if tipo.is_symlink() => {}
                Ok(tipo) if tipo.is_dir() => fila.push_back(item.path()),
                Ok(tipo) if tipo.is_file() => {
                    if total == maximo {
                        cortada = true;
                        break 'pastas;
                    }
                    total += 1;
                    lote.push(item.path());
                    if lote.len() == LOTE && !mandar(Passo::Achados(std::mem::take(&mut lote))) {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
    if !lote.is_empty() {
        mandar(Passo::Achados(lote));
    }
    mandar(Passo::Fim { cortada, ilegiveis });
}

#[cfg(test)]
mod testes {
    use std::path::Path;
    use std::time::Duration;

    use super::*;

    fn tudo(pasta: &Path, maximo: usize) -> (Vec<String>, bool) {
        let varredura = Varredura::iniciar(vec![pasta.to_owned()], maximo, || {});
        let mut nomes = Vec::new();
        loop {
            match varredura.chegada.recv_timeout(Duration::from_secs(20)).unwrap() {
                Passo::Achados(achados) => nomes.extend(achados.iter().map(|c| c.file_name().unwrap().to_string_lossy().into_owned())),
                Passo::Fim { cortada, .. } => return (nomes, cortada),
            }
        }
    }

    #[test]
    fn nao_segue_juncoes_e_para_no_teto() {
        let raiz = tempfile::tempdir().unwrap();
        let (dentro, fora) = (raiz.path().join("dentro"), raiz.path().join("fora"));
        fs::create_dir_all(dentro.join("sub")).unwrap();
        fs::create_dir_all(&fora).unwrap();
        fs::write(fora.join("segredo.txt"), "x").unwrap();
        for nome in ["b.txt", "a.txt", "sub/c.txt"] {
            fs::write(dentro.join(nome), "x").unwrap();
        }
        // Uma junção para fora e outra para a própria pasta, que daria um laço.
        for (nome, alvo) in [("escape", &fora), ("laco", &dentro)] {
            let feito = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(dentro.join(nome)).arg(alvo).output().unwrap();
            assert!(feito.status.success());
        }
        assert_eq!(tudo(&dentro, MAXIMO), (vec!["a.txt".into(), "b.txt".into(), "c.txt".into()], false));
        assert_eq!(tudo(&dentro, 2), (vec!["a.txt".into(), "b.txt".into()], true));
    }
}
