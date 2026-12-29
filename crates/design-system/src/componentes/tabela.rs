use cui_sys as sys;

use crate::Ui;
use crate::tokens::Medida;
use crate::ui::Fecho;

pub struct Coluna<'a> {
    pub titulo: &'a str,
    pub largura: Medida,
}

impl<'a> Coluna<'a> {
    pub fn nova(titulo: &'a str, largura: Medida) -> Self {
        Self { titulo, largura }
    }
}

/// Linhas e colunas. Cada célula aceita qualquer componente.
/// Acima de umas mil linhas, use o "Data grid" do catálogo.
#[must_use = "chame .mostrar(ui, ...)"]
pub struct Tabela<'a> {
    id: &'a str,
    colunas: &'a [Coluna<'a>],
}

/// Recebe as linhas da tabela.
pub struct Linhas<'u, 'q> {
    ui: &'u mut Ui<'q>,
}

/// Recebe as células de uma linha, na ordem das colunas.
pub struct Celulas<'u, 'q> {
    ui: &'u mut Ui<'q>,
}

impl<'a> Tabela<'a> {
    pub fn nova(id: &'a str, colunas: &'a [Coluna<'a>]) -> Self {
        Self { id, colunas }
    }

    pub fn mostrar(self, ui: &mut Ui, linhas: impl FnOnce(&mut Linhas)) {
        let colunas: Vec<_> = self
            .colunas
            .iter()
            .map(|c| sys::cui_table_column { title: ui.c(c.titulo), width: c.largura.bruta(), ..Default::default() })
            .collect();
        // SAFETY: `colunas` vive até o fim da tabela, encerrada pelo Fecho antes dela.
        unsafe {
            if !sys::cui_table_begin_ex(ui.ctx(), ui.c(self.id), colunas.as_ptr(), colunas.len() as i32, core::ptr::null()) {
                return;
            }
        }
        let _fecho = Fecho { ctx: ui.ctx(), fechar: sys::cui_table_end };
        linhas(&mut Linhas { ui });
    }
}

impl Linhas<'_, '_> {
    pub fn linha(&mut self, celulas: impl FnOnce(&mut Celulas)) {
        // SAFETY: dentro de uma tabela aberta.
        unsafe { sys::cui_table_row(self.ui.ctx(), false) };
        celulas(&mut Celulas { ui: self.ui });
    }
}

impl Celulas<'_, '_> {
    pub fn celula(&mut self, conteudo: impl FnOnce(&mut Ui)) {
        // SAFETY: dentro de uma linha aberta.
        unsafe { sys::cui_table_cell(self.ui.ctx()) };
        conteudo(self.ui);
    }

    pub fn texto(&mut self, texto: &str) {
        // SAFETY: dentro de uma linha aberta; texto válido.
        unsafe { sys::cui_table_cell_text(self.ui.ctx(), self.ui.lido(texto)) }
    }
}
