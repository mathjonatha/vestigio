//! A lista de arquivos: busca, filtro e ordem, e a entrada de pastas.

use std::collections::HashSet;
use std::path::PathBuf;

use design_system::prelude::CampoTexto;

use super::{Estado, Item, Situacao};
use crate::servicos::Pedido;
use crate::servicos::varredura::{MAXIMO, Passo, Varredura};

/// Na ordem das opções da tela.
pub const FILTROS: [&str; 3] = ["Todos", "Com alertas", "Com falhas"];
pub const ORDENS: [&str; 3] = ["Ordem de entrada", "Nome", "Mais alertas primeiro"];

pub struct Lista {
    pub busca: CampoTexto,
    pub filtro: usize,
    pub ordem: usize,
    /// O que a última varredura não pôde fazer.
    pub aviso: Option<String>,
    pub(super) varredura: Option<Varredura>,
}

impl Default for Lista {
    fn default() -> Self {
        Self { busca: CampoTexto::novo(200), filtro: 0, ordem: 0, aviso: None, varredura: None }
    }
}

impl Item {
    fn alertas(&self) -> usize {
        match &self.situacao {
            Situacao::Pronto(r) => r.laudo.alertas.len(),
            _ => 0,
        }
    }

    /// Falhou inteiro ou em parte.
    fn com_falha(&self) -> bool {
        match &self.situacao {
            Situacao::Pronto(r) => !r.laudo.falhas.is_empty(),
            Situacao::Falhou(_) => true,
            Situacao::Analisando | Situacao::Cancelado => false,
        }
    }
}

impl Estado {
    /// Os itens que a lista mostra, na ordem dela.
    pub fn visiveis(&self) -> Vec<usize> {
        let busca = self.lista.busca.texto().to_lowercase();
        let mut indices: Vec<usize> = (0..self.itens.len())
            .filter(|&i| {
                let item = &self.itens[i];
                let passa = match self.lista.filtro {
                    1 => item.alertas() > 0,
                    2 => item.com_falha(),
                    _ => true,
                };
                passa && (busca.is_empty() || item.nome().to_lowercase().contains(&busca))
            })
            .collect();
        match self.lista.ordem {
            1 => indices.sort_by_cached_key(|&i| self.itens[i].nome().to_lowercase()),
            2 => indices.sort_by_key(|&i| std::cmp::Reverse(self.itens[i].alertas())),
            _ => {}
        }
        indices
    }

    /// Seleciona o vizinho do atual na lista visível: `passo` é -1 ou 1.
    pub fn mover_selecao(&mut self, passo: isize) {
        let visiveis = self.visiveis();
        let atual = self.selecionado.and_then(|s| visiveis.iter().position(|&i| i == s));
        let novo = match atual {
            Some(posicao) => posicao.saturating_add_signed(passo).min(visiveis.len().saturating_sub(1)),
            None => 0,
        };
        if let Some(&indice) = visiveis.get(novo) {
            self.selecionar(indice);
        }
    }

    pub fn varrendo(&self) -> bool {
        self.lista.varredura.is_some()
    }

    pub(super) fn procurar_nas_pastas(&mut self, pastas: Vec<PathBuf>) {
        // Uma varredura de cada vez: a anterior para.
        if let Some(anterior) = self.lista.varredura.take() {
            anterior.cancelar();
        }
        self.lista.aviso = None;
        let avisar = self.avisar.clone();
        self.lista.varredura = Some(Varredura::iniciar(pastas, MAXIMO, move || avisar()));
    }

    /// Para a varredura e as análises que ainda não terminaram.
    pub fn parar(&mut self) {
        if let Some(varredura) = self.lista.varredura.take() {
            varredura.cancelar();
            let aviso = "A procura nas pastas foi parada: adicione a pasta de novo para incluir o resto. O que já está \
                         na lista não é refeito.";
            self.lista.aviso = Some(aviso.into());
        }
        for indice in 0..self.itens.len() {
            self.cancelar(indice);
        }
    }

    /// Volta a analisar os que foram cancelados; os prontos ficam como estão.
    pub fn retomar(&mut self) {
        let mut pedidos = Vec::new();
        for indice in 0..self.itens.len() {
            if matches!(self.itens[indice].situacao, Situacao::Cancelado) {
                pedidos.push(self.pedir(indice));
            }
        }
        self.analise.iniciar(pedidos);
    }

