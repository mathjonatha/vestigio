//! O ExifTool vai dentro do executável, para ninguém ter de instalá-lo. É um programa em
//! Perl com 430 arquivos, que precisa estar em disco para rodar: na primeira vez ele é
//! aberto em `%LOCALAPPDATA%\Vestigio\exiftool`, e em cada início do app é conferido.
//!
//! O pacote é feito por `ferramentas/embutir_exiftool.py`.

use std::fs;
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use zip::ZipArchive;

static PACOTE: &[u8] = include_bytes!("../dados/exiftool.zip");
pub const VERSAO: &str = include_str!("../dados/versao.txt");
const PROGRAMA: &str = "ExifTool.exe";

/// O `ExifTool.exe` do app, pronto para uso. A primeira chamada leva até alguns segundos;
/// as outras esperam por ela. `None` se não houve onde gravar.
pub fn preparado() -> Option<&'static Path> {
    static PRONTO: OnceLock<Option<PathBuf>> = OnceLock::new();
    PRONTO
        .get_or_init(|| {
            let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).filter(|p| p.is_absolute())?;
            preparar_em(&local.join("Vestigio").join("exiftool")).ok()
        })
        .as_deref()
}

/// Como [`preparado`], em outra pasta. Outro pacote é outra pasta dentro dela: uma versão antiga do app ainda aberta continua com a dela.
pub fn preparar_em(base: &Path) -> io::Result<PathBuf> {
    let resumo = blake3::hash(PACOTE).to_hex();
    let pasta = base.join(format!("{VERSAO}-{}", &resumo[..8]));
    if !conferir(&pasta)? {
        // Aberto ao lado e renomeado: quem olhar nunca vê a pasta pela metade.
        let nova = base.join(format!("novo-{}", std::process::id()));
        apagar(&nova)?;
        abrir(&nova)?;
        apagar(&pasta)?;
        if let Err(erro) = fs::rename(&nova, &pasta) {
            let _ = apagar(&nova);
            // Outro processo do app pode ter chegado antes.
            if !conferir(&pasta)? {
                return Err(erro);
            }
        }
    }
    Ok(pasta.join(PROGRAMA))
}

fn apagar(pasta: &Path) -> io::Result<()> {
    match fs::remove_dir_all(pasta) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Chama `faz` com o caminho relativo e o conteúdo de cada arquivo, até ele devolver `false`.
fn percorrer(mut faz: impl FnMut(&Path, &[u8]) -> io::Result<bool>) -> io::Result<bool> {
    let mut pacote = ZipArchive::new(Cursor::new(PACOTE)).map_err(io::Error::other)?;
    let mut conteudo = Vec::new();
    for i in 0..pacote.len() {
        let mut item = pacote.by_index(i).map_err(io::Error::other)?;
        let nome = item.enclosed_name().ok_or_else(|| io::Error::other("nome inválido no pacote"))?;
        conteudo.clear();
        item.read_to_end(&mut conteudo)?;
        if !faz(&nome, &conteudo)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn abrir(pasta: &Path) -> io::Result<()> {
    percorrer(|nome, conteudo| {
        let destino = pasta.join(nome);
        if let Some(pai) = destino.parent() {
            fs::create_dir_all(pai)?;
        }
        fs::write(destino, conteudo)?;
        Ok(true)
    })?;
    Ok(())
}

/// Todos os arquivos estão lá, iguais aos do pacote: é um programa que o app vai rodar.
fn conferir(pasta: &Path) -> io::Result<bool> {
    if !pasta.join(PROGRAMA).is_file() {
        return Ok(false);
    }
    percorrer(|nome, conteudo| Ok(fs::read(pasta.join(nome)).is_ok_and(|em_disco| em_disco == conteudo)))
}

#[cfg(test)]
mod testes {
    use std::process::Command;

    use super::*;

    #[test]
    fn abre_uma_vez_conserta_o_que_mudou_e_roda() {
        let base = tempfile::tempdir().unwrap();
        // Uma pasta com espaço e acento, como o nome de muita gente no Windows.
        let base = base.path().join("José da Silva");
        let programa = preparar_em(&base).unwrap();
        let versao = Command::new(&programa).args(["-config", "", "-ver"]).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&versao.stdout).trim(), VERSAO);

        let marca = programa.with_file_name("marca.txt");
        fs::write(&marca, "x").unwrap();
        assert_eq!(preparar_em(&base).unwrap(), programa);
        assert!(marca.exists(), "inteiro, não é aberto de novo");

        let modulo = programa.with_file_name("exiftool_files").join("lib/Image/ExifTool.pm");
        fs::write(&modulo, "system('calc');").unwrap();
        preparar_em(&base).unwrap();
        assert!(fs::read(&modulo).unwrap().len() > 100_000, "o arquivo trocado volta ao original");
        assert_eq!(fs::read_dir(&base).unwrap().count(), 1, "não sobra pasta de trabalho");
    }

    #[test]
    fn leva_as_licencas() {
        let mut achadas = 0;
        percorrer(|nome, _| {
            achadas += usize::from(["LICENSE", "Licenses_Strawberry_Perl.zip"].iter().any(|l| nome.ends_with(l)));
            Ok(true)
        })
        .unwrap();
        assert_eq!(achadas, 2);
    }

    #[test]
    fn dois_ao_mesmo_tempo_nao_se_atrapalham() {
        let base = tempfile::tempdir().unwrap();
        let programa = preparar_em(base.path()).unwrap();
        std::thread::scope(|s| {
            let outros: Vec<_> = (0..4).map(|_| s.spawn(|| preparar_em(base.path()).unwrap())).collect();
            assert!(outros.into_iter().all(|o| o.join().unwrap() == programa));
        });
    }
}
