//! Estado do app. As telas leem daqui e chamam os métodos; não guardam nada próprio.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use isolamento::Cancelamento;

use crate::painel_ajustes::PainelAjustes;
use crate::painel_atualizacao::PainelAtualizacao;
use crate::painel_casos::PainelCasos;
use crate::painel_comparar::PainelComparar;
use crate::painel_exportacao::PainelExportacao;
use crate::painel_ia::PainelIa;
use crate::servicos::historico::{Busca, Historico};
use crate::servicos::{Analise, Pedido, Resultado};
use crate::vista_laudo::VistaLaudo;

mod casos;
mod comparar;
mod historico;
mod lista;

pub use comparar::LinhaDeMetadado;
pub use lista::{FILTROS, Lista, ORDENS};

pub struct Estado {
    pub casos: PainelCasos,
    pub comparar: PainelComparar,
    pub lista: Lista,
    pub ajustes: PainelAjustes,
    pub atualizacao: PainelAtualizacao,
    pub historico: Historico,
    /// O item que espera o usuário confirmar a leitura do histórico.
    pub historico_a_confirmar: Option<(Busca, u64)>,
    /// Itens com a procura em andamento.
    pub procurando: HashSet<u64>,
    /// Acorda a janela quando uma thread de fundo tem novidade.
    pub avisar: Arc<dyn Fn() + Send + Sync>,
    pub itens: Vec<Item>,
    pub selecionado: Option<usize>,
    pub aba: usize,
    pub lateral_aberta: bool,
    /// Na janela estreita, a lateral aberta por cima do conteúdo.
    pub gaveta: bool,
    pub ia: PainelIa,
    pub exportacao: PainelExportacao,
    pub vista: VistaLaudo,
    analise: Analise,
    pedidos: u64,
}

/// Os destinos do app. A lateral mostra todos menos os ajustes, que ficam na barra do topo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tela {
    Arquivos,
    Comparar,
    Casos,
    Exportar,
    ConectarIa,
    Ajustes,
}

pub struct Item {
    pub caminho: PathBuf,
    pub situacao: Situacao,
    /// Número do pedido em vigor. Resultado de outro pedido é descartado.
    pedido: u64,
    cancelamento: Cancelamento,
    /// O laudo de antes, enquanto é refeito: volta se a nova análise não terminar.
    anterior: Option<Box<Resultado>>,
    /// Por que a última análise não substituiu o laudo na tela.
    pub aviso: Option<String>,
}

pub enum Situacao {
    Analisando,
    Pronto(Box<Resultado>),
    Falhou(String),
    Cancelado,
}

impl Item {
    /// Muda a cada pedido de análise: identifica o item enquanto ele não é refeito.
    pub fn id(&self) -> u64 {
        self.pedido
    }

    /// Um arquivo na lista, ainda sem pedido de análise.
    pub fn novo(caminho: PathBuf, situacao: Situacao) -> Self {
        Self { caminho, situacao, pedido: 0, cancelamento: Cancelamento::default(), anterior: None, aviso: None }
    }

    pub fn nome(&self) -> String {
        self.caminho.file_name().unwrap_or(self.caminho.as_os_str()).to_string_lossy().into_owned()
    }
}

impl Estado {
    pub fn novo(analise: Analise) -> Self {
        Self {
            casos: PainelCasos::default(),
            comparar: PainelComparar::default(),
            lista: Lista::default(),
            ajustes: PainelAjustes::default(),
            atualizacao: PainelAtualizacao::default(),
            historico: Historico::default(),
            historico_a_confirmar: None,
            procurando: HashSet::new(),
            avisar: Arc::new(|| {}),
            itens: Vec::new(),
            selecionado: None,
            aba: 0,
            lateral_aberta: true,
            gaveta: false,
            ia: PainelIa::default(),
            exportacao: PainelExportacao::default(),
            vista: VistaLaudo::default(),
            analise,
            pedidos: 0,
        }
    }

    /// Põe os arquivos na lista e começa a análise; as pastas são percorridas antes. Um
    /// arquivo que já está na lista só é selecionado.
    pub fn adicionar(&mut self, caminhos: impl IntoIterator<Item = String>) {
        let (pastas, arquivos): (Vec<PathBuf>, Vec<PathBuf>) = caminhos.into_iter().map(PathBuf::from).partition(|c| c.is_dir());
        if !pastas.is_empty() {
            self.fechar_paineis();
            self.procurar_nas_pastas(pastas);
        }
        let Some(ultimo) = arquivos.last().cloned() else { return };
        self.incluir(arquivos);
        if let Some(indice) = self.posicao(&ultimo) {
            self.selecionar(indice);
        }
    }

