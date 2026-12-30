//! Roda uma tela sem abrir janela, para conferir o visual e testar.

use core::ffi::c_void;
use std::ffi::CString;
use std::path::Path;

use cui_sys as sys;

use crate::Ui;
use crate::tokens::Cor;

/// Informa ao CUI que a janela não tem a barra do Windows, para a imagem mostrar os botões.
unsafe extern "C" fn janela_sem_barra(_: *mut c_void, moldura: *mut sys::cui_window_frame) -> bool {
    // SAFETY: o CUI passa uma struct válida para preencher.
    unsafe { *moldura = sys::cui_window_frame { resizable: true, ..Default::default() } };
    true
}

/// Desenha `quadro` até as animações assentarem e grava o PNG em escala 2x.
pub fn gravar_png(destino: &Path, tamanho: (u16, u16), escuro: bool, quadro: impl FnMut(&mut Ui)) -> std::io::Result<()> {
    clicar_e_gravar(destino, tamanho, escuro, &[], quadro)
}

/// Como [`gravar_png`], depois de clicar em cada ponto, na ordem.
pub fn clicar_e_gravar(
    destino: &Path,
    (largura, altura): (u16, u16),
    escuro: bool,
    cliques: &[(f32, f32)],
    mut quadro: impl FnMut(&mut Ui),
) -> std::io::Result<()> {
    const ESCALA: f32 = 2.0;
    let caminho = CString::new(destino.to_string_lossy().as_bytes())?;
    let (w, h) = (i32::from(largura) * 2, i32::from(altura) * 2);
    let mut pixels = vec![0u8; w as usize * h as usize * 4];
    // SAFETY: os recursos são criados e destruídos aqui, na ordem que o CUI pede, e o
    // buffer tem w * h pixels de 4 bytes.
    let gravou = unsafe {
        let sw = sys::cui_sw_create();
        let ctx = sys::cui_create(&sys::cui_ctx_desc {
            renderer: sys::cui_sw_iface(sw),
            theme: if escuro { sys::CUI_THEME_DARK } else { sys::CUI_THEME_LIGHT },
            accent: sys::CUI_ACCENT_BLUE,
            ..Default::default()
        });
        sys::cui_set_platform(ctx, &sys::cui_platform_iface { window_frame: Some(janela_sem_barra), ..Default::default() });
        sys::cui_input_focus(ctx, true);
        let mut rodar = |quadros: u8| {
            for _ in 0..quadros {
                sys::cui_set_viewport(ctx, f32::from(largura), f32::from(altura), ESCALA);
                sys::cui_begin_frame(ctx, 1.0 / 30.0);
                quadro(&mut Ui::novo(ctx));
                sys::cui_end_frame(ctx);
            }
        };
        rodar(60);
        for &(x, y) in cliques {
            sys::cui_input_mouse_move(ctx, x, y);
            rodar(2);
            sys::cui_input_mouse_button(ctx, sys::CUI_MOUSE_LEFT, true);
            rodar(2);
            sys::cui_input_mouse_button(ctx, sys::CUI_MOUSE_LEFT, false);
            rodar(60);
        }
        sys::cui_sw_render(sw, sys::cui_get_draw_data(ctx), pixels.as_mut_ptr().cast(), w, h, w * 4, sys::CUI_SW_RGBA);
        let ok = sys::cui_write_png(caminho.as_ptr(), pixels.as_ptr().cast(), w, h, w * 4);
        sys::cui_destroy(ctx);
        crate::componentes::barra_titulo::esquecer_marca();
        sys::cui_sw_destroy(sw);
        ok
    };
    if gravou { Ok(()) } else { Err(std::io::Error::other(format!("não foi possível gravar {}", destino.display()))) }
}

/// Quanto leva cada quadro de `quadro` (montagem e layout, sem a pintura, que é da placa
/// de vídeo).
pub fn medir_quadros((largura, altura): (u16, u16), quadros: usize, mut quadro: impl FnMut(&mut Ui)) -> Vec<std::time::Duration> {
    // SAFETY: os recursos são criados e destruídos aqui, na ordem que o CUI pede.
    unsafe {
        let sw = sys::cui_sw_create();
        let ctx = sys::cui_create(&sys::cui_ctx_desc { renderer: sys::cui_sw_iface(sw), ..Default::default() });
        sys::cui_input_focus(ctx, true);
        let tempos = (0..quadros)
            .map(|_| {
                let inicio = std::time::Instant::now();
                sys::cui_set_viewport(ctx, f32::from(largura), f32::from(altura), 1.0);
                sys::cui_begin_frame(ctx, 1.0 / 60.0);
                quadro(&mut Ui::novo(ctx));
                sys::cui_end_frame(ctx);
                inicio.elapsed()
            })
            .collect();
        sys::cui_destroy(ctx);
        crate::componentes::barra_titulo::esquecer_marca();
        sys::cui_sw_destroy(sw);
        tempos
    }
}

