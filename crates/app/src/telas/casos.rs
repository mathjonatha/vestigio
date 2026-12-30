//! A tela "Casos": o caso aberto, um novo e os guardados.

use design_system::prelude::*;

use crate::estado::Estado;
use crate::painel_casos::Confirmacao;
use crate::partes::meio;

/// O que foi pedido na tela, feito depois de desenhar.
enum Pedido {
    Abrir(i64),
    Criar,
    Renomear,
    Fechar,
    Anotar,
}

pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    let apoio = "Os laudos ficam guardados neste computador. Os arquivos não são copiados.";
    if Topo::novo("Casos", apoio).mostrar(ui, |_| {}) {
        estado.fechar_paineis();
    }
    let mut pedido = None;
    Rolagem::nova("casos").margem(Espaco::L).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Preencher).largura_maxima(LARGURA_DE_LEITURA).espaco(Espaco::Xl).mostrar(ui, |ui| {
            if let Some(erro) = &estado.casos.erro {
                Alerta::novo("Os casos não puderam ser usados", Tom::Perigo).descricao(erro).mostrar(ui);
            }
            if !estado.casos.disponivel() {
                return;
            }
            if estado.casos.atual.is_some() {
                aberto(ui, estado, &mut pedido);
            }
            novo(ui, estado, &mut pedido);
            guardados(ui, estado, &mut pedido);
        });
    });
    match pedido {
        Some(Pedido::Abrir(id)) => estado.abrir_caso(id),
        Some(Pedido::Criar) => estado.criar_caso(&estado.casos.novo_nome.texto()),
        Some(Pedido::Renomear) => estado.renomear_caso(),
        Some(Pedido::Fechar) => estado.fechar_caso(),
        Some(Pedido::Anotar) => estado.anotar(),
        None => {}
    }
}

/// Um campo e, ao lado dele, o botão que o usa.
fn campo_e_botao(ui: &mut Ui, campo: impl FnOnce(&mut Ui), botao: impl FnOnce(&mut Ui)) {
    let linha = if ui.estreita() { Caixa::coluna() } else { Caixa::linha() };
    linha.largura(Medida::Preencher).espaco(Espaco::Xs).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Preencher).mostrar(ui, campo);
        Caixa::linha().mostrar(ui, botao);
    });
}

fn aberto(ui: &mut Ui, estado: &mut Estado, pedido: &mut Option<Pedido>) {
    Secao::nova("Caso aberto", Icone::PASTA_ABERTA).mostrar(ui, |ui| {
        Cartao::novo().mostrar(ui, |ui| {
            let mut renomear = false;
            campo_e_botao(
                ui,
                |ui| renomear = Campo::novo("nome-do-caso", "Nome do caso").enviado(ui, &mut estado.casos.nome),
                |ui| {
                    if Botao::novo("Renomear").mostrar(ui) {
                        *pedido = Some(Pedido::Renomear);
                    }
                },
            );
            if renomear {
                *pedido = Some(Pedido::Renomear);
            }
            Texto::rotulo("Anotações").mostrar(ui);
            let exemplo = "Só ficam aqui: não vão para o laudo nem para a IA";
            if AreaTexto::nova("anotacoes", exemplo).mostrar(ui, &mut estado.casos.anotacoes) {
                *pedido = Some(Pedido::Anotar);
            }
            Caixa::linha().largura(Medida::Preencher).espaco(Espaco::S).mostrar(ui, |ui| {
                Texto::legenda("Tudo é guardado na hora. Fechar o caso só esvazia a lista.").mostrar(ui);
                if Botao::novo("Fechar caso").tamanho(Tamanho::Pequeno).mostrar(ui) {
                    *pedido = Some(Pedido::Fechar);
                }
            });
        });
    });
}