    /// Mostra o arquivo, saindo de "Conectar IA" se for o caso.
    pub fn selecionar(&mut self, indice: usize) {
        self.selecionado = Some(indice);
        self.fechar_paineis();
    }

    /// A tela que está à vista.
    pub fn tela(&self) -> Tela {
        match () {
            () if self.ajustes.aberto => Tela::Ajustes,
            () if self.comparar.aberto => Tela::Comparar,
            () if self.casos.aberto => Tela::Casos,
            () if self.exportacao.aberto => Tela::Exportar,
            () if self.ia.aberto => Tela::ConectarIa,
            () => Tela::Arquivos,
        }
    }

    pub fn ir_para(&mut self, tela: Tela) {
        match tela {
            Tela::Arquivos => self.fechar_paineis(),
            Tela::Comparar => self.abrir_comparacao(),
            Tela::Casos => self.abrir_painel_casos(),
            Tela::Exportar => self.abrir_exportacao(),
            Tela::ConectarIa => self.abrir_ia(),
            Tela::Ajustes => self.abrir_ajustes(),
        }
    }

    /// Volta ao arquivo selecionado.
    pub fn fechar_paineis(&mut self) {
        self.gaveta = false;
        self.ia.aberto = false;
        self.exportacao.aberto = false;
        self.casos.aberto = false;
        self.comparar.aberto = false;
        self.ajustes.aberto = false;
    }

    /// Reinicia para a versão nova; se há laudos fora de um caso, pergunta antes.
    pub fn pedir_reinicio(&mut self) {
        if self.itens.is_empty() || self.casos.atual.is_some() {
            self.atualizacao.reiniciar();
        } else {
            self.atualizacao.confirmar = true;
        }
    }

    pub fn abrir_ajustes(&mut self) {
        self.fechar_paineis();
        self.ajustes.aberto = true;
    }

    pub fn abrir_ia(&mut self) {
        self.fechar_paineis();
        self.ia.abrir();
    }

    /// Os itens que já têm laudo.
    pub fn prontos(&self) -> impl Iterator<Item = (&Item, &Resultado)> {
        self.itens.iter().filter_map(|i| match &i.situacao {
            Situacao::Pronto(r) => Some((i, &**r)),
            _ => None,
        })
    }

    /// Abre "Exportar laudo" com o arquivo atual marcado ou, se ele não tem laudo, todos.
    pub fn abrir_exportacao(&mut self) {
        let atual = self.item_atual().filter(|i| matches!(i.situacao, Situacao::Pronto(_))).map(Item::id);
        let marcados = match atual {
            Some(id) => [id].into(),
            None => self.prontos().map(|(i, _)| i.id()).collect(),
        };
        self.fechar_paineis();
        self.exportacao.abrir(marcados);
        if let Some((_, nome)) = &self.casos.atual {
            self.exportacao.caso.definir(nome);
        }
    }

    /// Exporta os laudos marcados, na ordem da lista.
    pub fn exportar(&mut self) {
        let laudos: Vec<_> =
            self.prontos().filter(|(i, _)| self.exportacao.marcados.contains(&i.id())).map(|(_, r)| r.laudo.clone()).collect();
        self.exportacao.pedir(laudos);
    }

    /// Recebe o que ficou pronto desde o último quadro.
    pub fn receber(&mut self) {
        self.ia.receber();
        self.atualizacao.receber();
        self.exportacao.receber();
        self.receber_varredura();
        self.receber_comparacao();
        self.receber_historico();
        while let Some((pedido, resultado)) = self.analise.proximo() {
            // Removido, cancelado ou pedido de novo: o resultado antigo não vale mais.
            let esperado = |i: &Item| i.pedido == pedido && matches!(i.situacao, Situacao::Analisando);
            let Some(indice) = self.itens.iter().position(esperado) else {
                continue;
            };
            let item = &mut self.itens[indice];
            item.situacao = match (resultado, item.anterior.take()) {
                (Ok(r), _) => Situacao::Pronto(Box::new(r)),
                (Err(motivo), Some(antes)) => {
                    item.aviso = Some(motivo);
                    Situacao::Pronto(antes)
                }
                (Err(motivo), None) => Situacao::Falhou(motivo),
            };
            self.guardar_no_caso(indice);
        }
    }

    /// Interrompe a análise em andamento ou na fila. O arquivo continua na lista.
    pub fn cancelar(&mut self, indice: usize) {
        if let Some(item) = self.itens.get_mut(indice)
            && matches!(item.situacao, Situacao::Analisando)
        {
            item.cancelamento.cancelar();
            item.situacao = item.anterior.take().map_or(Situacao::Cancelado, Situacao::Pronto);
        }
    }

