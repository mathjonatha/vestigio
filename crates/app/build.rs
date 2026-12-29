//! Põe no executável o ícone e os dados que o Windows mostra em Propriedades.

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
}