/// Teclas que os testes apertam.
#[derive(Clone, Copy, Debug)]
pub enum Tecla {
    Tab,
    Enter,
    Escape,
    Cima,
    Baixo,
}

/// Aperta `teclas` em ordem numa tela já desenhada, como o teclado faria.
pub fn teclar((largura, altura): (u16, u16), teclas: &[Tecla], mut quadro: impl FnMut(&mut Ui)) -> std::io::Result<()> {
    // SAFETY: os recursos são criados e destruídos aqui, na ordem que o CUI pede.
    unsafe {
        let sw = sys::cui_sw_create();
        let ctx = sys::cui_create(&sys::cui_ctx_desc { renderer: sys::cui_sw_iface(sw), ..Default::default() });
        sys::cui_input_focus(ctx, true);
        let mut rodar = |quadros: u8| {
            for _ in 0..quadros {
                sys::cui_set_viewport(ctx, f32::from(largura), f32::from(altura), 1.0);
                sys::cui_begin_frame(ctx, 1.0 / 30.0);
                quadro(&mut Ui::novo(ctx));
                sys::cui_end_frame(ctx);
            }
        };
        rodar(5);
        for tecla in teclas {
            let codigo = match tecla {
                Tecla::Tab => sys::CUI_KEY_TAB,
                Tecla::Enter => sys::CUI_KEY_ENTER,
                Tecla::Escape => sys::CUI_KEY_ESCAPE,
                Tecla::Cima => sys::CUI_KEY_UP,
                Tecla::Baixo => sys::CUI_KEY_DOWN,
            };
            sys::cui_input_key(ctx, codigo, true, 0);
            rodar(2);
            sys::cui_input_key(ctx, codigo, false, 0);
            rodar(3);
        }
        sys::cui_destroy(ctx);
        crate::componentes::barra_titulo::esquecer_marca();
        sys::cui_sw_destroy(sw);
    }
    Ok(())
}

/// Solta `caminhos` no ponto `(x, y)` da tela, como o Explorer faria. A tela precisa de
/// alguns quadros antes, para o CUI saber onde está cada área.
pub fn soltar_arquivos(
    (largura, altura): (u16, u16),
    (x, y): (f32, f32),
    caminhos: &[&str],
    mut quadro: impl FnMut(&mut Ui),
) -> std::io::Result<()> {
    let textos = caminhos.iter().map(|c| CString::new(*c)).collect::<Result<Vec<_>, _>>()?;
    let ponteiros: Vec<_> = textos.iter().map(|t| t.as_ptr()).collect();
    // SAFETY: os recursos são criados e destruídos aqui; `ponteiros` e os textos vivem até o
    // fim, e o CUI os copia ao receber.
    unsafe {
        let sw = sys::cui_sw_create();
        let ctx = sys::cui_create(&sys::cui_ctx_desc { renderer: sys::cui_sw_iface(sw), ..Default::default() });
        sys::cui_input_focus(ctx, true);
        let mut rodar = |quadros: u8| {
            for _ in 0..quadros {
                sys::cui_set_viewport(ctx, f32::from(largura), f32::from(altura), 1.0);
                sys::cui_begin_frame(ctx, 1.0 / 30.0);
                quadro(&mut Ui::novo(ctx));
                sys::cui_end_frame(ctx);
            }
        };
        rodar(5);
        sys::cui_input_file_hover(ctx, true, x, y);
        rodar(2);
        sys::cui_input_file_drop(ctx, ponteiros.as_ptr(), ponteiros.len() as i32, x, y);
        rodar(5);
        sys::cui_destroy(ctx);
        crate::componentes::barra_titulo::esquecer_marca();
        sys::cui_sw_destroy(sw);
    }
    Ok(())
}

/// O valor de uma cor no tema claro, para os documentos exportados serem conferidos contra
/// os tokens (`docs/design-system/laudo.md`).
pub fn cor_no_tema_claro(cor: Cor) -> (u8, u8, u8) {
    // SAFETY: o contexto é criado, consultado e destruído aqui.
    unsafe {
        let sw = sys::cui_sw_create();
        let ctx = sys::cui_create(&sys::cui_ctx_desc {
            renderer: sys::cui_sw_iface(sw),
            theme: sys::CUI_THEME_LIGHT,
            accent: sys::CUI_ACCENT_BLUE,
            ..Default::default()
        });
        sys::cui_set_viewport(ctx, 1.0, 1.0, 1.0);
        sys::cui_begin_frame(ctx, 0.0);
        let valor = sys::cui_color_of(ctx, cor.bruta());
        sys::cui_end_frame(ctx);
        sys::cui_destroy(ctx);
        crate::componentes::barra_titulo::esquecer_marca();
        sys::cui_sw_destroy(sw);
        (valor.r, valor.g, valor.b)
    }
}
