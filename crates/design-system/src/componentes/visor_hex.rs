use cui_sys as sys;

use crate::Ui;
use crate::tokens::Tom;

/// Um trecho destacado, em posições dos bytes mostrados. O rótulo aparece ao passar o
/// mouse.
pub struct Marca<'a> {
    pub inicio: usize,
    pub tamanho: usize,
    pub tom: Tom,
    pub rotulo: &'a str,
}

/// Bytes em hexadecimal e ASCII, somente leitura.
#[must_use = "chame .mostrar(ui)"]
pub struct VisorHex<'a> {
    id: &'a str,
    bytes: &'a [u8],
    altura: f32,
    base: u64,
    marcas: &'a [Marca<'a>],
}

impl<'a> VisorHex<'a> {
    pub fn novo(id: &'a str, bytes: &'a [u8], altura: f32) -> Self {
        Self { id, bytes, altura, base: 0, marcas: &[] }
    }

    /// A posição, no arquivo, do primeiro byte: é o que a coluna de endereços mostra.
    pub fn base(mut self, base: u64) -> Self {
        self.base = base;
        self
    }

    pub fn marcas(mut self, marcas: &'a [Marca<'a>]) -> Self {
        self.marcas = marcas;
        self
    }

    /// Rola o visor `id` até o byte na posição `indice` dos bytes mostrados.
    pub fn ir_para(ui: &mut Ui, id: &str, indice: usize) {
        // SAFETY: ctx e texto válidos.
        unsafe { sys::cui_hex_view_goto(ui.ctx(), ui.c(id), indice) }
    }

    pub fn mostrar(self, ui: &mut Ui) {
        let marcas: Vec<sys::cui_hex_range> = self
            .marcas
            .iter()
            .map(|m| sys::cui_hex_range { offset: m.inicio, length: m.tamanho, tone: m.tom.bruto(), label: ui.c(m.rotulo) })
            .collect();
        let opcoes = sys::cui_hex_view_opts {
            height: self.altura,
            base: self.base,
            ranges: marcas.as_ptr(),
            range_count: i32::try_from(marcas.len()).unwrap_or(0),
            ..Default::default()
        };
        // SAFETY: os bytes são lidos durante a chamada; sem `edit`, nunca são escritos.
        unsafe {
            sys::cui_hex_view_ex(ui.ctx(), ui.c(self.id), self.bytes.as_ptr(), self.bytes.len(), core::ptr::null_mut(), &opcoes);
        }
    }
}
