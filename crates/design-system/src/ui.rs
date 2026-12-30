use core::ffi::{CStr, c_char};
use core::marker::PhantomData;
use std::borrow::Cow;

use cui_sys as sys;

/// Os atalhos do app. Tab, Shift+Tab, Enter e as setas já andam pelos controles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atalho {
    /// Ctrl+O
    Abrir,
    /// Ctrl+E
    Exportar,
    /// Ctrl+D
    Comparar,
    /// Esc
    Voltar,
}

/// O quadro atual da interface. Os componentes recebem `&mut Ui` e se desenham nele.
pub struct Ui<'q> {
    ctx: *mut sys::cui_ctx,
    /// A âncora que uma rolagem procura neste quadro, e o id da caixa que a tem.
    pub(crate) procurada: Option<String>,
    pub(crate) achada: Option<sys::cui_id>,
    _quadro: PhantomData<&'q mut sys::cui_ctx>,
}

impl Ui<'_> {
    /// # Safety
    /// `ctx` precisa ser um contexto válido, entre `cui_begin_frame` e `cui_end_frame`,
    /// usado só por esta thread enquanto o `Ui` existir.
    pub(crate) unsafe fn novo(ctx: *mut sys::cui_ctx) -> Self {
        crate::componentes::menu::passar_quadro();
        Self { ctx, procurada: None, achada: None, _quadro: PhantomData }
    }

    pub(crate) fn ctx(&self) -> *mut sys::cui_ctx {
        self.ctx
    }

    /// Copia o texto para a memória do quadro, com o zero final que o C espera.
    /// Um byte zero no meio do texto vira espaço.
    pub(crate) fn c(&self, texto: &str) -> *const c_char {
        // SAFETY: ctx é válido; o destino tem len + 1 bytes e vive até o próximo quadro.
        unsafe {
            let destino = sys::cui_frame_alloc(self.ctx, texto.len() + 1).cast::<u8>();
            if destino.is_null() {
                return c"".as_ptr();
            }
            for (i, b) in texto.bytes().enumerate() {
                destino.add(i).write(if b == 0 { b' ' } else { b });
            }
            destino.add(texto.len()).write(0);
            destino.cast()
        }
    }

    /// Como [`Ui::c`], para o que vai ser lido na tela. Os controles de direção aparecem
    /// pelo código: num nome de arquivo, eles mostrariam `fdp.exe` como `exe.pdf`.
    pub(crate) fn lido(&self, texto: &str) -> *const c_char {
        self.c(&com_direcao_visivel(texto))
    }

    /// Como [`Ui::c`], com nulo quando não há texto.
    pub(crate) fn c_opt(&self, texto: Option<&str>) -> *const c_char {
        texto.map_or(core::ptr::null(), |t| self.c(t))
    }

    /// Lista de textos na memória do quadro, para `const char *const *`, e a quantidade.
    pub(crate) fn c_lista(&self, textos: &[&str]) -> (*const *const c_char, i32) {
        // SAFETY: ctx é válido; o destino tem espaço para todos os ponteiros e vive até o próximo quadro.
        unsafe {
            let destino = sys::cui_frame_alloc(self.ctx, size_of_val(textos).max(1)).cast::<*const c_char>();
            if destino.is_null() {
                return (core::ptr::null(), 0);
            }
            for (i, texto) in textos.iter().enumerate() {
                destino.add(i).write(self.c(texto));
            }
            (destino, textos.len() as i32)
        }
    }

    /// Separa os ids do que for criado em `conteudo`. Use em torno de itens repetidos.
    pub fn escopo<R>(&mut self, chave: &str, conteudo: impl FnOnce(&mut Ui) -> R) -> R {
        // SAFETY: ctx é válido; o par push/pop é fechado pelo Fecho mesmo em panic.
        unsafe { sys::cui_push_id(self.ctx, self.c(chave)) };
        let _fecho = Fecho { ctx: self.ctx, fechar: sys::cui_pop_id };
        conteudo(self)
    }

    /// O atalho de teclado apertado neste quadro, se houve um.
    pub fn atalho(&self) -> Option<Atalho> {
        // SAFETY: ctx é válido.
        let apertou = |modificador, tecla| unsafe { sys::cui_shortcut(self.ctx, modificador, tecla) };
        let ctrl = sys::CUI_MOD_CTRL;
        [
            (ctrl, sys::CUI_KEY_O, Atalho::Abrir),
            (ctrl, sys::CUI_KEY_E, Atalho::Exportar),
            (ctrl, sys::CUI_KEY_D, Atalho::Comparar),
            (0, sys::CUI_KEY_ESCAPE, Atalho::Voltar),
        ]
        .into_iter()
        .find_map(|(modificador, tecla, atalho)| apertou(modificador, tecla).then_some(atalho))
    }

    /// -1 se a seta para cima foi apertada neste quadro, 1 se a para baixo, 0 se nenhuma.
    pub fn seta_vertical(&self) -> isize {
        if crate::componentes::menu::ha_menu_aberto() {
            return 0;
        }
        // SAFETY: ctx é válido.
        let apertada = |tecla| unsafe { sys::cui_key_pressed(self.ctx, tecla) };
        match (apertada(sys::CUI_KEY_UP), apertada(sys::CUI_KEY_DOWN)) {
            (true, false) => -1,
            (false, true) => 1,
            _ => 0,
        }
    }

    /// Largura e altura da área da janela, em pontos.
    pub fn area(&self) -> (f32, f32) {
        // SAFETY: ctx é válido.
        let v = unsafe { sys::cui_viewport_size(self.ctx) };
        (v.x, v.y)
    }

    /// Abaixo desta largura a tela troca de estrutura (ver docs/design-system/padroes.md).
    pub fn estreita(&self) -> bool {
        self.area().0 < 760.0
    }

    /// Pouca altura: a navegação vira uma fileira de ícones para sobrar lugar à lista.
    pub fn baixa(&self) -> bool {
        self.area().1 < 620.0
    }

    /// Arquivos soltos na janela neste quadro. O Windows entrega no máximo 64 por vez.
    pub fn arquivos_soltos(&self) -> Vec<String> {
        // SAFETY: ctx é válido.
        self.ler_soltos(unsafe { sys::cui_dropped_file_count(self.ctx) })
    }

    /// Quando uma área recebe os arquivos, a contagem do CUI passa a ser zero: vale o total
    /// que a própria área devolveu.
    pub(crate) fn ler_soltos(&self, total: i32) -> Vec<String> {
        // SAFETY: ctx é válido e os textos do CUI vivem até o fim do quadro; são copiados aqui.
        unsafe {
            (0..total)
                .map(|i| sys::cui_dropped_file(self.ctx, i))
                .filter(|p| !p.is_null())
                .map(|p| CStr::from_ptr(p).to_string_lossy().into_owned())
                .collect()
        }
    }
}

