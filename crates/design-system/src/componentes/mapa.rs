use core::ffi::{c_char, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};

use cui_sys as sys;

use crate::Ui;
use crate::tokens::{Cor, Medida};

/// Um ponto do mapa. `x` cresce para a direita e `y` para baixo, na unidade da vista, a
/// partir do centro.
#[derive(Clone, Copy, Debug)]
pub struct PontoDoMapa<'a> {
    pub x: f32,
    pub y: f32,
    /// Na tela, em pontos.
    pub raio: f32,
    /// Escrito ao lado se couber sem cobrir outro: ponha os mais importantes primeiro.
    pub nome: Option<&'a str>,
}

/// Pontos num plano e uma marca no lugar que interessa. Desenhado por nós: o CUI não tem
/// mapa de lugares. Só mostra; o que a marca quer dizer vai em texto, ao lado.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Mapa<'a> {
    id: &'a str,
    pontos: &'a [PontoDoMapa<'a>],
    vista: (f32, f32),
    marca: Option<(f32, f32)>,
    escala: Option<(f32, &'a str)>,
}

impl<'a> Mapa<'a> {
    /// `vista` é a largura e a altura que precisam aparecer. O que sobra da caixa mostra
    /// mais em volta, sem deformar.
    pub fn novo(id: &'a str, pontos: &'a [PontoDoMapa<'a>], vista: (f32, f32)) -> Self {
        Self { id, pontos, vista, marca: None, escala: None }
    }

    pub fn marca(mut self, x: f32, y: f32) -> Self {
        self.marca = Some((x, y));
        self
    }

    /// A régua do canto: quanto ela mede na unidade da vista e o que está escrito nela.
    pub fn escala(mut self, medida: f32, rotulo: &'a str) -> Self {
        self.escala = Some((medida, rotulo));
        self
    }

    /// Ocupa a largura disponível.
    pub fn mostrar(self, ui: &mut Ui, altura: f32) {
        let nulo = core::ptr::null();
        // SAFETY: ctx válido. O destino tem lugar para todos os pontos e vive até o fim do
        // quadro, depois da pintura; se faltar memória, o mapa sai sem pontos.
        let pontos = unsafe {
            let destino = sys::cui_frame_alloc(ui.ctx(), size_of::<Ponto>() * self.pontos.len().max(1)).cast::<Ponto>();
            for (i, p) in self.pontos.iter().enumerate().take_while(|_| !destino.is_null()) {
                destino.add(i).write(Ponto { x: p.x, y: p.y, raio: p.raio, nome: p.nome.map_or(nulo, |n| ui.lido(n)) });
            }
            destino
        };
        let dados = Desenho {
            pontos,
            total: if pontos.is_null() { 0 } else { self.pontos.len() },
            vista: self.vista,
            marca: self.marca,
            escala: self.escala.map(|(medida, rotulo)| (medida, ui.c(rotulo))),
        };
        let (largura, altura) = (Medida::Preencher.bruta(), Medida::Pontos(altura).bruta());
        // SAFETY: o CUI copia `dados`, do tamanho dado; os ponteiros nele são do quadro.
        unsafe {
            let dados = (&raw const dados).cast();
            sys::cui_canvas(ui.ctx(), ui.c(self.id), largura, altura, Some(pintar), dados, size_of::<Desenho>());
        }
    }
}

struct Ponto {
    x: f32,
    y: f32,
    raio: f32,
    nome: *const c_char,
}

struct Desenho {
    pontos: *const Ponto,
    total: usize,
    vista: (f32, f32),
    marca: Option<(f32, f32)>,
    escala: Option<(f32, *const c_char)>,
}

const CANTO: f32 = 8.0;
const LETRA: f32 = 11.0;
const RESPIRO: f32 = 12.0;

/// # Safety
/// Chamada pelo CUI na pintura, com o `Desenho` que ele copiou.
unsafe extern "C" fn pintar(ctx: *mut sys::cui_ctx, r: sys::cui_rect, dados: *mut c_void) {
    // Um panic não pode atravessar o C: o mapa sai pela metade, e o resto da tela não.
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: ver a condição da função.
        unsafe { desenhar(ctx, r, &*dados.cast::<Desenho>()) }
    }));
}

