use design_system::prelude::*;
use nucleo::Laudo;
use relatorio::leitura;

use super::alvo;

/// O que decide a leitura, antes dos dados: alertas, falhas, o que não combina e uma frase
/// da história. Devolve a âncora que
/// o usuário pediu para ver.
pub fn mostrar(ui: &mut Ui, laudo: &Laudo, prefixo: &str) -> Option<String> {
    let mut ir = None;
    for (indice, alerta) in laudo.alertas.iter().enumerate() {
        // O arquivo ter mudado invalida o laudo inteiro.
        let tom = if alerta.titulo == nucleo::ARQUIVO_MUDOU { Tom::Perigo } else { Tom::Atencao };
        let mut descricao = com_detalhe(&alerta.descricao, alerta.detalhe.as_deref());
        // O que foi achado vai dentro do quadro do alerta.
        for linha in leitura::achados(laudo, &alerta.titulo, alerta.detalhe.as_deref()) {
            descricao.push('\n');
            descricao.push_str(&linha);
        }
        // Passando disto numa palavra, o alerta poria o texto fora do quadro.
        let descricao = quebrar_palavras(&descricao, 30);
        let ancora = alvo::do_alerta(laudo, prefixo, &alerta.titulo).or_else(|| {
            let (filho, linha) = leitura::filho_do_alerta(laudo, &alerta.titulo, alerta.detalhe.as_deref())?;
            Some(alvo::do_filho(prefixo, filho, linha))
        });
        grupo(ui, &format!("alerta-{indice}"), ancora, &mut ir, |ui| {
            Alerta::novo(&alerta.titulo, tom).descricao(&descricao).mostrar(ui);
        });
    }
    for (indice, falha) in laudo.falhas.iter().enumerate() {
        let motivo = com_detalhe(&falha.motivo, falha.detalhe.as_deref());
        // Um caminho sem espaços poria o texto fora do quadro.
        let motivo = quebrar_palavras(&motivo, 30).into_owned();
        let ancora = alvo::do_analisador(laudo, prefixo, &falha.analisador).unwrap_or_else(|| alvo::cobertura(prefixo));
        grupo(ui, &format!("falha-{indice}"), Some(ancora), &mut ir, |ui| {
            Alerta::novo(&format!("Análise incompleta: {}", falha.analisador), Tom::Perigo).descricao(&motivo).mostrar(ui);
        });
    }
    Secao::nova("Resumo", Icone::DOCUMENTO).mostrar(ui, |ui| {
        if laudo.alertas.is_empty() && laudo.falhas.is_empty() && laudo.contradicoes.is_empty() {
            Texto::corpo("Nenhum alerta, falha ou contradição. Isso não prova que o arquivo é autêntico.").mostrar(ui);
        }
        for (indice, c) in laudo.contradicoes.iter().enumerate() {
            let ancora = Some(alvo::contradicoes(prefixo));
            grupo(ui, &format!("contradicao-{indice}"), ancora, &mut ir, |ui| {
                Texto::corpo(&format!("Não combina: {}", c.titulo)).mostrar(ui);
            });
        }
        if let Some(frase) = leitura::frase(laudo) {
            Texto::corpo(&frase).mostrar(ui);
        }
    });
    ir
}

/// O conteúdo e, junto dele, o botão que leva ao dado.
fn grupo(ui: &mut Ui, chave: &str, ancora: Option<String>, ir: &mut Option<String>, conteudo: impl FnOnce(&mut Ui)) {
    ui.escopo(chave, |ui| {
        Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
            conteudo(ui);
            if let Some(ancora) = ancora
                && ver(ui)
            {
                *ir = Some(ancora);
            }
        });
    });
}

/// O botão que leva ao dado.
pub fn ver(ui: &mut Ui) -> bool {
    let mut clicado = false;
    Caixa::linha().mostrar(ui, |ui| clicado = Botao::novo("Ver no laudo").icone(Icone::IR).tamanho(Tamanho::Pequeno).mostrar(ui));
    clicado
}

/// O texto do programa seguido do que veio do arquivo.
fn com_detalhe(texto: &str, detalhe: Option<&str>) -> String {
    match detalhe {
        Some(detalhe) => format!("{texto} ({detalhe})"),
        None => texto.to_owned(),
    }
}
