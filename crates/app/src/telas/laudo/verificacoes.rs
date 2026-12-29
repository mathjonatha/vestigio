//! O que não combina e o que foi verificado.

use design_system::prelude::*;
use nucleo::{Forca, Laudo, Situacao};

use super::alvo;
use super::resumo::ver;
use crate::vista_laudo::VistaLaudo;

/// Uma seção só, com o que não combina; não são alertas, para não somar ruído. Devolve a
/// âncora do dado que o usuário pediu para ver.
pub fn contradicoes(ui: &mut Ui, laudo: &Laudo, prefixo: &str, vista: &mut VistaLaudo) -> Option<String> {
    if laudo.contradicoes.is_empty() {
        return None;
    }
    let mut ir = None;
    Caixa::coluna().largura(Medida::Preencher).ancora(&alvo::contradicoes(prefixo)).mostrar(ui, |ui| {
        Secao::nova("O que não combina", Icone::ATENCAO).mostrar(ui, |ui| {
            for (i, c) in laudo.contradicoes.iter().enumerate() {
                let forca = match c.forca {
                    Forca::Fraca => "fraca",
                    Forca::Media => "média",
                    Forca::Forte => "forte",
                };
                let descricao = format!("Indício de força {forca}. Explicação comum: {}", c.explicacao);
                Alerta::novo(&c.titulo, Tom::Atencao).descricao(&descricao).mostrar(ui);
                for (j, dado) in c.evidencias.iter().enumerate() {
                    let chave = format!("{prefixo}#contra{i}-{j}");
                    Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
                        let aberto = vista.abertos.contains(&chave);
                        if TextoLongo::novo(&chave, &format!("{}: {}", dado.campo, dado.valor)).mostrar(ui, aberto) {
                            vista.alternar(&chave);
                        }
                        Texto::legenda(&dado.fonte).mostrar(ui);
                        let onde = alvo::achar(laudo, prefixo, |d| d.campo == dado.campo && d.valor == dado.valor);
                        if let Some(ancora) = onde
                            && ui.escopo(&chave, ver)
                        {
                            ir = Some(ancora);
                        }
                    });
                }
            }
        });
    });
    ir
}

/// O que foi olhado e o que se esperava e não está no arquivo.
pub fn cobertura(ui: &mut Ui, laudo: &Laudo, prefixo: &str) {
    if laudo.cobertura.is_empty() {
        return;
    }
    Caixa::coluna().largura(Medida::Preencher).ancora(&alvo::cobertura(prefixo)).mostrar(ui, |ui| {
        Secao::nova("O que foi verificado", Icone::FATO).mostrar(ui, |ui| {
            for (situacao, rotulo) in
                [(Situacao::Verificado, "Verificado"), (Situacao::Falhou, "Falhou"), (Situacao::NaoSeAplica, "Não se aplica")]
            {
                let nomes: Vec<&str> = laudo.cobertura.iter().filter(|c| c.situacao == situacao).map(|c| &*c.analisador).collect();
                if !nomes.is_empty() {
                    Texto::corpo(&format!("{rotulo}: {}", nomes.join(", "))).mostrar(ui);
                }
            }
            for ausencia in &laudo.ausencias {
                Texto::corpo(&format!("Não encontrado: {}. {}", ausencia.o_que, ausencia.explicacao)).mostrar(ui);
            }
        });
    });
}
