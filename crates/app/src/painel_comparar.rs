//! O estado da tela "Comparar".

use std::path::PathBuf;

use design_system::prelude::{CampoTexto, Textura};

use crate::servicos::comparar::{Comparador, Feita};

pub struct PainelComparar {
    pub aberto: bool,
    /// A e B.
    pub lados: [Option<PathBuf>; 2],
    /// O lado que espera a escolha na lista.
    pub escolhendo: Option<usize>,
    pub busca: CampoTexto,
    pub andando: bool,
    pub resultado: Option<Result<Box<Feita>, String>>,
    pub todos_os_metadados: bool,
    /// "Partes do arquivo" está aberta.
    pub ver_partes: bool,
    /// O divisor das imagens, de 0 a 1.
    pub divisor: f32,
    /// As imagens dos dois lados, criadas na primeira vez que aparecem.
    pub texturas: Vec<Textura>,
    pub exportando: bool,
    pub exportado: Option<Result<PathBuf, String>>,
    pub(crate) comparador: Option<Comparador>,
}

impl Default for PainelComparar {
    fn default() -> Self {
        Self {
            aberto: false,
            lados: [None, None],
            escolhendo: None,
            busca: CampoTexto::novo(200),
            andando: false,
            resultado: None,
            todos_os_metadados: false,
            ver_partes: false,
            divisor: 0.5,
            texturas: Vec::new(),
            exportando: false,
            exportado: None,
            comparador: None,
        }
    }
}
