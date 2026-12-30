//! Instala e desinstala o Vestígio, só para o usuário atual e sem pedir administrador.
//!
//! Não há programa à parte: o instalador publicado é o próprio app com outro nome, e o que
//! ele instala é uma cópia de si mesmo. A janela fica no `app`; aqui só há o que ela faz.

mod atalho;
mod lista_do_windows;

use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

pub const PEDIDO: &str = "--desinstalar";
/// Sem janela, para quem instala por comando.
pub const SILENCIOSO: &str = "--silencioso";
const INSTALAR: &str = "--instalar";
/// Como o instalador é publicado. O navegador pode acrescentar "(1)" ao nome.
const NOME_DO_INSTALADOR: &str = "vestigio-instalador";
/// Aponta outros lugares, todos dentro de uma pasta. Os testes usam para nunca tocar os reais.
const VARIAVEL: &str = "VESTIGIO_LUGARES";
const PROGRAMA: &str = "vestigio.exe";
const ATALHO: &str = "Vestígio.lnk";
const COPIA: &str = "vestigio-saida.exe";
const SEM_JANELA: u32 = 0x0800_0000;

/// Por que este processo foi aberto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Papel {
    Instalar,
    Desinstalar,
}

/// O papel deste processo e se ele roda sem janela. `None` é o app normal.
pub fn papel() -> Option<(Papel, bool)> {
    let argumentos: Vec<_> = std::env::args_os().skip(1).collect();
    papel_de(std::env::current_exe().ok()?.file_stem()?, &argumentos)
}

fn papel_de(nome: &OsStr, argumentos: &[std::ffi::OsString]) -> Option<(Papel, bool)> {
    let pediu = |o: &str| argumentos.iter().any(|a| a == o);
    let papel = if pediu(PEDIDO) {
        Papel::Desinstalar
    } else if pediu(INSTALAR) || nome.to_string_lossy().to_lowercase().starts_with(NOME_DO_INSTALADOR) {
        Papel::Instalar
    } else {
        return None;
    };
    Some((papel, pediu(SILENCIOSO)))
}

/// Onde cada coisa fica.
#[derive(Clone, Debug)]
pub struct Lugares {
    /// A pasta do programa.
    pasta: PathBuf,
    menu: PathBuf,
    area: PathBuf,
    /// Casos e preferências.
    dados: PathBuf,
    /// O que o app refaz sozinho: o ExifTool aberto.
    local: PathBuf,
    /// A chave na lista de aplicativos do Windows, no registro do usuário.
    chave: String,
}

impl Lugares {
    pub fn do_sistema() -> io::Result<Self> {
        if let Some(pasta) = std::env::var_os(VARIAVEL).filter(|p| !p.is_empty()) {
            return Ok(Self::em(Path::new(&pasta), &format!("{}-teste", lista_do_windows::CHAVE)));
        }
        let de = |nome: &str| {
            let pasta = std::env::var_os(nome).map(PathBuf::from).filter(|p| p.is_absolute());
            pasta.ok_or_else(|| io::Error::other(format!("a variável {nome} não existe")))
        };
        let (local, dados) = (de("LOCALAPPDATA")?, de("APPDATA")?);
        Ok(Self {
            pasta: local.join("Programs").join("Vestigio"),
            menu: atalho::menu_iniciar()?,
            area: atalho::area_de_trabalho()?,
            dados: dados.join("Vestigio"),
            local: local.join("Vestigio"),
            chave: lista_do_windows::CHAVE.to_owned(),
        })
    }

    fn em(base: &Path, chave: &str) -> Self {
        let dentro = |nome| base.join(nome);
        let (pasta, menu, area) = (dentro("programa"), dentro("menu"), dentro("area"));
        Self { pasta, menu, area, dados: dentro("dados"), local: dentro("local"), chave: chave.to_owned() }
    }

    pub fn programa(&self) -> PathBuf {
        self.pasta.join(PROGRAMA)
    }

    /// A versão instalada, se houver.
    pub fn versao(&self) -> Option<String> {
        self.programa().is_file().then(|| lista_do_windows::versao(&self.chave)).flatten()
    }

    /// O programa em execução é o instalado?
    fn e_o_instalado(&self, exe: &Path) -> bool {
        let real = |p: &Path| fs::canonicalize(p).ok();
        real(exe).is_some_and(|r| Some(r) == real(&self.programa()))
    }
}