fn novo(ui: &mut Ui, estado: &mut Estado, pedido: &mut Option<Pedido>) {
    let prontos = estado.prontos().count();
    Secao::nova("Novo caso", Icone::ADICIONAR).mostrar(ui, |ui| {
        let apoio = match prontos {
            0 => "Começa vazio: o que você analisar com ele aberto é guardado nele.".to_owned(),
            1 => "Já começa com o laudo da lista.".to_owned(),
            n => format!("Já começa com os {n} laudos da lista."),
        };
        Texto::secundario(&apoio).mostrar(ui);
        let mut criar = false;
        // Com um caso aberto, o destaque convidaria a duplicá-lo.
        let secundario = estado.casos.atual.is_some();
        campo_e_botao(
            ui,
            |ui| criar = Campo::novo("novo-caso", "Nome do novo caso").enviado(ui, &mut estado.casos.novo_nome),
            |ui| {
                let botao = if secundario { Botao::novo("Criar caso") } else { Botao::primario("Criar caso") };
                if botao.mostrar(ui) {
                    *pedido = Some(Pedido::Criar);
                }
            },
        );
        if criar {
            *pedido = Some(Pedido::Criar);
        }
    });
}

fn guardados(ui: &mut Ui, estado: &mut Estado, pedido: &mut Option<Pedido>) {
    let atual = estado.casos.atual.as_ref().map(|(id, _)| *id);
    let mut excluir = None;
    Secao::nova("Casos guardados", Icone::CASO).mostrar(ui, |ui| {
        if estado.casos.lista.is_empty() {
            Texto::secundario("Nenhum caso guardado ainda.").mostrar(ui);
        }
        let letras = if ui.estreita() { 30 } else { 70 };
        Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
            for caso in &estado.casos.lista {
                ui.escopo(&caso.id.to_string(), |ui| {
                    Caixa::linha().largura(Medida::Preencher).espaco(Espaco::Xs).mostrar(ui, |ui| {
                        let arquivos = if caso.arquivos == 1 { "1 arquivo".to_owned() } else { format!("{} arquivos", caso.arquivos) };
                        let apoio = format!("{arquivos} · criado em {}", caso.criado_em);
                        let aberto = atual == Some(caso.id);
                        let nome = meio(&caso.nome, letras);
                        let item = ItemLista::novo(&nome, &apoio, Icone::CASO).fim(aberto.then_some("aberto")).selecionado(aberto);
                        Caixa::coluna().largura(Medida::Preencher).mostrar(ui, |ui| {
                            if item.mostrar(ui) {
                                *pedido = Some(Pedido::Abrir(caso.id));
                            }
                        });
                        if Botao::so_icone(Icone::REMOVER, "Excluir caso").mostrar(ui) {
                            excluir = Some(caso.id);
                        }
                    });
                });
            }
        });
    });
    if let Some(id) = excluir {
        estado.casos.confirmar = Some(Confirmacao::Excluir(id));
    }
}

/// A pergunta antes de apagar algo guardado.
pub fn confirmar(ui: &mut Ui, estado: &mut Estado) {
    let Some(o_que) = estado.casos.confirmar else { return };
    let (titulo, descricao, acao) = match o_que {
        Confirmacao::Excluir(_) => (
            "Excluir o caso?",
            "Os laudos e as anotações guardados nele são apagados. Os arquivos analisados não são tocados.",
            "Excluir caso",
        ),
        Confirmacao::Tirar(_) => {
            ("Tirar o arquivo do caso?", "Os laudos guardados deste arquivo são apagados do caso. O arquivo não é tocado.", "Tirar do caso")
        }
    };
    let mut aberto = true;
    let mut confirmou = false;
    Dialogo::novo(titulo, descricao).mostrar(ui, &mut aberto, |ui| {
        let cancelou = Botao::novo("Cancelar").mostrar(ui);
        confirmou = Botao::perigo(acao).mostrar(ui);
        cancelou || confirmou
    });
    if !aberto {
        estado.casos.confirmar = None;
    }
    if confirmou {
        estado.confirmado(o_que);
    }
}
