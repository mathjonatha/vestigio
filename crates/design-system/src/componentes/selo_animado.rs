use core::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};

use cui_sys as sys;

use super::textura::Textura;
use crate::Ui;
use crate::tokens::{Cor, Medida};

/// O ícone do app no meio de linhas de impressão digital, que se acendem de dentro para
/// fora conforme a tarefa anda. É a figura da janela do instalador; desenhado por nós.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct SeloAnimado<'a> {
    icone: Option<&'a Textura>,
    andamento: f32,
    girando: bool,
}

impl<'a> SeloAnimado<'a> {
    /// `andamento` vai de 0 a 1.
    pub fn novo(icone: Option<&'a Textura>, andamento: f32) -> Self {
        Self { icone, andamento, girando: false }
    }

    /// As linhas giram devagar enquanto há trabalho.
    pub fn girando(mut self, sim: bool) -> Self {
        self.girando = sim;
        self
    }

    /// Ocupa a largura disponível.
    pub fn mostrar(self, ui: &mut Ui, altura: f32) {
        // SAFETY: ctx válido; o CUI copia `Desenho`, do tamanho dado.
        unsafe {
            let ctx = ui.ctx();
            let id = |nome: &str| sys::cui_make_id(ctx, ui.c(nome));
            let andamento = sys::cui_animate(ctx, id("selo-andamento"), self.andamento.clamp(0.0, 1.0));
            // A volta é guardada pelo CUI entre os quadros e para onde estava.
            let volta = sys::cui_state(ctx, id("selo-volta"), size_of::<f32>()).cast::<f32>();
            let giro = if volta.is_null() {
                0.0
            } else {
                if self.girando {
                    *volta = (*volta + sys::cui_delta_time(ctx).min(0.1) * 0.5) % core::f32::consts::TAU;
                    sys::cui_request_redraw(ctx);
                }
                *volta
            };
            let icone = self.icone.filter(|t| t.serve(ui)).map(Textura::id);
            let dados = Desenho { icone, andamento, giro };
            let (largura, altura) = (Medida::Preencher.bruta(), Medida::Pontos(altura).bruta());
            sys::cui_canvas(ctx, ui.c("selo"), largura, altura, Some(pintar), (&raw const dados).cast(), size_of::<Desenho>());
        }
    }
}

struct Desenho {
    icone: Option<sys::cui_texture>,
    andamento: f32,
    giro: f32,
}

const LADO: f32 = 104.0;
const LINHAS: usize = 8;
/// Em cada linha: onde começa e quanto do círculo ocupa, em voltas, em dois pedaços.
const PEDACOS: [[(f32, f32); 2]; LINHAS] = [
    [(0.02, 0.40), (0.50, 0.44)],
    [(0.12, 0.52), (0.72, 0.30)],
    [(0.30, 0.36), (0.74, 0.46)],
    [(0.05, 0.58), (0.70, 0.26)],
    [(0.22, 0.42), (0.70, 0.40)],
    [(0.40, 0.50), (0.96, 0.34)],
    [(0.10, 0.34), (0.52, 0.48)],
    [(0.28, 0.54), (0.88, 0.30)],
];

/// # Safety
/// Chamada pelo CUI na pintura, com o `Desenho` que ele copiou.
unsafe extern "C" fn pintar(ctx: *mut sys::cui_ctx, r: sys::cui_rect, dados: *mut c_void) {
    // Um panic não pode atravessar o C.
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: ver a condição da função.
        unsafe { desenhar(ctx, r, &*dados.cast::<Desenho>()) }
    }));
}

/// # Safety
/// `ctx` válido, na pintura; a textura é desta janela.
unsafe fn desenhar(ctx: *mut sys::cui_ctx, r: sys::cui_rect, d: &Desenho) {
    // SAFETY: a condição da função vale para todas as chamadas.
    unsafe {
        let cor = |c: Cor| sys::cui_color_of(ctx, c.bruta());
        let meio = sys::cui_vec2 { x: r.x + r.w / 2.0, y: r.y + r.h / 2.0 };
        for (i, pedacos) in PEDACOS.iter().enumerate() {
            let raio = LADO / 2.0 + 26.0 + i as f32 * 8.5;
            // Vizinhas giram em sentidos opostos, e as de fora, mais devagar.
            let sentido = if i % 2 == 0 { 1.0 } else { -1.0 };
            let base = d.giro * sentido * (1.0 - i as f32 * 0.08) / core::f32::consts::TAU;
            let some = 1.0 - i as f32 / LINHAS as f32;
            let acesa = (d.andamento * LINHAS as f32 - i as f32).clamp(0.0, 1.0);
            for &(comeco, tamanho) in pedacos {
                let volta = |v: f32| (v + base) * core::f32::consts::TAU;
                let (a0, a1) = (volta(comeco), volta(comeco + tamanho));
                let arco = |ate: f32, tinta| sys::cui_draw_arc(ctx, meio, raio, a0, ate, 2.0, tinta);
                arco(a1, sys::cui_alpha(cor(Cor::TextoApagado), 0.45 * some));
                if acesa > 0.01 {
                    arco(a0 + (a1 - a0) * acesa, sys::cui_alpha(cor(Cor::Destaque), 0.25 + 0.75 * some));
                }
            }
        }
        if let Some(icone) = d.icone {
            let caixa = sys::cui_rect { x: meio.x - LADO / 2.0, y: meio.y - LADO / 2.0, w: LADO, h: LADO };
            let inteira = sys::cui_rect { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };
            let branco = sys::cui_color { r: 255, g: 255, b: 255, a: 255 };
            sys::cui_draw_image(ctx, icone, caixa, inteira, sys::cui_corners::default(), branco);
        }
    }
}
