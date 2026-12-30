//! O que o usuário abriu no laudo e para onde pediu para ir.

use std::collections::HashSet;
use std::sync::Arc;

use design_system::prelude::Revelar;
use lugares::Posicao;

use crate::figuras::Figuras;
use crate::mapa::MapaDoLaudo;
use crate::servicos::historico::Busca;
use crate::visor_bytes::VisorDeBytes;

pub struct VistaLaudo {
    /// Textos expandidos e listas abertas por inteiro. A chave leva o caminho do laudo.
    pub abertos: HashSet<String>,
    pub revelar: Revelar,
    /// Largura da parte que rola, sem a lateral e sem o sumário.
    pub largura: f32,
    pub figuras: Figuras,
    pub mapa: MapaDoLaudo,
    /// O lugar que o usuário pediu para ver num site, à espera da confirmação.
    pub mapa_na_internet: Option<Posicao>,
    /// O usuário pediu uma procura neste computador.
    pub quer_procurar: Option<Busca>,
    /// Ela está em andamento para o arquivo na tela.
    pub procurando: bool,
    /// A aba "Bytes": que parte do arquivo está à vista.
    pub bytes: VisorDeBytes,
    /// O usuário quer refazer o laudo da tela.
    pub quer_refazer: bool,
    /// O arquivo cuja pasta não pôde ser aberta.
    pub sem_pasta: Option<String>,
    /// Por que o laudo na tela não foi refeito.
    pub aviso: Option<String>,
    /// Acorda a janela quando as figuras chegam.
    pub avisar: Arc<dyn Fn() + Send + Sync>,
}

impl Default for VistaLaudo {
    fn default() -> Self {
        Self {
            abertos: HashSet::new(),
            revelar: Revelar::default(),
            largura: 860.0,
            figuras: Figuras::default(),
            mapa: MapaDoLaudo::default(),
            mapa_na_internet: None,
            quer_procurar: None,
            procurando: false,
            bytes: VisorDeBytes::default(),
            quer_refazer: false,
            sem_pasta: None,
            aviso: None,
            avisar: Arc::new(|| {}),
        }
    }
}

impl VistaLaudo {
    /// Esquece o que estava aberto, ao trocar a lista de arquivos.
    pub fn limpar(&mut self) {
        self.abertos.clear();
        self.revelar = Revelar::default();
    }

    pub fn alternar(&mut self, chave: &str) {
        if !self.abertos.remove(chave) {
            self.abertos.insert(chave.to_owned());
        }
    }
}
