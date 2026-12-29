use core::ffi::{CStr, c_char};

use cui_sys as sys;

use crate::Ui;
use crate::tokens::Medida;

/// Texto editável, com o espaço fixo que o CUI pede. Guarde no estado da tela.
pub struct CampoTexto(Vec<c_char>);

impl CampoTexto {
    /// `capacidade` em bytes.
    pub fn novo(capacidade: usize) -> Self {
        Self(vec![0; capacidade + 1])
    }

    /// Troca o conteúdo, cortando o que passar da capacidade.
    pub fn definir(&mut self, texto: &str) {
        let capacidade = self.0.len() - 1;
        let mut fim = texto.len().min(capacidade);
        while !texto.is_char_boundary(fim) {
            fim -= 1;
        }
        self.0.fill(0);
        for (destino, &byte) in self.0.iter_mut().zip(&texto.as_bytes()[..fim]) {
            *destino = if byte == 0 { b' ' as c_char } else { byte as c_char };
        }
    }

    pub fn texto(&self) -> String {
        // SAFETY: o vetor nunca é vazio e o CUI mantém o zero final dentro da capacidade.
        unsafe { CStr::from_ptr(self.0.as_ptr()) }.to_string_lossy().into_owned()
    }
}

/// Campo de busca com botão de limpar.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Busca<'a> {
    id: &'a str,
    exemplo: &'a str,
}

impl<'a> Busca<'a> {
    /// `exemplo` aparece com o campo vazio e diz o que dá para buscar.
    pub fn nova(id: &'a str, exemplo: &'a str) -> Self {
        Self { id, exemplo }
    }

    /// `true` quando o texto muda.
    pub fn mostrar(self, ui: &mut Ui, campo: &mut CampoTexto) -> bool {
        let opcoes = sys::cui_input_opts { placeholder: ui.c(self.exemplo), width: Medida::Preencher.bruta(), ..Default::default() };
        // SAFETY: o ponteiro e a capacidade são os do vetor, e o texto termina em zero.
        let r = unsafe { sys::cui_search_ex(ui.ctx(), ui.c(self.id), campo.0.as_mut_ptr(), campo.0.len(), &opcoes) };
        r & sys::CUI_CHANGED != 0
    }
}

/// Campo de texto de uma linha.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Campo<'a> {
    id: &'a str,
    exemplo: &'a str,
}

impl<'a> Campo<'a> {
    /// `exemplo` aparece com o campo vazio e diz o que escrever.
    pub fn novo(id: &'a str, exemplo: &'a str) -> Self {
        Self { id, exemplo }
    }

    /// `true` quando o texto muda.
    pub fn mostrar(self, ui: &mut Ui, campo: &mut CampoTexto) -> bool {
        let opcoes = sys::cui_input_opts { placeholder: ui.c(self.exemplo), width: Medida::Preencher.bruta(), ..Default::default() };
        // SAFETY: o ponteiro e a capacidade são os do vetor, e o texto termina em zero.
        let r = unsafe { sys::cui_input_ex(ui.ctx(), ui.c(self.id), campo.0.as_mut_ptr(), campo.0.len(), &opcoes) };
        r & sys::CUI_CHANGED != 0
    }

    /// Como [`Campo::mostrar`], mas `true` quando o usuário aperta Enter no campo.
    pub fn enviado(self, ui: &mut Ui, campo: &mut CampoTexto) -> bool {
        let opcoes = sys::cui_input_opts { placeholder: ui.c(self.exemplo), width: Medida::Preencher.bruta(), ..Default::default() };
        // SAFETY: o ponteiro e a capacidade são os do vetor, e o texto termina em zero.
        let r = unsafe { sys::cui_input_ex(ui.ctx(), ui.c(self.id), campo.0.as_mut_ptr(), campo.0.len(), &opcoes) };
        r & sys::CUI_SUBMITTED != 0
    }
}

/// Texto de várias linhas, como uma anotação.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct AreaTexto<'a> {
    id: &'a str,
    exemplo: &'a str,
}

impl<'a> AreaTexto<'a> {
    pub fn nova(id: &'a str, exemplo: &'a str) -> Self {
        Self { id, exemplo }
    }

    /// `true` quando o texto muda.
    pub fn mostrar(self, ui: &mut Ui, campo: &mut CampoTexto) -> bool {
        let opcoes = sys::cui_input_opts { placeholder: ui.c(self.exemplo), width: Medida::Preencher.bruta(), ..Default::default() };
        // SAFETY: o ponteiro e a capacidade são os do vetor, e o texto termina em zero.
        let r = unsafe { sys::cui_textarea_ex(ui.ctx(), ui.c(self.id), campo.0.as_mut_ptr(), campo.0.len(), &opcoes) };
        r & sys::CUI_CHANGED != 0
    }
}

#[cfg(test)]
mod testes {
    use super::CampoTexto;

    #[test]
    fn define_sem_estourar_nem_cortar_letra_ao_meio() {
        let mut campo = CampoTexto::novo(5);
        campo.definir("abçdef");
        assert_eq!(campo.texto(), "abçd");
        campo.definir("aaaaç");
        assert_eq!(campo.texto(), "aaaa");
        campo.definir("x");
        assert_eq!(campo.texto(), "x");
    }
}