/// Copia `origem` para o lugar do programa, faz os atalhos e o registro, e deixa o ExifTool
/// pronto. `avisar` recebe a porcentagem. Por cima de uma versão aberta também funciona: ela
/// continua até ser fechada.
pub fn instalar(lugares: &Lugares, origem: &Path, com_area_de_trabalho: bool, avisar: &dyn Fn(u8)) -> io::Result<()> {
    let destino = lugares.programa();
    fs::create_dir_all(&lugares.pasta)?;
    if !lugares.e_o_instalado(origem) {
        let novo = lugares.pasta.join("vestigio.instalando.exe");
        let copiado = copiar(origem, &novo, &|parte| avisar((parte * 70.0) as u8));
        let trocado = copiado.and_then(|()| match destino.exists() {
            true => atualizacao::trocar(&destino, &novo),
            false => fs::rename(&novo, &destino),
        });
        trocado.inspect_err(|_| {
            let _ = fs::remove_file(&novo);
        })?;
        atualizacao::limpar(&destino);
    }
    avisar(72);
    fs::create_dir_all(&lugares.menu)?;
    atalho::criar(&lugares.menu.join(ATALHO), &destino)?;
    // A área de trabalho pode estar proibida ou numa nuvem fora do ar: o app funciona sem ela.
    let na_area = lugares.area.join(ATALHO);
    if com_area_de_trabalho {
        let _ = fs::create_dir_all(&lugares.area).and_then(|()| atalho::criar(&na_area, &destino));
    } else {
        let _ = fs::remove_file(na_area);
    }
    lista_do_windows::gravar(&lugares.chave, &destino)?;
    avisar(78);
    // Se falhar, o app tenta de novo ao abrir, e o laudo diz.
    let _ = exiftool::preparar_em(&lugares.local.join("exiftool"));
    avisar(100);
    Ok(())
}

fn copiar(origem: &Path, destino: &Path, avisar: &dyn Fn(f32)) -> io::Result<()> {
    let mut de = File::open(origem)?;
    let total = de.metadata()?.len().max(1) as f32;
    let mut para = File::create(destino)?;
    let mut bloco = vec![0; 1 << 20];
    let mut feitos = 0.0;
    loop {
        let lidos = de.read(&mut bloco)?;
        if lidos == 0 {
            return para.sync_all();
        }
        para.write_all(&bloco[..lidos])?;
        feitos += lidos as f32;
        avisar(feitos / total);
    }
}

/// Mantém a versão da lista do Windows em dia depois de uma atualização automática. Não faz
/// nada se o programa em execução não for o instalado.
pub fn conferir_registro() {
    let (Ok(lugares), Ok(exe)) = (Lugares::do_sistema(), std::env::current_exe()) else { return };
    if lugares.e_o_instalado(&exe) && lugares.versao().is_some_and(|v| v != atualizacao::VERSAO) {
        let _ = lista_do_windows::gravar(&lugares.chave, &lugares.programa());
    }
}

/// O programa instalado está aberto: o Windows não o deixa apagar.
fn em_uso(programa: &Path) -> bool {
    programa.is_file() && OpenOptions::new().write(true).open(programa).is_err()
}

