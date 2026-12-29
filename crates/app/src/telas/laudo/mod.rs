//! O laudo do arquivo selecionado, lido de cima para baixo: o resumo, a história, as
//! datas, o que não combina, os dados e o que foi verificado.

mod alvo;
mod bytes;
mod filhos;
mod historia;
mod miniatura;
mod resumo;
mod verificacoes;

use design_system::dialogos::mostrar_na_pasta;
use design_system::prelude::*;
use nucleo::{Laudo, TipoSecao};
use relatorio::leitura;

use crate::partes::tabela_dados;
use crate::servicos::Resultado;
use crate::vista_laudo::VistaLaudo;

const ABAS: [&str; 3] = ["Laudo", "Bytes", "JSON"];

pub fn mostrar(ui: &mut Ui, resultado: &Resultado, aba: &mut usize, vista: &mut VistaLaudo) {
    // A rolagem precisa do pedido e o corpo, do resto da vista.
    let mut revelar = std::mem::take(&mut vista.revelar);
    let mut ir = None;
    Rolagem::nova("laudo").margem(Espaco::L).espaco(Espaco::L).revelar(&mut revelar).mostrar(ui, |ui| {
        Cabecalho::novo(&resultado.laudo.nome, &resultado.laudo.caminho).sem_acoes(ui);
        if let Some(quando) = &resultado.salvo_em {
            let descricao = "O arquivo pode ter mudado desde então: use \"Analisar de novo\" para conferir.";
            Alerta::novo(&format!("Laudo guardado em {quando}"), Tom::Informacao).descricao(descricao).mostrar(ui);
        }
        if let Some(motivo) = &vista.aviso {
            let descricao = quebrar_palavras(&format!("{motivo}. O laudo abaixo é o anterior."), 30).into_owned();
            Alerta::novo("Não foi possível analisar de novo", Tom::Atencao).descricao(&descricao).mostrar(ui);
        }
        Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
            vista.quer_comparar = Botao::novo("Comparar com outro").tamanho(Tamanho::Pequeno).mostrar(ui);
            let caminho = std::path::Path::new(&resultado.laudo.caminho);
            if Botao::discreto("Abrir pasta do arquivo").icone(Icone::PASTA_ABERTA).tamanho(Tamanho::Pequeno).mostrar(ui) {
                vista.sem_pasta = (!mostrar_na_pasta(caminho)).then(|| resultado.laudo.caminho.clone());
            }
        });
        if vista.sem_pasta.as_deref() == Some(resultado.laudo.caminho.as_str()) {
            Texto::secundario("O arquivo não está mais nesse lugar, ou é de rede: a pasta não foi aberta.").mostrar(ui);
        }
        Abas::novas("vista", &ABAS).mostrar(ui, aba);
        match *aba {
            0 => ir = corpo(ui, &resultado.laudo, &resultado.laudo.caminho, vista),
            1 => bytes::mostrar(ui, std::path::Path::new(&resultado.laudo.caminho), vista),
            _ => json(ui, &resultado.json),
        }
    });
    if let Some(ancora) = ir {
        revelar.pedir(ancora);
    }
    vista.revelar = revelar;
}

/// Um laudo inteiro. `prefixo` separa as âncoras e o que está aberto de um laudo dos de
/// outro, para um poder aparecer dentro de outro. Devolve a âncora que o usuário pediu.
fn corpo(ui: &mut Ui, laudo: &Laudo, prefixo: &str, vista: &mut VistaLaudo) -> Option<String> {
    let mut ir = None;
    ui.escopo(prefixo, |ui| {
        ir = resumo::mostrar(ui, laudo, prefixo);
        miniatura::mostrar(ui, laudo, vista);
        historia::cadeia(ui, laudo, vista);
        historia::datas(ui, laudo, prefixo, vista);
        let da_contradicao = verificacoes::contradicoes(ui, laudo, prefixo, vista);
        ir = ir.take().or(da_contradicao);
        secoes(ui, laudo, prefixo, vista);
        filhos::mostrar(ui, laudo, prefixo, vista);
        verificacoes::cobertura(ui, laudo, prefixo);
    });
    ir
}

fn secoes(ui: &mut Ui, laudo: &Laudo, prefixo: &str, vista: &mut VistaLaudo) {
    for (indice, secao) in laudo.secoes.iter().enumerate() {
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
        Caixa::coluna().largura(Medida::Preencher).ancora(&alvo::secao(prefixo, indice)).mostrar(ui, |ui| {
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
