use cui_sys as sys;

use crate::Ui;
use crate::tokens::{Cor, Medida};

/// Uma imagem já decodificada, na placa de vídeo. Vale só para a janela que a criou.
pub struct Textura {
    imagem: sys::cui_texture,
    janela: usize,
    largura: u16,
    altura: u16,
}

impl Textura {
    /// `rgba` tem `largura * altura * 4` bytes. `None` se não tiver, ou se não couber.
    pub fn criar(ui: &mut Ui, largura: u16, altura: u16, rgba: &[u8]) -> Option<Self> {
        if rgba.len() != usize::from(largura) * usize::from(altura) * 4 || rgba.is_empty() {
            return None;
        }
        // SAFETY: ctx é válido e o CUI copia os bytes, cujo tamanho foi conferido.
        let imagem = unsafe { sys::cui_image_create(ui.ctx(), largura.into(), altura.into(), rgba.as_ptr().cast()) };
        (imagem != 0).then_some(Self { imagem, janela: ui.ctx() as usize, largura, altura })
    }

    /// Como [`Textura::criar`], com um retângulo contornado na cor de perigo do tema.
    /// `area` é esquerda, topo, largura e altura, em frações da imagem.
    pub fn criar_com_contorno(ui: &mut Ui, largura: u16, altura: u16, rgba: &[u8], area: [f32; 4]) -> Option<Self> {
        let (l, a) = (usize::from(largura), usize::from(altura));
        if rgba.len() != l * a * 4 || rgba.is_empty() {
            return None;
        }
        // SAFETY: ctx válido.
        let cor = unsafe { sys::cui_color_of(ui.ctx(), Cor::Perigo.bruta()) };
        let mut pontos = rgba.to_vec();
        contornar(&mut pontos, l, a, area, [cor.r, cor.g, cor.b, 255]);
        Self::criar(ui, largura, altura, &pontos)
    }

    pub(crate) fn id(&self) -> sys::cui_texture {
        self.imagem
    }

    /// Largura dividida pela altura.
    pub fn proporcao(&self) -> f32 {
        f32::from(self.largura) / f32::from(self.altura.max(1))
    }

    /// Se foi criada nesta janela.
    pub fn serve(&self, ui: &Ui) -> bool {
        self.janela == ui.ctx() as usize
    }

    /// Com no máximo `largura_maxima` pontos, sem ampliar nem deformar.
    pub fn mostrar(&self, ui: &mut Ui, largura_maxima: f32) {
        let largura = f32::from(self.largura).min(largura_maxima);
        let altura = largura * f32::from(self.altura) / f32::from(self.largura);
        let opcoes =
            sys::cui_image_opts { width: Medida::Pontos(largura).bruta(), height: Medida::Pontos(altura).bruta(), ..Default::default() };
        // SAFETY: ctx válido; a textura é desta janela (conferido por quem chama `serve`).
        unsafe { sys::cui_image_ex(ui.ctx(), self.imagem, &opcoes) }
    }

    pub fn destruir(self, ui: &mut Ui) {
        if self.serve(ui) {
            // SAFETY: ctx válido e a textura é dele.
            unsafe { sys::cui_image_destroy(ui.ctx(), self.imagem) }
        }
    }
}

/// Espessura do contorno, em pontos da imagem.
const TRACO: usize = 3;

/// Pinta a borda do retângulo, por dentro dele, sem sair da imagem.
fn contornar(rgba: &mut [u8], largura: usize, altura: usize, area: [f32; 4], cor: [u8; 4]) {
    let ponto = |f: f32, total: usize| (f.clamp(0.0, 1.0) * total as f32).round() as usize;
    let (x0, y0) = (ponto(area[0], largura), ponto(area[1], altura));
    let (x1, y1) = (ponto(area[0] + area[2], largura), ponto(area[1] + area[3], altura));
    for y in y0..y1.min(altura) {
        for x in x0..x1.min(largura) {
            let borda = x < x0 + TRACO || x + TRACO >= x1 || y < y0 + TRACO || y + TRACO >= y1;
            if borda && let Some(destino) = rgba.get_mut((y * largura + x) * 4..(y * largura + x) * 4 + 4) {
                destino.copy_from_slice(&cor);
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contorna_so_a_borda_da_area_sem_sair_da_imagem() {
        let mut rgba = vec![0u8; 20 * 20 * 4];
        contornar(&mut rgba, 20, 20, [0.25, 0.25, 0.5, 0.5], [9, 9, 9, 255]);
        let pintado = |x: usize, y: usize| rgba[(y * 20 + x) * 4] == 9;
        assert!(pintado(5, 5) && pintado(14, 14) && pintado(5, 10) && !pintado(10, 10) && !pintado(4, 4) && !pintado(15, 15));
        contornar(&mut rgba, 20, 20, [0.9, -1.0, 5.0, 5.0], [9, 9, 9, 255]);
    }
}
