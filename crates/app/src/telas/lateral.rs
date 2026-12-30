//! A navegação: adicionar arquivos, os destinos do app e a lista do que está aberto.

use design_system::prelude::*;

use super::acoes::{self, Acao};
use super::{procurar_arquivo, procurar_pasta};
use crate::estado::{Estado, FILTROS, Item, ORDENS, Situacao, Tela};
use crate::partes::meio;

pub const LARGURA: f32 = 260.0;
/// Altura de uma linha da lista, com o respiro.
const LINHA: f32 = 34.0;

const DESTINOS: [(Tela, &str, Icone); 5] = [
    (Tela::Arquivos, "Arquivos", Icone::DOCUMENTO),
    (Tela::Comparar, "Comparar", Icone::COMPARAR),
    (Tela::Casos, "Casos", Icone::CASO),
    (Tela::Exportar, "Exportar laudo", Icone::EXPORTAR),
    (Tela::ConectarIa, "Conectar IA", Icone::CONECTAR),
];

/// A lateral está ao lado do conteúdo. Na janela estreita ela só abre por cima.
pub fn fixa(ui: &Ui, estado: &Estado) -> bool {
    estado.lateral_aberta && !ui.estreita()
}

pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    Caixa::coluna().largura(Medida::Pontos(LARGURA)).altura(Medida::Preencher).fundo(Cor::SuperficieSuave).mostrar(ui, |ui| {
        Caixa::coluna().preencher().margem(Espaco::S).espaco(Espaco::S).mostrar(ui, |ui| conteudo(ui, estado));
    });
}

/// Na janela estreita: a mesma navegação, por cima do conteúdo.
pub fn gaveta(ui: &mut Ui, estado: &mut Estado) {
    let mut aberta = estado.gaveta && ui.estreita();
    Gaveta::nova(crate::NOME, 320.0).mostrar(ui, &mut aberta, |ui| {
        Caixa::coluna().preencher().espaco(Espaco::S).mostrar(ui, |ui| conteudo(ui, estado));
    });
    estado.gaveta &= aberta;
}

fn conteudo(ui: &mut Ui, estado: &mut Estado) {
    // Uma ação principal por tela: nas outras, o destaque é da tarefa delas.
    let secundario = estado.tela() != Tela::Arquivos;
    match BotaoDividido::novo("Adicionar arquivo", Icone::ADICIONAR, &[("Adicionar pasta", Icone::PASTA)])
        .secundario(secundario)
        .mostrar(ui)
    {
        Some(0) => procurar_arquivo(ui, estado),
        Some(_) => procurar_pasta(ui, estado),
        None => {}
    }
    destinos(ui, estado);
    if !estado.itens.is_empty() || estado.varrendo() {
        arquivos(ui, estado);
    }
}

fn destinos(ui: &mut Ui, estado: &mut Estado) {
    let atual = estado.tela();
    let mut destino = None;
    if ui.baixa() {
        Caixa::linha().espaco(Espaco::Xxs).mostrar(ui, |ui| {
            for (tela, nome, icone) in DESTINOS {
                if Botao::so_icone(icone, nome).selecionado(tela == atual).mostrar(ui) {
                    destino = Some(tela);
                }
            }
        });
    } else {
        let total = estado.itens.len().to_string();
        Caixa::coluna().largura(Medida::Preencher).mostrar(ui, |ui| {
            for (tela, nome, icone) in DESTINOS {
                let marca = (tela == Tela::Arquivos && !estado.itens.is_empty()).then_some(total.as_str());
                if ItemLateral::novo(nome, icone).marca(marca).selecionado(tela == atual).grupo("destinos").mostrar(ui) {
                    destino = Some(tela);
                }
            }
        });
    }
    if let Some(tela) = destino {
        estado.ir_para(tela);
    }
}