    /// Recebe o que a varredura achou.
    pub(super) fn receber_varredura(&mut self) {
        while let Some(passo) = self.lista.varredura.as_ref().and_then(Varredura::proximo) {
            match passo {
                Passo::Achados(caminhos) => self.incluir(caminhos),
                Passo::Fim { cortada, ilegiveis } => {
                    self.lista.varredura = None;
                    let mut avisos = Vec::new();
                    if cortada {
                        avisos.push(format!("Só os primeiros {MAXIMO} arquivos entraram."));
                    }
                    if ilegiveis > 0 {
                        avisos.push(format!("{ilegiveis} pasta(s) não puderam ser lidas."));
                    }
                    self.lista.aviso = (!avisos.is_empty()).then(|| avisos.join(" "));
                }
            }
        }
    }

    /// Põe arquivos no fim da lista e começa a análise dos novos, sem trocar a seleção.
    pub(super) fn incluir(&mut self, caminhos: Vec<PathBuf>) {
        let mut presentes: HashSet<PathBuf> = self.itens.iter().map(|i| i.caminho.clone()).collect();
        let mut novos: Vec<Pedido> = Vec::new();
        for caminho in caminhos {
            if presentes.insert(caminho.clone()) {
                self.itens.push(Item::novo(caminho, Situacao::Analisando));
                novos.push(self.pedir(self.itens.len() - 1));
            }
        }
        self.analise.iniciar(novos);
        if self.selecionado.is_none() && !self.itens.is_empty() {
            self.selecionar(0);
        }
    }
}

#[cfg(test)]
mod testes {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::servicos::Analise;

    fn estado() -> Estado {
        Estado::novo(Analise::com(|| {}, |c, _| Err(format!("sem análise: {}", c.display()))))
    }

    #[test]
    fn busca_filtro_e_ordem() {
        let mut e = estado();
        e.itens = vec![
            Item::novo("C:\\p\\Zebra.pdf".into(), Situacao::Cancelado),
            Item::novo("C:\\p\\ata.pdf".into(), Situacao::Falhou("x".into())),
            Item::novo("C:\\p\\mapa.pdf".into(), Situacao::Analisando),
        ];
        assert_eq!(e.visiveis(), [0, 1, 2]);
        e.lista.ordem = 1;
        assert_eq!(e.visiveis(), [1, 2, 0]);
        e.lista.filtro = 2;
        assert_eq!(e.visiveis(), [1]);
        e.lista.filtro = 0;
        e.lista.busca.definir("ZE");
        assert_eq!(e.visiveis(), [0]);
    }

    #[test]
    fn as_setas_andam_pela_lista_visivel() {
        let mut e = estado();
        e.itens = ["c", "a", "b"].map(|n| Item::novo(n.into(), Situacao::Cancelado)).into();
        e.lista.ordem = 1;
        e.mover_selecao(1);
        assert_eq!(e.selecionado, Some(1));
        e.mover_selecao(1);
        assert_eq!(e.selecionado, Some(2));
        e.mover_selecao(5);
        assert_eq!(e.selecionado, Some(0));
        e.mover_selecao(-1);
        assert_eq!(e.selecionado, Some(2));
    }

    #[test]
    fn uma_pasta_entra_inteira_e_parar_cancela() {
        let pasta = tempfile::tempdir().unwrap();
        for i in 0..150 {
            std::fs::write(pasta.path().join(format!("{i:03}.txt")), "x").unwrap();
        }
        let mut e = estado();
        e.adicionar([pasta.path().display().to_string()]);
        assert!(e.varrendo());
        let prazo = Instant::now() + Duration::from_secs(20);
        while e.varrendo() || e.analisando() > 0 {
            e.receber();
            assert!(Instant::now() < prazo);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!((e.itens.len(), e.selecionado), (150, Some(0)));
        e.parar();
        assert!(!e.varrendo());

        // Parados alguns, "Retomar" pede só eles.
        e.itens[0].situacao = Situacao::Cancelado;
        e.itens[1].situacao = Situacao::Cancelado;
        e.retomar();
        assert_eq!((e.analisando(), e.cancelados()), (2, 0));
    }
}
