/// Espaçamento na grade de 4 pontos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Espaco {
    #[default]
    Zero,
    /// 4: linhas de um mesmo texto.
    Xxs,
    /// 8: controles vizinhos.
    Xs,
    /// 12: itens de uma lista.
    S,
    /// 16: dentro de um grupo.
    M,
    /// 24: entre regiões.
    L,
    /// 32: entre seções.
    Xl,
    /// 48: entre seções grandes.
    Xxl,
}

impl Espaco {
    pub const fn pontos(self) -> f32 {
        match self {
            Self::Zero => 0.0,
            Self::Xxs => 4.0,
            Self::Xs => 8.0,
            Self::S => 12.0,
            Self::M => 16.0,
            Self::L => 24.0,
            Self::Xl => 32.0,
            Self::Xxl => 48.0,
        }
    }
}
