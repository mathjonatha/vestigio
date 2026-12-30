//! Põe no executável o ícone e os dados que o Windows mostra em Propriedades, e o que ele
//! precisaria achar instalado.

use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=recursos/vestigio.ico");
    let versao = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let numeros = format!("{},0", versao.replace('.', ","));
    let icone = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default()).join("recursos/vestigio.ico");
    let icone = icone.display().to_string().replace('\\', "/");
    // 0x0416 é português do Brasil; 1200, UTF-16.
    let recurso = format!(
        "#pragma code_page(65001)
1 ICON \"{icone}\"
1 VERSIONINFO
FILEVERSION {numeros}
PRODUCTVERSION {numeros}
BEGIN
  BLOCK \"StringFileInfo\"
  BEGIN
    BLOCK \"041604B0\"
    BEGIN
      VALUE \"ProductName\", \"Vestígio\"
      VALUE \"FileDescription\", \"Vestígio\"
      VALUE \"FileVersion\", \"{versao}\"
      VALUE \"ProductVersion\", \"{versao}\"
      VALUE \"OriginalFilename\", \"vestigio.exe\"
      VALUE \"LegalCopyright\", \"GPL-3.0\"
    END
  END
  BLOCK \"VarFileInfo\"
  BEGIN
    VALUE \"Translation\", 0x0416, 1200
  END
END
"
    );
    let destino = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("vestigio.rc");
    fs::write(&destino, recurso).expect("o arquivo de recursos não pôde ser gravado");
    embed_resource::compile(&destino, embed_resource::NONE).manifest_required().expect("o ícone não pôde ser posto no executável");
    sem_redistribuivel();
}

/// O `VCRUNTIME140.dll` vem do "Visual C++ Redistributable", que um Windows recém-instalado
/// não tem: sem ele o app nem abre. Esta parte vai dentro do executável; o resto do C
/// (`ucrtbase.dll`) é do próprio Windows 10 e 11.
fn sem_redistribuivel() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let pasta = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default()).join("crt");
    fs::create_dir_all(&pasta).expect("a pasta da biblioteca vazia não pôde ser criada");
    // O Rust pede a `msvcrt.lib` pelo nome: esta, vazia, é achada antes da de verdade.
    fs::write(pasta.join("msvcrt.lib"), b"!<arch>\n").expect("a biblioteca vazia não pôde ser gravada");
    println!("cargo:rustc-link-search=native={}", pasta.display());
    for fora in
        ["vcruntime.lib", "vcruntimed.lib", "libvcruntimed.lib", "msvcrt.lib", "msvcrtd.lib", "libcmtd.lib", "libucrt.lib", "libucrtd.lib"]
    {
        println!("cargo:rustc-link-arg=/NODEFAULTLIB:{fora}");
    }
    for dentro in ["libcmt.lib", "libvcruntime.lib", "ucrt.lib"] {
        println!("cargo:rustc-link-arg=/DEFAULTLIB:{dentro}");
    }
}
