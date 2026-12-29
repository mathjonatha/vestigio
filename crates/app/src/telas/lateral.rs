use design_system::prelude::*;

use super::{barra, procurar_arquivo, procurar_pasta};
use crate::estado::{Estado, FILTROS, Item, ORDENS, Situacao};
use crate::partes::meio;

pub fn largura(ui: &Ui) -> f32 {
    if ui.estreita() { 200.0 } else { 260.0 }
}

/// Lista dos arquivos abertos.
pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    Caixa::coluna().largura(Medida::Pontos(largura(ui))).altura(Medida::Preencher).fundo(Cor::SuperficieSuave).mostrar(ui, |ui| {
        barra::sobre_lateral(ui, estado);
        Caixa::coluna().preencher().margem(Espaco::S).espaco(Espaco::S).mostrar(ui, |ui| arquivos(ui, estado));
    });
}

/// Altura de uma linha da lista, com o respiro.
const LINHA: f32 = 34.0;

fn arquivos(ui: &mut Ui, estado: &mut Estado) {
    if Botao::primario("Adicionar arquivo").icone(Icone::ADICIONAR).largura_total().mostrar(ui) {
        procurar_arquivo(ui, estado);
    }
    if Botao::novo("Adicionar pasta").icone(Icone::PASTA).largura_total().mostrar(ui) {
        procurar_pasta(ui, estado);
    }
    Busca::nova("busca", "Buscar pelo nome").mostrar(ui, &mut estado.lista.busca);
    opcoes(ui, "filtro", "Mostrar", &FILTROS, &mut estado.lista.filtro);
    opcoes(ui, "ordem", "Ordem", &ORDENS, &mut estado.lista.ordem);
    andamento(ui, estado);

    let visiveis = estado.visiveis();
    let de = match visiveis.len() == estado.itens.len() {
        true => String::new(),
        false => format!(" ({} de {})", visiveis.len(), estado.itens.len()),
    };
    match &estado.casos.atual {
        Some((_, nome)) => secao_lateral(ui, &format!("Caso: {}{de}", curto(nome, 18))),
        None => secao_lateral(ui, &format!("Arquivos{de}")),
    }
    if visiveis.is_empty() {
        Texto::secundario("Nada com essa busca ou esse filtro.").mostrar(ui);
        return;
    }
    let painel = barra::painel_aberto(estado);
    // As setas andam pela lista. Num painel, elas são dos campos de texto dele.
    let passo = if painel { 0 } else { ui.seta_vertical() };
    if passo != 0 {
        estado.mover_selecao(passo);
        if let Some(linha) = estado.selecionado.and_then(|s| visiveis.iter().position(|&i| i == s)) {
            // Três linhas acima ficam à vista, para saber de onde se veio.
            ListaVirtual::ir_para(ui, "arquivos", linha.saturating_sub(3), LINHA);
        }
    }
    let mut escolhido = None;
    let letras = if ui.estreita() { 17 } else { 26 };
    ListaVirtual::nova("arquivos", visiveis.len(), LINHA).mostrar(ui, |ui, linha| {
        let indice = visiveis[linha];
        let item = &estado.itens[indice];
        let (icone, marca) = sinal(item);
        ui.escopo(&indice.to_string(), |ui| {
            let selecionado = !painel && estado.selecionado == Some(indice);
            if ItemLateral::novo(&meio(&item.nome(), letras), icone).marca(marca).selecionado(selecionado).mostrar(ui) {
                escolhido = Some(indice);
            }
        });
    });
    if let Some(indice) = escolhido {
        estado.selecionar(indice);
    }
}

/// Na janela estreita os segmentos cortariam os nomes: um botão passa à opção seguinte.
fn opcoes(ui: &mut Ui, id: &str, rotulo: &str, itens: &[&str], atual: &mut usize) {
    if !ui.estreita() {
        Segmentado::novo(id, itens).mostrar(ui, atual);
        return;
    }
    let texto = format!("{rotulo}: {}", itens[*atual % itens.len()]);
    ui.escopo(id, |ui| {
        if Botao::discreto(&texto).tamanho(Tamanho::Pequeno).largura_total().mostrar(ui) {
            *atual = (*atual + 1) % itens.len();
        }
    });
}

fn sinal(item: &Item) -> (Icone, Option<&'static str>) {
    match &item.situacao {
        Situacao::Analisando => (Icone::ARQUIVO, Some("...")),
        Situacao::Falhou(_) => (Icone::ERRO, None),
        Situacao::Cancelado => (Icone::CANCELADO, None),
        Situacao::Pronto(r) => {
            let icone = if r.laudo.alertas.is_empty() { Icone::ARQUIVO } else { Icone::ATENCAO };
            // Análise incompleta não pode parecer um arquivo sem problema.
            (icone, (!r.laudo.falhas.is_empty()).then_some("parcial"))
        }
    }
}

/// O que está em andamento, com o botão de parar, e o que a varredura não conseguiu.
fn andamento(ui: &mut Ui, estado: &mut Estado) {
    let (total, analisando) = (estado.itens.len(), estado.analisando());
    if estado.varrendo() {
        Progresso::indeterminado().rotulo("Procurando arquivos").mostrar(ui);
    } else if analisando > 1 {
        Progresso::novo((total - analisando) as f32 / total as f32).rotulo("Analisando").mostrar(ui);
    }
    if (estado.varrendo() || analisando > 1) && Botao::discreto("Parar").tamanho(Tamanho::Pequeno).mostrar(ui) {
        estado.parar();
    }
    let parados = estado.cancelados();
    if analisando == 0 && !estado.varrendo() && parados > 0 {
        let rotulo = if parados == 1 { "Retomar o que falta".to_owned() } else { format!("Retomar os {parados}") };
        if Botao::novo(&rotulo).icone(Icone::ATUALIZAR).largura_total().mostrar(ui) {
            estado.retomar();
        }
    }
    if let Some(aviso) = &estado.lista.aviso {
        Texto::legenda(aviso).mostrar(ui);
    }
}

/// O título da seção não quebra nem corta sozinho.
fn curto(texto: &str, letras: usize) -> String {
    match texto.char_indices().nth(letras) {
        Some((fim, _)) => format!("{}…", &texto[..fim]),
        None => texto.to_owned(),
    }
}