/// Fecha um contêiner do CUI ao sair do escopo, inclusive durante um panic.
pub(crate) struct Fecho {
    pub ctx: *mut sys::cui_ctx,
    pub fechar: unsafe extern "C" fn(*mut sys::cui_ctx),
}

impl Drop for Fecho {
    fn drop(&mut self) {
        // SAFETY: criado logo depois do begin correspondente, no mesmo quadro.
        unsafe { (self.fechar)(self.ctx) }
    }
}

pub(crate) fn de_direcao(c: char) -> bool {
    matches!(c, '\u{61c}' | '\u{200e}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// `[U+202E]` no lugar do caractere que inverte a escrita.
pub(crate) fn com_direcao_visivel(texto: &str) -> Cow<'_, str> {
    if !texto.contains(de_direcao) {
        return Cow::Borrowed(texto);
    }
    let mut saida = String::with_capacity(texto.len() + 16);
    for c in texto.chars() {
        if de_direcao(c) {
            saida.push_str(&format!("[U+{:04X}]", u32::from(c)));
        } else {
            saida.push(c);
        }
    }
    Cow::Owned(saida)
}

#[cfg(test)]
mod testes {
    use super::com_direcao_visivel;

    #[test]
    fn controles_de_direcao_aparecem() {
        assert_eq!(com_direcao_visivel("relatorio_\u{202e}fdp.exe"), "relatorio_[U+202E]fdp.exe");
        assert_eq!(com_direcao_visivel("ação 🙂"), "ação 🙂");
    }
}
