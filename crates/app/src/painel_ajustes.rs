//! O estado de "Configurações": o tema e o ExifTool, guardados na pasta do app.

use std::path::PathBuf;

use design_system::janela::{Tema, pedir_tema};
use mcp::{Ajustes, Armazem};

/// Na ordem das opções da tela.
pub const TEMAS: [(&str, Tema, &str); 3] =
    [("Do Windows", Tema::Sistema, ""), ("Claro", Tema::Claro, "claro"), ("Escuro", Tema::Escuro, "escuro")];

#[derive(Default)]
pub struct PainelAjustes {
    pub aberto: bool,
    pub ajustes: Ajustes,
    pub erro: Option<String>,
    armazem: Option<Armazem>,
}

impl PainelAjustes {
    /// Lê o que está guardado e já aplica.
    pub fn abrir_de(&mut self, armazem: Armazem) {
        self.ajustes = armazem.ajustes();
        self.armazem = Some(armazem);
        self.aplicar();
    }

    pub fn tema(&self) -> usize {
        TEMAS.iter().position(|(_, _, nome)| *nome == self.ajustes.tema).unwrap_or(0)
    }

    pub fn escolher_tema(&mut self, indice: usize) {
        let Some((_, _, nome)) = TEMAS.get(indice) else { return };
        self.ajustes.tema = (*nome).to_owned();
        self.gravar();
    }

    pub fn atualizar_sozinho(&mut self, ligado: bool) {
        self.ajustes.nao_atualizar = !ligado;
        self.gravar();
    }

    /// `None` volta a procurar nos lugares conhecidos. Só um `ExifTool.exe` é aceito: é um
    /// programa que vai rodar sobre os arquivos analisados.
    pub fn escolher_exiftool(&mut self, caminho: Option<PathBuf>) {
        if let Some(c) = &caminho
            && !e_o_exiftool(c)
        {
            self.erro = Some("Escolha o arquivo ExifTool.exe, num disco deste computador.".into());
            return;
        }
        self.ajustes.exiftool = caminho;
        self.gravar();
    }

    fn gravar(&mut self) {
        self.erro = None;
        if let Some(armazem) = &self.armazem
            && let Err(e) = armazem.gravar_ajustes(&self.ajustes)
        {
            self.erro = Some(format!("A preferência vale agora, mas não pôde ser guardada: {e}"));
        }
        self.aplicar();
    }

    fn aplicar(&self) {
        pedir_tema(TEMAS[self.tema()].1);
        isolamento::definir_exiftool(self.ajustes.exiftool.clone());
    }
}

fn e_o_exiftool(caminho: &std::path::Path) -> bool {
    let nome = caminho.file_name().is_some_and(|n| n.eq_ignore_ascii_case("ExifTool.exe"));
    nome && caminho.is_absolute() && !caminho.to_string_lossy().starts_with(r"\\") && caminho.is_file()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn guarda_o_tema_e_so_aceita_o_exiftool() {
        let pasta = tempfile::tempdir().unwrap();
        let armazem = Armazem::em(pasta.path());
        let mut painel = PainelAjustes::default();
        painel.abrir_de(armazem.clone());
        painel.escolher_tema(2);
        let outro = pasta.path().join("outro.exe");
        std::fs::write(&outro, "x").unwrap();
        painel.escolher_exiftool(Some(outro));
        assert!(painel.erro.is_some() && painel.ajustes.exiftool.is_none());
        let certo = pasta.path().join("exiftool.exe");
        std::fs::write(&certo, "x").unwrap();
        painel.escolher_exiftool(Some(certo.clone()));
        assert_eq!(armazem.ajustes(), Ajustes { tema: "escuro".into(), exiftool: Some(certo), nao_atualizar: false });
        painel.escolher_exiftool(None);
        assert_eq!((armazem.ajustes().exiftool, painel.tema()), (None, 2));
    }
}
