//! A regra das pastas permitidas, com arquivos, junções e atalhos de verdade.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use mcp::{Recusa, permitido};

/// `raiz/provas/a.txt` (permitida), `raiz/provas2/b.txt` e `raiz/fora/segredo.txt` (não).
struct Cena {
    _temporaria: tempfile::TempDir,
    raiz: PathBuf,
    pastas: Vec<PathBuf>,
}

fn cena() -> Cena {
    let temporaria = tempfile::tempdir().unwrap();
    let real = fs::canonicalize(temporaria.path()).unwrap();
    let raiz = PathBuf::from(real.to_str().unwrap().trim_start_matches(r"\\?\"));
    for arquivo in [r"provas\a.txt", r"provas\sub\c.txt", r"provas2\b.txt", r"fora\segredo.txt"] {
        let caminho = raiz.join(arquivo);
        fs::create_dir_all(caminho.parent().unwrap()).unwrap();
        fs::write(caminho, "conteúdo").unwrap();
    }
    let pastas = vec![raiz.join("provas")];
    Cena { _temporaria: temporaria, raiz, pastas }
}

impl Cena {
    fn pedir(&self, relativo: &str) -> Result<PathBuf, Recusa> {
        permitido(&format!("{}\\{relativo}", self.raiz.display()), &self.pastas)
    }
}

/// Junção não exige privilégio, ao contrário do atalho simbólico.
fn juncao(link: &Path, alvo: &Path) {
    let feito = Command::new("cmd").args(["/C", "mklink", "/J"]).args([link, alvo]).output().unwrap();
    assert!(feito.status.success(), "{}", String::from_utf8_lossy(&feito.stderr));
}

#[test]
fn aceita_o_que_esta_dentro() {
    let c = cena();
    let a = c.raiz.join(r"provas\a.txt");
    assert_eq!(c.pedir(r"provas\a.txt"), Ok(a.clone()));
    assert_eq!(c.pedir(r"provas\sub\c.txt"), Ok(c.raiz.join(r"provas\sub\c.txt")));
    assert_eq!(c.pedir("provas/sub/../a.txt"), Ok(a.clone()));
    // Sem diferença entre maiúsculas; o devolvido é o nome que está no disco.
    let gritado = a.to_str().unwrap().to_uppercase();
    assert_eq!(permitido(&gritado, &c.pastas), Ok(a));
}

#[test]
fn aceita_caminho_comprido() {
    let c = cena();
    let relativo = format!(r"provas\{0}\{0}\{0}\fim.txt", "pasta_bem_comprida_".repeat(5));
    let completo = c.raiz.join(&relativo);
    let verbatim = PathBuf::from(format!(r"\\?\{}", completo.display()));
    fs::create_dir_all(verbatim.parent().unwrap()).unwrap();
    fs::write(&verbatim, "x").unwrap();
    assert!(completo.as_os_str().len() > 260);
    let real = c.pedir(&relativo).unwrap();
    assert_eq!(fs::read_to_string(real).unwrap(), "x");
}

#[test]
fn recusa_o_que_esta_fora_sem_dizer_se_existe() {
    let c = cena();
    for pedido in [
        r"fora\segredo.txt",
        r"fora\nao_existe.txt",
        r"provas2\b.txt",
        r"provas\..\fora\segredo.txt",
        r"provas\sub\..\..\provas2\b.txt",
        r"provas\..\..\..\..\..\..\..\Windows\win.ini",
        "",
    ] {
        assert_eq!(c.pedir(pedido), Err(Recusa::ForaDasPastas), "{pedido}");
    }
    assert_eq!(permitido(r"Z:\provas\a.txt", &c.pastas), Err(Recusa::ForaDasPastas));
    assert_eq!(permitido(c.raiz.join(r"provas\a.txt").to_str().unwrap(), &[]), Err(Recusa::ForaDasPastas));
}

#[test]
fn recusa_formas_que_o_windows_le_de_outro_jeito() {
    let c = cena();
    let a = c.raiz.join(r"provas\a.txt");
    let a = a.to_str().unwrap();
    for pedido in [
        format!(r"\\?\{a}"),
        format!(r"\\.\{a}"),
        format!("//?/{a}"),
        r"\\servidor\partilha\a.txt".into(),
        r"\\localhost\c$\Windows\win.ini".into(),
        r"\??\C:\Windows\win.ini".into(),
        "a.txt".into(),
        r"provas\a.txt".into(),
        r"C:a.txt".into(),
        r"\Windows\win.ini".into(),
        String::new(),
    ] {
        assert_eq!(permitido(&pedido, &c.pastas), Err(Recusa::Formato), "{pedido}");
    }
    for pedido in [
        r"provas\a.txt:oculto",
        r"provas\a.txt::$DATA",
        r"provas\NUL",
        r"provas\con.txt",
        r"provas\COM1",
        r"provas\LPT9 .log",
        r"provas\a.txt.",
        r"provas\a.txt ",
        r"provas\...",
        "provas\\a\0.txt",
        r"provas\*.txt",
    ] {
        assert_eq!(c.pedir(pedido), Err(Recusa::Formato), "{pedido}");
    }
}

#[test]
fn distingue_pasta_e_arquivo_que_nao_existe() {
    let c = cena();
    assert_eq!(c.pedir("provas"), Err(Recusa::EhPasta));
    assert_eq!(c.pedir(r"provas\sub"), Err(Recusa::EhPasta));
    assert_eq!(c.pedir(r"provas\nao_existe.txt"), Err(Recusa::NaoEncontrado));
}

#[test]
fn juncao_para_fora_e_recusada_exista_o_alvo_ou_nao() {
    let c = cena();
    juncao(&c.raiz.join(r"provas\saida"), &c.raiz.join("fora"));
    juncao(&c.raiz.join(r"provas\atalho"), &c.raiz.join(r"provas\sub"));
    assert_eq!(c.pedir(r"provas\saida\segredo.txt"), Err(Recusa::ForaDasPastas));
    assert_eq!(c.pedir(r"provas\saida\nao_existe.txt"), Err(Recusa::ForaDasPastas));
    assert_eq!(c.pedir(r"provas\saida"), Err(Recusa::ForaDasPastas));
    // Para dentro vale, e o caminho devolvido é o real.
    assert_eq!(c.pedir(r"provas\atalho\c.txt"), Ok(c.raiz.join(r"provas\sub\c.txt")));

    fs::remove_file(c.raiz.join(r"fora\segredo.txt")).unwrap();
    fs::remove_dir(c.raiz.join("fora")).unwrap();
    assert_eq!(c.pedir(r"provas\saida\segredo.txt"), Err(Recusa::ForaDasPastas));
}

#[test]
fn pasta_permitida_trocada_por_juncao_nao_vale() {
    let c = cena();
    fs::remove_dir_all(c.raiz.join("provas")).unwrap();
    juncao(&c.raiz.join("provas"), &c.raiz.join("fora"));
    assert_eq!(c.pedir(r"provas\segredo.txt"), Err(Recusa::ForaDasPastas));
}

#[test]
fn atalho_simbolico_para_fora_e_recusado() {
    let c = cena();
    let link = c.raiz.join(r"provas\link.txt");
    // Exige modo de desenvolvedor ou administrador; sem isso só as junções são exercitadas.
    if std::os::windows::fs::symlink_file(c.raiz.join(r"fora\segredo.txt"), &link).is_err() {
        eprintln!("sem privilégio para criar atalho simbólico: caso não exercitado");
        return;
    }
    assert_eq!(c.pedir(r"provas\link.txt"), Err(Recusa::ForaDasPastas));
    let rede = c.raiz.join(r"provas\rede.txt");
    std::os::windows::fs::symlink_file(r"\\servidor.invalido\x\y.txt", &rede).unwrap();
    assert_eq!(c.pedir(r"provas\rede.txt"), Err(Recusa::ForaDasPastas));
}

#[test]
fn nome_parecido_nao_revela_o_que_ha_fora() {
    let c = cena();
    let parecida = c.raiz.join("\u{212a}pasta");
    fs::create_dir_all(&parecida).unwrap();
    fs::write(parecida.join("segredo.txt"), "x").unwrap();
    fs::create_dir_all(c.raiz.join("kpasta")).unwrap();
    let pastas = vec![c.raiz.join("kpasta")];
    for nome in ["segredo.txt", "nao_existe.txt"] {
        let pedido = parecida.join(nome);
        assert_eq!(permitido(pedido.to_str().unwrap(), &pastas), Err(Recusa::ForaDasPastas), "{nome}");
    }
}

#[test]
fn juncao_em_cadeia_para_fora_e_recusada() {
    let c = cena();
    juncao(&c.raiz.join(r"fora\ponte"), &c.raiz.join("provas2"));
    juncao(&c.raiz.join(r"provas\volta"), &c.raiz.join(r"fora\ponte"));
    assert_eq!(c.pedir(r"provas\volta\b.txt"), Err(Recusa::ForaDasPastas));
}