fn arquivos(ui: &mut Ui, estado: &mut Estado) {
    let visiveis = estado.visiveis();
    let de = match visiveis.len() == estado.itens.len() {
        true => String::new(),
        false => format!(" ({} de {})", visiveis.len(), estado.itens.len()),
    };
    match &estado.casos.atual {
        Some((_, nome)) => secao_lateral(ui, &format!("Caso: {}{de}", curto(nome, 18))),
        None => secao_lateral(ui, &format!("Abertos agora{de}")),
    }
    Caixa::linha().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Preencher).mostrar(ui, |ui| {
            Busca::nova("busca", "Buscar pelo nome").mostrar(ui, &mut estado.lista.busca);
        });
        filtrar_e_ordenar(ui, estado);
    });
    // O filtro fica num menu: ligado, ele precisa aparecer, ou faltariam arquivos sem explicação.
    if estado.lista.filtro != 0 {
        let rotulo = format!("Só {}", FILTROS[estado.lista.filtro].to_lowercase());
        if Botao::novo(&rotulo).icone(Icone::FECHAR).dica("Mostrar todos").tamanho(Tamanho::Pequeno).mostrar(ui) {
            estado.lista.filtro = 0;
        }
    }
    andamento(ui, estado);
    if visiveis.is_empty() {
        if !estado.itens.is_empty() {
            Texto::secundario("Nada com essa busca ou esse filtro.").mostrar(ui);
        }
        return;
    }
    lista(ui, estado, &visiveis);
}

fn filtrar_e_ordenar(ui: &mut Ui, estado: &mut Estado) {
    Menu::so_icone(Icone::FILTRAR, "Filtrar e ordenar").mostrar(ui, |menu| {
        for (titulo, opcoes, atual) in [("Mostrar", FILTROS, &mut estado.lista.filtro), ("Ordenar por", ORDENS, &mut estado.lista.ordem)] {
            menu.titulo(titulo);
            for (i, nome) in opcoes.iter().enumerate() {
                if menu.opcao(nome, *atual == i) {
                    *atual = i;
                }
            }
        }
    });
}

fn lista(ui: &mut Ui, estado: &mut Estado, visiveis: &[usize]) {
    let nos_arquivos = estado.tela() == Tela::Arquivos;
    // As setas andam pela lista. Nas outras telas, elas são dos campos de texto.
    let passo = if nos_arquivos { ui.seta_vertical() } else { 0 };
    if passo != 0 {
        estado.mover_selecao(passo);
        if let Some(linha) = estado.selecionado.and_then(|s| visiveis.iter().position(|&i| i == s)) {
            // Três linhas acima ficam à vista, para saber de onde se veio.
            ListaVirtual::ir_para(ui, "arquivos", linha.saturating_sub(3), LINHA);
        }
    }
    let mut escolhido = None;
    let mut acao = None;
    ListaVirtual::nova("arquivos", visiveis.len(), LINHA).mostrar(ui, |ui, linha| {
        let indice = visiveis[linha];
        let item = &estado.itens[indice];
        let (icone, marca) = sinal(item);
        ui.escopo(&indice.to_string(), |ui| {
            let selecionado = nos_arquivos && estado.selecionado == Some(indice);
            let nome = meio(&item.nome(), 26);
            let linha = ItemLateral::novo(&nome, icone).marca(marca).grupo("arquivos");
            if linha.selecionado(selecionado).mostrar(ui) {
                escolhido = Some(indice);
            }
            menu_de_contexto(ui, "acoes", |menu| {
                if matches!(item.situacao, Situacao::Pronto(_)) && menu.item("Comparar com outro", Icone::COMPARAR) {
                    acao = Some((indice, Acao::Comparar));
                }
                if let Some(a) = acoes::itens(menu, item, estado.casos.atual.is_some()) {
                    acao = Some((indice, a));
                }
            });
        });
    });
    if let Some(indice) = escolhido {
        estado.selecionar(indice);
    }
    if let Some((indice, acao)) = acao {
        acoes::aplicar(estado, indice, acao);
    }
}

fn sinal(item: &Item) -> (Icone, Option<&'static str>) {
    match &item.situacao {
        Situacao::Analisando => (Icone::DATA, None),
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
    if (estado.varrendo() || analisando > 1) && Botao::novo("Parar").icone(Icone::FECHAR).tamanho(Tamanho::Pequeno).mostrar(ui) {
        estado.parar();
    }
    let parados = estado.cancelados();
    if analisando == 0 && !estado.varrendo() && parados > 0 {
        let rotulo = if parados == 1 { "Retomar o que falta".to_owned() } else { format!("Retomar os {parados}") };
        if Botao::novo(&rotulo).icone(Icone::ATUALIZAR).tamanho(Tamanho::Pequeno).mostrar(ui) {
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
