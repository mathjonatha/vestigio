//! Compila o CUI (vendor/cui) com o backend Win32. As flags seguem o CMakeLists original.

use std::path::{Path, PathBuf};

/// Partes opcionais que não usamos: texto árabe e renderizadores de GPU.
const FORA: [&str; 4] = ["cui_bidi.c", "cui_shape.c", "cui_render_d3d12.c", "cui_render_vulkan.c"];

/// Textos em inglês fixos no C, trocados numa cópia em OUT_DIR. `vendor/` nunca é editado.
/// Se uma atualização do CUI mudar o texto, a compilação falha e mostra qual foi.
const TRADUCOES: &[(&str, &str, &str)] = &[
    ("cui_pickers.c", "\"Release to add\"", "\"Solte para adicionar\""),
    ("cui_pickers.c", "\"%d file%s added\"", "\"%d arquivo%s na lista\""),
    ("cui_pickers.c", "\"That file type is not supported\"", "\"Este tipo de arquivo não é aceito\""),
    ("cui_extras.c", "recent ? \"Copied\" : \"Copy\"", "recent ? \"Copiado\" : \"Copiar\""),
    ("cui_overlay.c", "bo.tooltip = \"Close\"", "bo.tooltip = \"Fechar\""),
    ("cui_widgets.c", "bo.tooltip = \"Dismiss\"", "bo.tooltip = \"Dispensar\""),
    ("cui_actions.c", "\"More options\"", "\"Outras opções\""),
    ("cui_diff.c", "\"%d unchanged line%s\"", "\"%d linha%s sem mudança\""),
    ("cui_diff.c", "\"Not enough memory to compare these texts\"", "\"Falta memória para comparar os textos\""),
    ("cui_diff.c", "\"Both texts are empty\"", "\"Os dois textos estão vazios\""),
    ("cui_diff.c", "\"No newline at end of file\"", "\"Sem quebra de linha no fim\""),
];

fn main() {
    let cui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/cui");
    println!("cargo:rerun-if-changed={}", cui.display());
    println!("cargo:rerun-if-changed=src/layout.c");
    assert_eq!(std::env::var("CARGO_CFG_TARGET_OS").as_deref(), Ok("windows"), "o app é só para Windows");

    let mut build = cc::Build::new();
    build
        .include(cui.join("include"))
        .include(cui.join("src"))
        .define("_CRT_SECURE_NO_WARNINGS", None)
        .warnings(false)
        .flag_if_supported("/utf-8")
        .flag_if_supported("/Gy")
        .flag_if_supported("/Gw")
        .file("src/layout.c");
    for pasta in ["src", "src/render", "src/platform"] {
        build.files(fontes(&cui.join(pasta)).into_iter().map(traduzir));
    }
    build.compile("cui");

    for lib in ["advapi32", "user32", "gdi32", "opengl32", "shell32", "imm32", "dwmapi", "comdlg32", "ole32"] {
        println!("cargo:rustc-link-lib={lib}");
    }
}

fn fontes(pasta: &Path) -> Vec<PathBuf> {
    let mut arquivos: Vec<_> = std::fs::read_dir(pasta)
        .unwrap_or_else(|e| panic!("não foi possível ler {}: {e}", pasta.display()))
        .map(|e| e.expect("entrada ilegível").path())
        .filter(|p| p.extension().is_some_and(|x| x == "c"))
        .filter(|p| !FORA.iter().any(|f| p.ends_with(f)))
        .collect();
    arquivos.sort();
    arquivos
}

fn traduzir(fonte: PathBuf) -> PathBuf {
    let nome = fonte.file_name().and_then(|n| n.to_str()).expect("nome inválido").to_owned();
    let trocas: Vec<_> = TRADUCOES.iter().filter(|(arquivo, ..)| *arquivo == nome).collect();
    if trocas.is_empty() {
        return fonte;
    }
    let mut texto = std::fs::read_to_string(&fonte).expect("fonte ilegível");
    for (_, en, pt) in trocas {
        assert!(texto.contains(en), "{nome}: o texto {en} mudou no CUI; revise TRADUCOES");
        texto = texto.replace(en, pt);
    }
    let copia = PathBuf::from(std::env::var("OUT_DIR").expect("sem OUT_DIR")).join(nome);
    std::fs::write(&copia, texto).expect("não foi possível gravar a cópia traduzida");
    copia
}
