//! A cadeia de origem e a linha do tempo.

use design_system::prelude::*;
use nucleo::{Etapa, Laudo, Marco, Passo, Peso};
use relatorio::leitura;

use crate::servicos::historico::Busca;
use crate::vista_laudo::VistaLaudo;

/// Datas mostradas antes de pedir o resto: um documento pode ter centenas.
const DATAS_FECHADAS: usize = 12;

pub fn cadeia(ui: &mut Ui, laudo: &Laudo, vista: &mut VistaLaudo) {
    if laudo.cadeia.is_empty() && laudo.lacunas.is_empty() {
        return;
    }
    Secao::nova("Cadeia de origem", Icone::ORIGEM).mostrar(ui, |ui| {
        let total = laudo.cadeia.len();
        for (i, passo) in laudo.cadeia.iter().enumerate() {
            let mut titulo = format!("{}: {}", leitura::etapa(passo.etapa), passo.frase);
            // A frase de "Guardado" termina em "desde".
            if let (Etapa::Guardado, Some(quando)) = (passo.etapa, passo.quando) {
                titulo = format!("{titulo} {quando}");
            }
            let icone = match passo.etapa {
                Etapa::Feito => Icone::DOCUMENTO,
                Etapa::GravadoDeNovo => Icone::ATUALIZAR,
                // A mesma etapa serve para a que confere e para a que não: o selo é só dela.
                Etapa::Assinado if passo.frase.contains("não") => Icone::ATENCAO,
                Etapa::Assinado => Icone::FATO,
                Etapa::Baixado => Icone::ORIGEM,
                Etapa::Guardado => Icone::DATA,
                Etapa::Aberto => Icone::ARQUIVO,
                Etapa::Impresso => Icone::DOCUMENTO,
                Etapa::Excluido => Icone::REMOVER,
                Etapa::Entregue => Icone::ENVIAR_ARQUIVO,
            };
            let tom = match passo.peso {
                Peso::Fato if passo.etapa == Etapa::Assinado && passo.frase.contains("não") => Tom::Atencao,
                Peso::Fato => Tom::Sucesso,
                Peso::IndicioForte => Tom::Informacao,
                Peso::IndicioFraco => Tom::Neutro,
            };
            ItemLinhaDoTempo::novo(&titulo).descricao(&sobre(ui, passo)).icone(icone).tom(tom).ultimo(i + 1 == total).mostrar(ui);
        }
        if !laudo.lacunas.is_empty() {
            let linhas: Vec<String> = laudo.lacunas.iter().map(|l| format!("• {l}")).collect();
            Texto::rotulo("Não se sabe").mostrar(ui);
            Texto::secundario(&linhas.join("\n")).mostrar(ui);
        }
        Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
            if vista.procurando {
                giro(ui);
                Texto::secundario("Procurando...").mostrar(ui);
                return;
            }
            for (busca, rotulo, icone) in [
                (Busca::Navegadores, "Procurar nos navegadores", Icone::HISTORICO),
                (Busca::EsteComputador, "Procurar neste computador", Icone::BUSCA),
            ] {
                if Botao::novo(rotulo).icone(icone).tamanho(Tamanho::Pequeno).mostrar(ui) {
                    vista.quer_procurar = Some(busca);
                }
            }
        });
    });
}

/// Peso, data, fonte, o que veio do arquivo e o que o passo não mostra.
fn sobre(ui: &Ui, passo: &Passo) -> String {
    // O título de "Guardado" já leva a data.
    let quando = passo.quando.filter(|_| passo.etapa != Etapa::Guardado);
    let mut linhas = vec![match quando {
        Some(quando) => format!("{} · {quando} · {}", leitura::peso(passo.peso), passo.fonte),
        None => format!("{} · {}", leitura::peso(passo.peso), passo.fonte),
    }];
    linhas.extend(passo.detalhe.clone());
    linhas.push(format!("Não mostra: {}", passo.nao_mostra));
    let maximo = ((ui.area().0 - 480.0) / 8.0).clamp(28.0, 90.0) as usize;
    quebrar_palavras(&linhas.join("\n"), maximo).into_owned()
}

/// As datas do documento e, à parte, as desta cópia no disco.
pub fn datas(ui: &mut Ui, laudo: &Laudo, prefixo: &str, vista: &mut VistaLaudo) {
    if laudo.linha_do_tempo.is_empty() {
        return;
    }
    Secao::nova("Linha do tempo", Icone::DATA).mostrar(ui, |ui| {
        for do_sistema in [false, true] {
            let marcos: Vec<&Marco> = laudo.linha_do_tempo.iter().filter(|m| m.do_sistema == do_sistema).collect();
            if marcos.is_empty() {
                continue;
            }
            Texto::rotulo(leitura::grupo_de_datas(do_sistema)).mostrar(ui);
            let chave = format!("{prefixo}#datas-{do_sistema}");
            let aberta = vista.abertos.contains(&chave);
            let visiveis = if aberta { marcos.len() } else { marcos.len().min(DATAS_FECHADAS) };
            for (i, marco) in marcos[..visiveis].iter().enumerate() {
                item(ui, marco, i + 1 == visiveis);
            }
            if marcos.len() > DATAS_FECHADAS {
                let rotulo = if aberta { "Mostrar menos".to_owned() } else { format!("Mostrar as {} datas", marcos.len()) };
                let clicado = ui.escopo(&chave, |ui| {
                    let mut clicado = false;
                    Caixa::linha().mostrar(ui, |ui| clicado = Botao::discreto(&rotulo).tamanho(Tamanho::Pequeno).mostrar(ui));
                    clicado
                });
                if clicado {
                    vista.alternar(&chave);
                }
            }
        }
    });
}

fn item(ui: &mut Ui, marco: &Marco, ultimo: bool) {
    let titulo = format!("{} · {}", marco.quando, marco.o_que);
    let certeza = match marco.certeza {
        nucleo::Certeza::Fato => "fato",
        nucleo::Certeza::Indicio => "indício",
    };
    let mut linhas = vec![format!("{certeza} · {}", marco.fonte)];
    linhas.extend(leitura::faixa(marco));
    if marco.contradito {
        linhas.push("Contradita: veja \"O que não combina\".".into());
    }
    let descricao = linhas.join("\n");
    let item = ItemLinhaDoTempo::novo(&titulo).descricao(&descricao).ultimo(ultimo);
    match marco.contradito {
        true => item.icone(Icone::ATENCAO).tom(Tom::Atencao),
        false => item,
    }
    .mostrar(ui);
}
