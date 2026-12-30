//! O laudo do arquivo selecionado, lido de cima para baixo: o resumo, a história, as
//! datas, o que não combina, os dados e o que foi verificado.

mod alvo;
mod bytes;
mod camera;
mod filhos;
mod historia;
mod miniatura;
mod resumo;
mod verificacoes;

pub use camera::confirmar_mapa;

use design_system::prelude::*;
use nucleo::{Laudo, Secao as SecaoDoLaudo, TipoSecao};
use relatorio::leitura;

use crate::partes::tabela_dados;
use crate::servicos::Resultado;
use crate::vista_laudo::VistaLaudo;

/// O laudo é para todos; o resto é para quem é técnico e fica atrás de uma aba só.
const ABAS: [&str; 2] = ["Laudo", "Dados técnicos"];

/// Largura do sumário ao lado do laudo.
pub const SUMARIO: f32 = 220.0;

/// `aba` é 0 no laudo, 1 nos bytes e 2 no JSON.
pub fn abas(ui: &mut Ui, aba: &mut usize) {
    let mut atual = (*aba).min(1);
    if Abas::novas("vista", &ABAS).mostrar(ui, &mut atual) {
        *aba = atual;
    }
}

/// As partes do laudo, quando não há lugar para o sumário ao lado.
pub fn ir_para(ui: &mut Ui, laudo: &Laudo, vista: &mut VistaLaudo) {
    Menu::novo("Ir para").icone(Icone::IR).mostrar(ui, |menu| {
        for (titulo, ancora) in partes(laudo, &laudo.caminho) {
            if menu.opcao(&titulo, false) {
                vista.revelar.pedir(ancora);
            }
        }
    });
}

pub fn mostrar(ui: &mut Ui, resultado: &Resultado, aba: &mut usize, vista: &mut VistaLaudo, com_sumario: bool) {
    // A rolagem precisa do pedido e o corpo, do resto da vista.
    let mut revelar = std::mem::take(&mut vista.revelar);
    let mut ir = None;
    let laudo = &resultado.laudo;
    Caixa::linha().preencher().alinhar(Alinhar::Esticar).mostrar(ui, |ui| {
        Rolagem::nova("laudo").margem(Espaco::L).espaco(Espaco::L).revelar(&mut revelar).mostrar(ui, |ui| {
            if *aba == 0 {
                avisos(ui, resultado, vista);
                ir = corpo(ui, laudo, &laudo.caminho, vista);
                return;
            }
            let mut vista_tecnica = *aba - 1;
            Caixa::linha().mostrar(ui, |ui| {
                Segmentado::novo("tecnicos", &["Bytes", "JSON"]).mostrar(ui, &mut vista_tecnica);
            });
            *aba = vista_tecnica + 1;
            match vista_tecnica {
                0 => bytes::mostrar(ui, std::path::Path::new(&laudo.caminho), vista),
                _ => json(ui, &resultado.json),
            }
        });
        if com_sumario && *aba == 0 {
            Caixa::coluna().largura(Medida::Pontos(SUMARIO)).margem(Espaco::M).margem_vertical(Espaco::L).espaco(Espaco::Xs).mostrar(
                ui,
                |ui| {
                    Texto::legenda("Neste laudo").mostrar(ui);
                    Sumario::novo("laudo", &partes(laudo, &laudo.caminho)).mostrar(ui);
                },
            );
        }
    });
    if let Some(ancora) = ir {
        revelar.pedir(ancora);
    }
    vista.revelar = revelar;
}

/// O que diz se o laudo na tela ainda vale, com o botão que resolve.
fn avisos(ui: &mut Ui, resultado: &Resultado, vista: &mut VistaLaudo) {
    if let Some(quando) = &resultado.salvo_em {
        let descricao = "O arquivo pode ter mudado desde então: analise de novo para conferir.";
        Alerta::novo(&format!("Laudo guardado em {quando}"), Tom::Informacao).descricao(descricao).mostrar(ui);
    }
    if let Some(motivo) = &vista.aviso {
        let descricao = quebrar_palavras(&format!("{motivo}. O laudo abaixo é o anterior."), 30).into_owned();
        Alerta::novo("Não foi possível analisar de novo", Tom::Atencao).descricao(&descricao).mostrar(ui);
    }
    if resultado.salvo_em.is_some() || !resultado.laudo.inalterado {
        Caixa::linha().mostrar(ui, |ui| {
            vista.quer_refazer = Botao::novo("Analisar de novo").icone(Icone::ATUALIZAR).tamanho(Tamanho::Pequeno).mostrar(ui);
        });
    }
}