/// O app continua aberto, mesmo depois de uma espera: quem abriu a desinstalação é o próprio
/// programa, que ainda pode estar fechando.
pub fn aberto(lugares: &Lugares) -> bool {
    let (programa, inicio) = (lugares.programa(), Instant::now());
    while em_uso(&programa) {
        if inicio.elapsed() > Duration::from_secs(4) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

/// Por que a desinstalação parou.
#[derive(Debug)]
pub enum Falha {
    /// O app, ou um programa de IA que o usa, está aberto. Nada foi removido.
    Aberto,
    Erro(io::Error),
}

/// Tira o programa, os atalhos e o registro. Os casos e as preferências só saem se `dados`.
pub fn desinstalar(lugares: &Lugares, dados: bool, avisar: &dyn Fn(u8)) -> Result<(), Falha> {
    let programa = lugares.programa();
    if aberto(lugares) {
        return Err(Falha::Aberto);
    }
    avisar(20);
    apagar_arquivo(&programa).map_err(Falha::Erro)?;
    atualizacao::limpar(&programa);
    for resto in ["vestigio.instalando.exe", "vestigio.novo.exe", "vestigio.trava"] {
        let _ = apagar_arquivo(&lugares.pasta.join(resto));
    }
    // Só vazia: se o usuário guardou algo ali, fica.
    let _ = fs::remove_dir(&lugares.pasta);
    avisar(50);
    let _ = apagar_arquivo(&lugares.menu.join(ATALHO));
    let _ = apagar_arquivo(&lugares.area.join(ATALHO));
    let _ = fs::remove_dir_all(lugares.local.join("exiftool"));
    let _ = fs::remove_dir(&lugares.local);
    avisar(80);
    if dados && lugares.dados.exists() {
        fs::remove_dir_all(&lugares.dados).map_err(Falha::Erro)?;
    }
    lista_do_windows::apagar(&lugares.chave).map_err(Falha::Erro)?;
    avisar(100);
    Ok(())
}

fn apagar_arquivo(caminho: &Path) -> io::Result<()> {
    match fs::remove_file(caminho) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Um programa aberto não se apaga: o instalado passa a tarefa a uma cópia na pasta
/// temporária. `true` se a cópia assumiu e este processo deve terminar.
pub fn passar_para_a_copia(lugares: &Lugares) -> io::Result<bool> {
    let exe = std::env::current_exe()?;
    if !lugares.e_o_instalado(&exe) {
        return Ok(false);
    }
    let pasta = std::env::temp_dir().join(format!("vestigio-saida-{}", std::process::id()));
    fs::create_dir_all(&pasta)?;
    let copia = pasta.join(COPIA);
    fs::copy(&exe, &copia)?;
    Command::new(copia).args(std::env::args_os().skip(1)).current_dir(std::env::temp_dir()).spawn()?;
    Ok(true)
}

/// A cópia se apaga alguns segundos depois de fechar.
pub fn apagar_a_copia() {
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(pasta) = exe.parent().filter(|_| exe.file_name().is_some_and(|n| n == COPIA)) else { return };
    // O nome da pasta é nosso, mas o caminho até ela tem o do usuário.
    let nossa = pasta.file_name().is_some_and(|n| n.to_string_lossy().starts_with("vestigio-saida-"));
    let (Some(raiz), false) = (std::env::var_os("SystemRoot"), pasta.to_string_lossy().contains(['"', '%'])) else { return };
    if nossa {
        let ordem = format!("/D /C ping -n 4 127.0.0.1 >nul & rmdir /S /Q \"{}\"", pasta.display());
        let cmd = Path::new(&raiz).join("System32").join("cmd.exe");
        let _ = Command::new(cmd).raw_arg(ordem).current_dir(std::env::temp_dir()).creation_flags(SEM_JANELA).spawn();
    }
}

#[cfg(test)]
mod testes {
    use std::cell::RefCell;
    use std::ffi::OsString;
    use std::os::windows::fs::OpenOptionsExt;

    use super::*;

    #[test]
    fn o_nome_ou_o_pedido_dizem_o_papel() {
        let papel = |nome: &str, args: &[&str]| papel_de(OsStr::new(nome), &args.iter().map(OsString::from).collect::<Vec<_>>());
        assert_eq!(papel("vestigio", &[]), None);
        assert_eq!(papel("Vestigio-instalador", &[]), Some((Papel::Instalar, false)));
        assert_eq!(papel("Vestigio-instalador (1)", &["--silencioso"]), Some((Papel::Instalar, true)));
        assert_eq!(papel("vestigio", &["--desinstalar"]), Some((Papel::Desinstalar, false)));
        // Uma cópia com o nome do instalador também sabe sair.
        assert_eq!(papel("Vestigio-instalador", &["--desinstalar"]), Some((Papel::Desinstalar, false)));
    }

    /// Apaga a chave do teste mesmo se ele falhar.
    struct Chave(String);
    impl Drop for Chave {
        fn drop(&mut self) {
            let _ = lista_do_windows::apagar(&self.0);
        }
    }

    #[test]
    fn instala_por_cima_e_sai_sem_deixar_nada() {
        let base = tempfile::tempdir().unwrap();
        let chave = Chave(format!("{}-teste-{}", lista_do_windows::CHAVE, std::process::id()));
        let l = Lugares::em(&base.path().join("José da Silva"), &chave.0);
        let origem = base.path().join("Vestigio-instalador.exe");
        fs::write(&origem, vec![7u8; 3 << 20]).unwrap();

        let ditos = RefCell::new(Vec::new());
        instalar(&l, &origem, true, &|n| ditos.borrow_mut().push(n)).unwrap();
        assert!(ditos.borrow().is_sorted() && ditos.borrow().last() == Some(&100), "{ditos:?}");
        assert_eq!(fs::read(l.programa()).unwrap().len(), 3 << 20);
        assert_eq!(l.versao().as_deref(), Some(atualizacao::VERSAO));
        assert_eq!(atalho::destino(&l.menu.join(ATALHO)).unwrap(), l.programa());
        assert!(l.area.join(ATALHO).is_file() && l.local.join("exiftool").is_dir());

        // Por cima, com o programa preso, como quando está aberto.
        fs::write(&origem, b"outra versao").unwrap();
        fs::create_dir_all(&l.dados).unwrap();
        fs::write(l.dados.join("casos.db"), "meus casos").unwrap();
        instalar(&l, &origem, false, &|_| {}).unwrap();
        assert_eq!(fs::read(l.programa()).unwrap(), b"outra versao");
        assert!(!l.area.join(ATALHO).exists(), "sem o atalho que não foi pedido");

        // Aberto, nada sai.
        let preso = OpenOptions::new().read(true).share_mode(1).open(l.programa()).unwrap();
        assert!(matches!(desinstalar(&l, true, &|_| {}), Err(Falha::Aberto)));
        assert!(l.programa().is_file() && l.dados.is_dir() && l.versao().is_some());
        drop(preso);

        // Os casos ficam, e o que o usuário pôs na pasta também.
        fs::write(l.pasta.join("anotação.txt"), "minha").unwrap();
        desinstalar(&l, false, &|_| {}).unwrap();
        assert!(l.dados.join("casos.db").is_file() && l.pasta.join("anotação.txt").is_file());
        assert!(!l.programa().exists() && !l.menu.join(ATALHO).exists() && !l.local.exists() && l.versao().is_none());

        desinstalar(&l, true, &|_| {}).unwrap();
        assert!(!l.dados.exists(), "a pedido, os casos saem");
    }
}