fn cruzam(a: &sys::cui_rect, b: &sys::cui_rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// # Safety
/// `ctx` válido, na pintura, e os ponteiros do desenho ainda no quadro.
unsafe fn desenhar(ctx: *mut sys::cui_ctx, r: sys::cui_rect, d: &Desenho) {
    // SAFETY: a condição da função vale para todas as chamadas; os textos têm zero final.
    unsafe {
        let cor = |c: Cor| sys::cui_color_of(ctx, c.bruta());
        let cantos = sys::cui_corners { tl: CANTO, tr: CANTO, br: CANTO, bl: CANTO };
        sys::cui_draw_rect_border(ctx, r, cantos, cor(Cor::SuperficieSuave), cor(Cor::BordaSutil), 1.0);
        let escala = (r.w / d.vista.0).min(r.h / d.vista.1);
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let na_tela = |x: f32, y: f32| sys::cui_vec2 { x: cx + x * escala, y: cy + y * escala };
        let dentro = |p: sys::cui_vec2, m: f32| p.x > r.x + m && p.x < r.x + r.w - m && p.y > r.y + m && p.y < r.y + r.h - m;
        let pontos = if d.total == 0 { &[] } else { core::slice::from_raw_parts(d.pontos, d.total) };

        let tinta = sys::cui_alpha(cor(Cor::TextoApagado), 0.55);
        for p in pontos {
            let centro = na_tela(p.x, p.y);
            if dentro(centro, p.raio + 1.0) {
                sys::cui_draw_circle(ctx, centro, p.raio, tinta);
            }
        }

        let fundo = sys::cui_alpha(cor(Cor::SuperficieSuave), 0.85);
        let quina = sys::cui_corners { tl: 3.0, tr: 3.0, br: 3.0, bl: 3.0 };
        // Os lugares já ocupados: a marca, a régua e os nomes escritos.
        let mut ocupados = Vec::new();
        let marca = d.marca.map(|(x, y)| na_tela(x, y));
        if let Some(m) = marca {
            ocupados.push(sys::cui_rect { x: m.x - 12.0, y: m.y - 12.0, w: 24.0, h: 24.0 });
        }
        if let Some((medida, rotulo)) = d.escala {
            let (x, y) = (r.x + RESPIRO, r.y + r.h - RESPIRO);
            let largura = medida * escala;
            let texto = sys::cui_measure_text(ctx, sys::CUI_FONT_BODY, LETRA, rotulo, -1);
            let tinta = cor(Cor::TextoSecundario);
            let em = sys::cui_vec2 { x, y: y - texto.height - 6.0 };
            let caixa = sys::cui_rect { x: x - 5.0, y: em.y - 3.0, w: largura.max(texto.width) + 10.0, h: texto.height + 14.0 };
            sys::cui_draw_rect(ctx, caixa, quina, fundo);
            ocupados.push(caixa);
            let linha = |de: (f32, f32), ate: (f32, f32)| {
                let ponto = |(x, y)| sys::cui_vec2 { x, y };
                sys::cui_draw_line(ctx, ponto(de), ponto(ate), 1.0, tinta);
            };
            linha((x, y), (x + largura, y));
            linha((x, y - 4.0), (x, y));
            linha((x + largura, y - 4.0), (x + largura, y));
            sys::cui_draw_text(ctx, sys::CUI_FONT_BODY, LETRA, em, tinta, rotulo, -1);
        }

        for p in pontos.iter().filter(|p| !p.nome.is_null()) {
            let centro = na_tela(p.x, p.y);
            let texto = sys::cui_measure_text(ctx, sys::CUI_FONT_MEDIUM, LETRA, p.nome, -1);
            let (w, h) = (texto.width + 4.0, texto.height + 2.0);
            // À direita do ponto ou, se ali não der, à esquerda, em cima ou embaixo.
            // Debaixo da marca, o nome vai para fora dela.
            let coberto = marca.is_some_and(|m| (m.x - centro.x).hypot(m.y - centro.y) < 14.0);
            let em_torno = |longe: f32| {
                [
                    (centro.x + longe, centro.y - h / 2.0),
                    (centro.x - longe - w, centro.y - h / 2.0),
                    (centro.x - w / 2.0, centro.y - longe - h),
                    (centro.x - w / 2.0, centro.y + longe),
                ]
            };
            let lugares = em_torno(if coberto { 16.0 } else { p.raio + 2.0 }).into_iter();
            let livre = lugares.map(|(x, y)| sys::cui_rect { x, y, w, h }).find(|c| {
                let cabe = c.x > r.x + 4.0 && c.x + c.w < r.x + r.w - 4.0 && c.y > r.y + 4.0 && c.y + c.h < r.y + r.h - 4.0;
                cabe && !ocupados.iter().any(|o| cruzam(o, c))
            });
            if let Some(caixa) = livre.filter(|_| dentro(centro, 0.0)) {
                sys::cui_draw_rect(ctx, caixa, quina, fundo);
                let em = sys::cui_vec2 { x: caixa.x + 2.0, y: caixa.y + 1.0 };
                sys::cui_draw_text(ctx, sys::CUI_FONT_MEDIUM, LETRA, em, cor(Cor::Texto), p.nome, -1);
                ocupados.push(caixa);
            }
        }

        if let Some(m) = marca {
            let destaque = cor(Cor::Perigo);
            sys::cui_draw_circle(ctx, m, 12.0, sys::cui_alpha(destaque, 0.25));
            sys::cui_draw_circle(ctx, m, 6.0, cor(Cor::Superficie));
            sys::cui_draw_circle(ctx, m, 4.5, destaque);
        }
    }
}
