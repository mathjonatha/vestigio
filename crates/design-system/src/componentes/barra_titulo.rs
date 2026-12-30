use core::cell::RefCell;

use cui_sys as sys;

use super::texto::Texto;
use super::textura::Textura;
use crate::Ui;
use crate::layout::{Caixa, Distribuir};
use crate::tokens::icone::ptr_opt;
use crate::tokens::{Espaco, Icone, Medida};
use crate::ui::Fecho;

/// A barra do topo da janela, desenhada pelo app no lugar da barra do Windows.
///
/// O espaço vazio e o título movem a janela; dois cliques maximizam. Controles nela usam
/// `Tamanho::Pequeno`. Toda janela tem exatamente uma, de ponta a ponta, que traz os botões
/// de minimizar, maximizar e fechar.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct BarraTitulo<'a> {
    id: &'a str,
    marca: Option<(Icone, &'a str)>,
    imagem: Option<(&'static IconeDoApp, &'a str)>,
    reserva: f32,
    sem_linha: bool,
}

/// Que ponta da barra está sendo montada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lado {
    Esquerda,
    Direita,
}

/// O que ocupam os três botões da janela, e a caixa do ícone com o nome.
const BOTOES_DA_JANELA: f32 = 138.0;
const CENTRO: f32 = 112.0;
/// O respiro da barra: 8 em cada ponta e 6 entre os itens.
const PONTA: f32 = 8.0;
const ENTRE: f32 = 6.0;

impl<'a> BarraTitulo<'a> {
    pub fn principal() -> Self {
        Self { id: "barra-titulo", marca: None, imagem: None, reserva: 0.0, sem_linha: false }
    }

    /// Ícone e nome do app, no começo da barra.
    pub fn marca(mut self, icone: Icone, nome: &'a str) -> Self {
        self.marca = Some((icone, nome));
        self
    }

    /// O ícone do próprio app em cores e o nome, no centro da janela: ver
    /// [`BarraTitulo::mostrar_centrada`].
    pub fn marca_do_app(mut self, marca: &'static IconeDoApp, nome: &'a str) -> Self {
        self.imagem = Some((marca, nome));
        self
    }

    /// Sem a linha embaixo, para a barra ser parte do conteúdo numa janela pequena.
    pub fn sem_linha(mut self) -> Self {
        self.sem_linha = true;
        self
    }

    /// Quanto os controles da direita ocupam. Só numa janela estreita, em que eles não
    /// caberiam, o centro anda para a esquerda.
    pub fn reservar_a_direita(mut self, pontos: f32) -> Self {
        self.reserva = pontos;
        self
    }

    /// Com a marca no centro da janela. `lado` monta os controles de cada ponta, e a
    /// quantidade deles não tira a marca do lugar.
    pub fn mostrar_centrada(self, ui: &mut Ui, mut lado: impl FnMut(&mut Ui, Lado)) {
        let (largura, reserva, imagem) = (ui.area().0, self.reserva, self.imagem);
        let esquerda = largura_da_esquerda(largura, reserva);
        self.mostrar(ui, |ui| {
            let ponta = || Caixa::linha().espaco(Espaco::Xs);
            ponta().largura(Medida::Pontos(esquerda)).mostrar(ui, |ui| lado(ui, Lado::Esquerda));
            // Numa caixa própria: o texto cresce até ocupar a linha em que está.
            let centro = Caixa::linha().largura(Medida::Pontos(CENTRO)).distribuir(Distribuir::Centro);
            centro.mostrar(ui, |ui| {
                Caixa::linha().espaco(Espaco::Xs).mostrar(ui, |ui| {
                    if let Some((marca, nome)) = imagem {
                        marca.mostrar(ui);
                        Texto::rotulo(nome).mostrar(ui);
                    }
                });
            });
            let direita = ponta().largura(Medida::Preencher).distribuir(Distribuir::Fim);
            direita.mostrar(ui, |ui| lado(ui, Lado::Direita));
        });
    }

    pub fn mostrar<R>(self, ui: &mut Ui, conteudo: impl FnOnce(&mut Ui) -> R) -> R {
        let opcoes = sys::cui_title_bar_opts {
            icon: ptr_opt(self.marca.map(|m| m.0)),
            title: ui.c_opt(self.marca.map(|m| m.1)),
            no_border: self.sem_linha,
            ..Default::default()
        };
        // SAFETY: ctx, textos e opções válidos; o Fecho encerra a barra.
        unsafe { sys::cui_title_bar_begin(ui.ctx(), ui.c(self.id), &opcoes) };
        let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_title_bar_end };
        conteudo(ui)
    }
}

/// Deixa o meio da marca no meio da janela, sem invadir o que a direita precisa.
fn largura_da_esquerda(janela: f32, reserva: f32) -> f32 {
    let no_meio = (janela - CENTRO) / 2.0 - PONTA - ENTRE;
    let cabe = janela - BOTOES_DA_JANELA - reserva - CENTRO - 2.0 * (PONTA + ENTRE);
    no_meio.min(cabe).max(0.0)
}

/// O ícone do app em pontos (`lado * lado * 4` bytes, RGBA).
pub struct IconeDoApp {
    pub lado: u16,
    pub rgba: &'static [u8],
}

/// Tamanho na barra.
const LADO_NA_BARRA: f32 = 20.0;

thread_local! {
    /// Uma por janela, e cada janela tem a sua thread.
    static DESENHADA: RefCell<Option<Textura>> = const { RefCell::new(None) };
}

/// Ao destruir uma janela: a próxima pode nascer no mesmo endereço, e o desenho não é dela.
pub(crate) fn esquecer_marca() {
    DESENHADA.take();
}

impl IconeDoApp {
    fn mostrar(&self, ui: &mut Ui) {
        DESENHADA.with_borrow_mut(|guardada| {
            if !guardada.as_ref().is_some_and(|t| t.serve(ui)) {
                *guardada = Textura::criar(ui, self.lado, self.lado, self.rgba);
            }
            if let Some(textura) = guardada {
                textura.mostrar(ui, LADO_NA_BARRA);
            }
        });
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_marca_fica_no_meio_da_janela() {
        let meio = |janela, reserva| PONTA + largura_da_esquerda(janela, reserva) + ENTRE + CENTRO / 2.0;
        for janela in [480.0, 760.0, 1280.0, 2560.0] {
            assert_eq!(meio(janela, 30.0), janela / 2.0, "{janela}");
        }
        // Estreita e com mais botões: cede o lugar, sem sair da janela.
        assert!(meio(480.0, 146.0) < 240.0 && largura_da_esquerda(480.0, 146.0) >= 30.0);
        assert_eq!(largura_da_esquerda(100.0, 400.0), 0.0);
    }
}
