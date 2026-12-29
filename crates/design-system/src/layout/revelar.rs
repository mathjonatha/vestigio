/// Pedido para rolar uma área até uma [`crate::layout::Caixa`] com âncora. Guarde no estado
/// da tela e passe à [`crate::layout::Rolagem::revelar`].
#[derive(Clone, Debug, Default)]
pub struct Revelar {
    alvo: Option<String>,
    /// Quadros que ainda tentam: a caixa precisa ter sido desenhada uma vez.
    quadros: u8,
}

impl Revelar {
    pub fn pedir(&mut self, ancora: impl Into<String>) {
        *self = Self { alvo: Some(ancora.into()), quadros: 3 };
    }

    pub(crate) fn alvo(&self) -> Option<&str> {
        self.alvo.as_deref()
    }

    /// `true` enquanto for preciso desenhar de novo.
    pub(crate) fn passar(&mut self) -> bool {
        self.quadros = self.quadros.saturating_sub(1);
        if self.quadros == 0 {
            self.alvo = None;
        }
        self.alvo.is_some()
    }
}