/// As partes que este laudo tem, na ordem da tela: título e âncora.
fn partes(laudo: &Laudo, prefixo: &str) -> Vec<(String, String)> {
    let resumo = if laudo.alertas.is_empty() { "Resumo" } else { "Alertas e resumo" };
    let mut partes = vec![(resumo.to_owned(), alvo::resumo(prefixo))];
    let mut por = |mostra: bool, titulo: &str, ancora: String| {
        if mostra {
            partes.push((titulo.to_owned(), ancora));
        }
    };
    por(miniatura::ha(laudo), miniatura::TITULO, alvo::miniatura(prefixo));
    por(camera::ha(laudo), camera::titulo(laudo), alvo::camera(prefixo));
    por(historia::ha_cadeia(laudo), "Cadeia de origem", alvo::cadeia(prefixo));
    por(!laudo.linha_do_tempo.is_empty(), "Linha do tempo", alvo::datas(prefixo));
    por(!laudo.contradicoes.is_empty(), "O que não combina", alvo::contradicoes(prefixo));
    for (i, secao) in laudo.secoes.iter().enumerate() {
        por(true, &titulo_da_secao(secao).0, alvo::secao(prefixo, i));
    }
    por(!laudo.filhos.is_empty(), "Arquivos de dentro", alvo::filhos(prefixo));
    por(!laudo.cobertura.is_empty(), "O que foi verificado", alvo::cobertura(prefixo));
    partes
}

/// Uma parte do laudo a que o sumário e os botões "Ver no laudo" levam.
fn parte<R>(ui: &mut Ui, ancora: &str, conteudo: impl FnOnce(&mut Ui) -> R) -> R {
    Caixa::coluna().largura(Medida::Preencher).ancora(ancora).mostrar(ui, |ui| {
        marco_do_sumario(ui, ancora);
        conteudo(ui)
    })
}

/// Um laudo inteiro. `prefixo` separa as âncoras e o que está aberto de um laudo dos de
/// outro, para um poder aparecer dentro de outro. Devolve a âncora que o usuário pediu.
fn corpo(ui: &mut Ui, laudo: &Laudo, prefixo: &str, vista: &mut VistaLaudo) -> Option<String> {
    let mut ir = None;
    ui.escopo(prefixo, |ui| {
        ir = parte(ui, &alvo::resumo(prefixo), |ui| {
            Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::L).mostrar(ui, |ui| resumo::mostrar(ui, laudo, prefixo))
        });
        if miniatura::ha(laudo) {
            parte(ui, &alvo::miniatura(prefixo), |ui| miniatura::mostrar(ui, laudo, vista));
        }
        if camera::ha(laudo) {
            parte(ui, &alvo::camera(prefixo), |ui| camera::mostrar(ui, laudo, vista));
        }
        if historia::ha_cadeia(laudo) {
            parte(ui, &alvo::cadeia(prefixo), |ui| historia::cadeia(ui, laudo, vista));
        }
        if !laudo.linha_do_tempo.is_empty() {
            parte(ui, &alvo::datas(prefixo), |ui| historia::datas(ui, laudo, prefixo, vista));
        }
        if !laudo.contradicoes.is_empty() {
            let pedida = parte(ui, &alvo::contradicoes(prefixo), |ui| verificacoes::contradicoes(ui, laudo, prefixo, vista));
            ir = ir.take().or(pedida);
        }
        secoes(ui, laudo, prefixo, vista);
        if !laudo.filhos.is_empty() {
            parte(ui, &alvo::filhos(prefixo), |ui| filhos::mostrar(ui, laudo, prefixo, vista));
        }
        if !laudo.cobertura.is_empty() {
            parte(ui, &alvo::cobertura(prefixo), |ui| verificacoes::cobertura(ui, laudo));
        }
    });
    ir
}

fn titulo_da_secao(secao: &SecaoDoLaudo) -> (String, Icone) {
    let (titulo, icone) = match secao.tipo {
        TipoSecao::Identificacao => ("Identificação", Icone::DOCUMENTO),
        TipoSecao::Integridade => ("Integridade", Icone::IMPRESSAO_DIGITAL),
        TipoSecao::Sistema => ("Arquivo no disco", Icone::DATA),
        TipoSecao::Origem => ("Origem", Icone::ORIGEM),
        TipoSecao::Metadados => ("Metadados", Icone::CODIGO),
    };
    let titulo = match &secao.grupo {
        Some(grupo) => format!("{titulo}: {grupo}"),
        None => titulo.to_owned(),
    };
    (titulo, icone)
}

fn secoes(ui: &mut Ui, laudo: &Laudo, prefixo: &str, vista: &mut VistaLaudo) {
    for (indice, secao) in laudo.secoes.iter().enumerate() {
        let (titulo, icone) = titulo_da_secao(secao);
        parte(ui, &alvo::secao(prefixo, indice), |ui| {
            Secao::nova(&titulo, icone).mostrar(ui, |ui| {
                tabela_dados(ui, &titulo, &leitura::juntar(&secao.dados), &alvo::linha(prefixo, indice), vista);
            });
        });
    }
}

fn json(ui: &mut Ui, json: &str) {
    Caixa::linha().largura(Medida::Preencher).espaco(Espaco::Xs).mostrar(ui, |ui| {
        Texto::secundario("O laudo completo, como o comando analisar gera.").mostrar(ui);
        botao_copiar(ui, "copiar-json", json);
    });
    VisorJson::novo("json", json).mostrar(ui);
}
