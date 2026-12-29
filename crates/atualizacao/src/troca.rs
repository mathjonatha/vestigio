//! Põe o executável novo no lugar do atual. O Windows não deixa apagar um programa aberto,
//! mas deixa renomear: o antigo sai do caminho, e quem está aberto continua nele até fechar.

use std::fs;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const ANTIGO: &str = "vestigio.antigo";
const SEM_JANELA: u32 = 0x0800_0000;
/// Quanto o programa novo tem para dizer a versão dele.
const PRAZO_DO_TESTE: Duration = Duration::from_secs(30);

/// Onde o novo é baixado: ao lado do atual, para a troca ser um renomear no mesmo disco.
pub(crate) fn do_novo(atual: &Path) -> PathBuf {
    atual.with_file_name("vestigio.novo.exe")
}

/// O programa novo abre neste computador e é da versão que diz ser?
pub(crate) fn testar(novo: &Path, versao: &str) -> bool {
    let filho = Command::new(novo).arg("--versao").stdin(Stdio::null()).stdout(Stdio::piped()).creation_flags(SEM_JANELA).spawn();
    let Ok(mut filho) = filho else { return false };
    let inicio = Instant::now();
    loop {
        match filho.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if inicio.elapsed() < PRAZO_DO_TESTE => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = filho.kill();
                return false;
            }
        }
    }
    filho.wait_with_output().is_ok_and(|s| s.status.success() && String::from_utf8_lossy(&s.stdout).trim() == versao)
}

/// Ou o novo fica no lugar, ou tudo volta a ser como era.
pub(crate) fn trocar(atual: &Path, novo: &Path) -> io::Result<()> {
    let antigo = lugar_do_antigo(atual);
    fs::rename(atual, &antigo)?;
    fs::rename(novo, atual).inspect_err(|_| {
        let _ = fs::rename(&antigo, atual);
    })
}

fn lugar_do_antigo(atual: &Path) -> PathBuf {
    // Um antigo de antes pode ainda estar aberto por um programa de IA.
    (0..).map(|i| atual.with_file_name(format!("{ANTIGO}{i}.exe"))).find(|p| fs::remove_file(p).is_ok() || !p.exists()).unwrap_or_default()
}

/// Apaga o que sobrou de trocas anteriores e ninguém mais usa.
pub fn limpar(atual: &Path) {
    let Some(pasta) = atual.parent() else { return };
    for item in fs::read_dir(pasta).into_iter().flatten().filter_map(Result::ok) {
        let nome = item.file_name().to_string_lossy().to_lowercase();
        if nome.starts_with(ANTIGO) && nome.ends_with(".exe") {
            let _ = fs::remove_file(item.path());
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn troca_guarda_o_antigo_e_limpa_depois() {
        let pasta = tempfile::tempdir().unwrap();
        let (atual, novo) = (pasta.path().join("vestigio.exe"), pasta.path().join("vestigio.novo.exe"));
        fs::write(&atual, "velho").unwrap();
        fs::write(&novo, "novo").unwrap();
        fs::write(pasta.path().join("documento.txt"), "meu").unwrap();
        trocar(&atual, &novo).unwrap();
        assert_eq!(fs::read_to_string(&atual).unwrap(), "novo");
        assert_eq!(fs::read_to_string(pasta.path().join("vestigio.antigo0.exe")).unwrap(), "velho");
        limpar(&atual);
        let mut nomes: Vec<_> = fs::read_dir(pasta.path()).unwrap().map(|i| i.unwrap().file_name()).collect();
        nomes.sort();
        assert_eq!(nomes, ["documento.txt", "vestigio.exe"]);
    }

    #[test]
    fn sem_o_novo_o_atual_volta() {
        let pasta = tempfile::tempdir().unwrap();
        let atual = pasta.path().join("vestigio.exe");
        fs::write(&atual, "velho").unwrap();
        assert!(trocar(&atual, &pasta.path().join("nao-existe.exe")).is_err());
        assert_eq!(fs::read_to_string(&atual).unwrap(), "velho");
    }

    #[test]
    fn o_que_nao_e_programa_nao_passa_no_teste() {
        let pasta = tempfile::tempdir().unwrap();
        let falso = pasta.path().join("vestigio.novo.exe");
        fs::write(&falso, "MZ nada").unwrap();
        assert!(!testar(&falso, "1.0.0"));
    }
}