    pub fn analisar_de_novo(&mut self, indice: usize) {
        if self.itens.get(indice).is_some_and(|i| !matches!(i.situacao, Situacao::Analisando)) {
            let pedido = self.pedir(indice);
            self.analise.iniciar(vec![pedido]);
        }
    }

    /// Tira o arquivo da lista, cancelando a análise dele. O arquivo no disco não é tocado.
    pub fn remover(&mut self, indice: usize) {
        if indice >= self.itens.len() {
            return;
        }
        self.itens.remove(indice).cancelamento.cancelar();
        // A seleção continua no mesmo arquivo; se era o removido, passa para o vizinho.
        self.selecionado = self.selecionado.and_then(|atual| {
            let novo = if atual > indice { atual - 1 } else { atual };
            Some(novo.min(self.itens.len().checked_sub(1)?))
        });
    }

    pub fn item_atual(&self) -> Option<&Item> {
        self.itens.get(self.selecionado?)
    }

    pub fn analisando(&self) -> usize {
        self.itens.iter().filter(|i| matches!(i.situacao, Situacao::Analisando)).count()
    }

    pub fn cancelados(&self) -> usize {
        self.itens.iter().filter(|i| matches!(i.situacao, Situacao::Cancelado)).count()
    }

    /// Numera um novo pedido para o item, que passa a estar em análise.
    fn pedir(&mut self, indice: usize) -> Pedido {
        self.pedidos += 1;
        let item = &mut self.itens[indice];
        item.pedido = self.pedidos;
        item.cancelamento = Cancelamento::default();
        item.aviso = None;
        if let Situacao::Pronto(antes) = std::mem::replace(&mut item.situacao, Situacao::Analisando) {
            item.anterior = Some(antes);
        }
        Pedido { numero: item.pedido, caminho: item.caminho.clone(), cancelamento: item.cancelamento.clone() }
    }

    fn posicao(&self, caminho: &Path) -> Option<usize> {
        self.itens.iter().position(|i| i.caminho == caminho)
    }
}

#[cfg(test)]
mod testes_de_arquivo_que_some {
    use std::time::{Duration, Instant};

    use super::*;

    fn esperar(e: &mut Estado) {
        let inicio = Instant::now();
        while e.analisando() > 0 && inicio.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(2));
            e.receber();
        }
    }

    /// Analisar de novo um arquivo que sumiu, ou cancelar, mantém o laudo que havia.
    #[test]
    fn o_laudo_nao_se_perde_quando_a_nova_analise_nao_termina() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("a.txt");
        std::fs::write(&caminho, "x").unwrap();
        let analise = Analise::com(
            || {},
            |c, _| {
                let laudo = nucleo::analisar(c).map_err(|e| e.to_string())?;
                Ok(Resultado { json: String::new(), laudo, salvo_em: None })
            },
        );
        let mut e = Estado::novo(analise);
        e.adicionar([caminho.display().to_string()]);
        esperar(&mut e);
        std::fs::remove_file(&caminho).unwrap();
        e.analisar_de_novo(0);
        esperar(&mut e);
        assert!(matches!(e.itens[0].situacao, Situacao::Pronto(_)));
        assert!(e.itens[0].aviso.as_deref().unwrap().contains("não está mais nesse lugar"), "{:?}", e.itens[0].aviso);
        e.analisar_de_novo(0);
        assert!(e.itens[0].aviso.is_none());
        e.cancelar(0);
        assert!(matches!(e.itens[0].situacao, Situacao::Pronto(_)));
    }
}

#[cfg(test)]
mod testes {
    use std::sync::Mutex;
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::time::Duration;

    use super::*;

    const PRAZO: Duration = Duration::from_secs(20);

    /// Um estado cuja "análise" só termina quando o teste manda.
    struct Bancada {
        estado: Estado,
        liberar: Sender<()>,
        /// Uma mensagem por análise terminada, já entregue ao estado.
        entregues: Receiver<()>,
        /// Se cada análise começou já cancelada.
        comecos: Receiver<bool>,
    }

    impl Bancada {
        fn nova() -> Self {
            let (liberar, portao) = channel::<()>();
            let (entregue, entregues) = channel();
            let (comeco, comecos) = channel();
            let portao = Mutex::new(portao);
            let analise = Analise::com(
                move || entregue.send(()).unwrap(),
                move |caminho, cancelamento| {
                    comeco.send(cancelamento.cancelado()).unwrap();
                    portao.lock().unwrap().recv().map_err(|e| e.to_string())?;
                    Err(format!("terminou {}", caminho.display()))
                },
            );
            Self { estado: Estado::novo(analise), liberar, entregues, comecos }
        }

        fn adicionar(&mut self, nomes: &[&str]) {
            self.estado.adicionar(nomes.iter().map(|n| n.to_string()));
        }

        /// Deixa uma análise terminar e entrega o resultado ao estado.
        fn concluir(&mut self) {
            self.liberar.send(()).unwrap();
            self.entregues.recv_timeout(PRAZO).unwrap();
            self.estado.receber();
        }

        fn nomes(&self) -> Vec<String> {
            self.estado.itens.iter().map(Item::nome).collect()
        }
    }

    #[test]
    fn remover_mantem_a_selecao_no_mesmo_arquivo() {
        let mut b = Bancada::nova();
        b.adicionar(&["a", "b", "c", "d"]);
        b.estado.selecionado = Some(2);

        b.estado.remover(0);
        assert_eq!((b.nomes(), b.estado.selecionado), (vec!["b".into(), "c".into(), "d".into()], Some(1)));
        b.estado.remover(2);
        assert_eq!(b.estado.selecionado, Some(1));
        // Removido o selecionado, que era o último: passa para o anterior.
        b.estado.remover(1);
        assert_eq!(b.estado.selecionado, Some(0));
        b.estado.remover(0);
        assert_eq!(b.estado.selecionado, None);
        b.estado.remover(0);
        assert!(b.estado.itens.is_empty());
    }

    #[test]
    fn remover_cancela_a_analise() {
        let mut b = Bancada::nova();
        b.adicionar(&["a"]);
        let cancelamento = b.estado.itens[0].cancelamento.clone();
        b.estado.remover(0);
        assert!(cancelamento.cancelado());
        b.concluir();
        assert!(b.estado.itens.is_empty());
    }

    #[test]
    fn resultado_de_item_removido_nao_vale_para_o_adicionado_de_novo() {
        let mut b = Bancada::nova();
        b.adicionar(&["a"]);
        b.estado.remover(0);
        b.adicionar(&["a"]);

        // Uma das duas threads termina primeiro, e não dá para escolher qual.
        b.concluir();
        b.concluir();
        assert!(matches!(&b.estado.itens[0].situacao, Situacao::Falhou(m) if m == "terminou a"));
    }

    #[test]
    fn resultado_antigo_e_descartado() {
        let mut b = Bancada::nova();
        b.adicionar(&["a"]);
        // O primeiro resultado já está no canal quando o item é trocado.
        b.liberar.send(()).unwrap();
        b.entregues.recv_timeout(PRAZO).unwrap();
        b.estado.remover(0);
        b.adicionar(&["a"]);
        b.estado.receber();
        assert!(matches!(b.estado.itens[0].situacao, Situacao::Analisando));
        b.concluir();
        assert!(matches!(b.estado.itens[0].situacao, Situacao::Falhou(_)));
    }

    #[test]
    fn cancelar_vale_para_quem_roda_e_para_quem_espera() {
        let mut b = Bancada::nova();
        b.adicionar(&["a", "b", "c"]);
        assert!(!b.comecos.recv_timeout(PRAZO).unwrap());
        assert!(!b.comecos.recv_timeout(PRAZO).unwrap());
        for i in 0..3 {
            b.estado.cancelar(i);
        }
        assert_eq!((b.estado.analisando(), b.estado.cancelados()), (0, 3));

        b.concluir();
        // O que estava na fila já começa cancelado.
        assert!(b.comecos.recv_timeout(PRAZO).unwrap());
        b.concluir();
        b.concluir();
        assert_eq!(b.estado.cancelados(), 3);
    }

    #[test]
    fn no_maximo_duas_analises_ao_mesmo_tempo() {
        let mut b = Bancada::nova();
        // Lotes separados dividem a mesma fila.
        b.adicionar(&["a"]);
        b.adicionar(&["b"]);
        b.adicionar(&["c"]);
        b.comecos.recv_timeout(PRAZO).unwrap();
        b.comecos.recv_timeout(PRAZO).unwrap();
        assert!(b.comecos.recv_timeout(Duration::from_millis(300)).is_err());
        b.concluir();
        b.comecos.recv_timeout(PRAZO).unwrap();
        b.concluir();
        b.concluir();
        assert_eq!(b.estado.analisando(), 0);
    }

    #[test]
    fn analisa_de_novo_o_cancelado() {
        let mut b = Bancada::nova();
        b.adicionar(&["a"]);
        b.estado.cancelar(0);
        b.concluir();

        b.estado.analisar_de_novo(0);
        assert!(matches!(b.estado.itens[0].situacao, Situacao::Analisando));
        assert!(!b.estado.itens[0].cancelamento.cancelado());
        b.concluir();
        assert!(matches!(b.estado.itens[0].situacao, Situacao::Falhou(_)));
    }
}
