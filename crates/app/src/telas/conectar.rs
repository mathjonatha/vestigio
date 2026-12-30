//! "Conectar IA": quem pode pedir análises, de quais pastas, e o que foi pedido.

use std::path::PathBuf;

use design_system::dialogos::escolher_pasta;
use design_system::prelude::*;
use mcp::{Linha, Quadro, Situacao};

use crate::estado::Estado;
use crate::painel_ia::PainelIa;
use crate::servicos::ia::Pedido;

pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    let apoio = "Programas de IA deste computador podem analisar arquivos das pastas que você permitir.";
    if Topo::novo("Conectar IA", apoio).mostrar(ui, |_| {}) {
        estado.fechar_paineis();
    }
    let painel = &mut estado.ia;
    let mut pedido = None;
    Rolagem::nova("conectar").margem(Espaco::L).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Preencher).largura_maxima(LARGURA_DE_LEITURA).espaco(Espaco::Xl).mostrar(ui, |ui| {
            avisos(ui, painel);
            let Some(quadro) = &painel.quadro else {
                Caixa::linha().espaco(Espaco::S).mostrar(ui, |ui| {
                    giro(ui);
                    Texto::secundario("Procurando os programas de IA.").mostrar(ui);
                });
                return;
            };
            let livre = painel.ocupado == 0;
            pastas(ui, quadro, livre, &mut pedido);
            laudos(ui, quadro, livre, &mut pedido);
            programas(ui, quadro, livre, &mut pedido);
            registro(ui, quadro, livre, &mut pedido);
        });
    });
    if let Some(pedido) = pedido {
        painel.pedir(pedido);
    }
}

fn avisos(ui: &mut Ui, painel: &PainelIa) {
    if painel.quadro.as_ref().is_some_and(|q| q.config_ilegivel) {
        Alerta::novo("A configuração do app está ilegível", Tom::Perigo)
            .descricao("Nenhuma chamada é aceita. Conectar um programa ou escolher uma pasta cria uma configuração nova.")
            .mostrar(ui);
    }
    if let Some(arquivo) = painel.quadro.as_ref().and_then(|q| q.arquivo_preso.as_ref()) {
        let descricao = format!(
            "A IA fica sem resposta até ele poder ser gravado. Feche o programa que o está usando ou tire o \"somente \
             leitura\" de {}",
            arquivo.display()
        );
        Alerta::novo("Um arquivo do registro está preso", Tom::Perigo).descricao(&descricao).mostrar(ui);
    }
    let Some(aviso) = &painel.aviso else { return };
    Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xs).mostrar(ui, |ui| {
        Alerta::novo(&aviso.titulo, aviso.tom).descricao(&aviso.descricao).mostrar(ui);
        if let Some(trecho) = &aviso.trecho {
            Texto::mono(trecho).mostrar(ui);
            Caixa::linha().espaco(Espaco::Xs).mostrar(ui, |ui| {
                botao_copiar(ui, "copiar-trecho", trecho);
                Texto::legenda("Copiar o trecho").mostrar(ui);
            });
        }
    });
}

fn pastas(ui: &mut Ui, quadro: &Quadro, livre: bool, pedido: &mut Option<Pedido>) {
    Secao::nova("Pastas permitidas", Icone::PASTA).mostrar(ui, |ui| {
        if quadro.pastas.is_empty() {
            Texto::secundario("Nenhuma pasta: a IA não consegue analisar arquivo algum.").mostrar(ui);
        }
        for pasta in &quadro.pastas {
            let nome = pasta.to_string_lossy();
            ui.escopo(&nome, |ui| {
                Caixa::linha().largura(Medida::Preencher).espaco(Espaco::Xs).mostrar(ui, |ui| {
                    Texto::corpo(&quebrar_palavras(&nome, if ui.estreita() { 36 } else { 80 })).selecionavel().mostrar(ui);
                    if Botao::so_icone(Icone::REMOVER, "Não permitir mais esta pasta").desabilitado(!livre).mostrar(ui) {
                        *pedido = Some(Pedido::RemoverPasta(pasta.clone()));
                    }
                });
            });
        }
        Caixa::linha().mostrar(ui, |ui| {
            if Botao::novo("Adicionar pasta").icone(Icone::PASTA_ABERTA).desabilitado(!livre).mostrar(ui)
                && let Some(pasta) = escolher_pasta(ui, "Escolha uma pasta que a IA pode analisar")
            {
                *pedido = Some(Pedido::AdicionarPasta(PathBuf::from(pasta)));
            }
        });
    });
}

fn laudos(ui: &mut Ui, quadro: &Quadro, livre: bool, pedido: &mut Option<Pedido>) {
    Secao::nova("Pasta de laudos da IA", Icone::EXPORTAR).mostrar(ui, |ui| {
        match &quadro.pasta_de_laudos {
            Some(pasta) => Texto::corpo(&pasta.to_string_lossy()).selecionavel().mostrar(ui),
            None => Texto::secundario("Nenhuma: a IA não grava laudo algum.").mostrar(ui),
        }
        Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
            if Botao::novo("Escolher pasta").icone(Icone::PASTA_ABERTA).desabilitado(!livre).mostrar(ui)
                && let Some(pasta) = escolher_pasta(ui, "Escolha onde a IA pode gravar laudos")
            {
                *pedido = Some(Pedido::PastaDeLaudos(Some(PathBuf::from(pasta))));
            }
            if quadro.pasta_de_laudos.is_some() && Botao::novo("Não permitir").icone(Icone::FECHAR).desabilitado(!livre).mostrar(ui) {
                *pedido = Some(Pedido::PastaDeLaudos(None));
            }
        });
    });
}

fn programas(ui: &mut Ui, quadro: &Quadro, livre: bool, pedido: &mut Option<Pedido>) {
    Secao::nova("Programas de IA", Icone::CONECTAR).mostrar(ui, |ui| {
        Alerta::novo("Na nuvem, o que a IA recebe vai para o provedor dela", Tom::Informacao)
            .descricao(
                "Vão o nome e a pasta do arquivo, o autor, o programa que o fez, as datas e o restante do laudo. O título e o \
                 assunto ficam no app, porque costumam repetir o documento. Os bytes e o texto nunca são enviados.",
            )
            .mostrar(ui);
        for linha in &quadro.clientes {
            ui.escopo(linha.cliente.id(), |ui| programa(ui, linha, livre, pedido));
            separador(ui);
        }
    });
}

fn programa(ui: &mut Ui, linha: &Linha, livre: bool, pedido: &mut Option<Pedido>) {
    let cliente = linha.cliente;
    Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xs).mostrar(ui, |ui| {
        Caixa::linha().largura(Medida::Preencher).espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
            Texto::rotulo(cliente.nome()).mostrar(ui);
            let (texto, tom) = match linha.situacao {
                Situacao::NaoInstalado => ("Não instalado", Tom::Neutro),
                Situacao::Disponivel => ("Disponível", Tom::Informacao),
                Situacao::Conectado => ("Conectado", Tom::Sucesso),
                Situacao::ComErro(_) => ("Com erro", Tom::Perigo),
            };
            Selo::novo(texto, tom).mostrar(ui);
            if cliente.local() {
                Selo::novo("Modelo local", Tom::Neutro).icone(Icone::LOCAL).mostrar(ui);
            } else {
                Selo::novo("Modelo na nuvem", Tom::Atencao).icone(Icone::ORIGEM).mostrar(ui);
            }
        });
        if let Some(motivo) = &linha.bloqueio {
            Alerta::novo("Bloqueado: o servidor recusa tudo deste programa", Tom::Perigo)
                .descricao(&format!("{motivo}. Veja as chamadas recentes antes de liberar."))
                .mostrar(ui);
            Caixa::linha().mostrar(ui, |ui| {
                if Botao::novo("Liberar").tamanho(Tamanho::Pequeno).desabilitado(!livre).mostrar(ui) {
                    *pedido = Some(Pedido::Liberar(cliente));
                }
            });
        }
        if let Situacao::ComErro(motivo) = &linha.situacao {
            Texto::secundario(motivo).mostrar(ui);
        }
        if linha.situacao != Situacao::NaoInstalado {
            Texto::legenda(&linha.arquivo.to_string_lossy()).mostrar(ui);
        }
        botoes(ui, linha, livre, pedido);
    });
}

fn botoes(ui: &mut Ui, linha: &Linha, livre: bool, pedido: &mut Option<Pedido>) {
    let cliente = linha.cliente;
    let pode_conectar = matches!(linha.situacao, Situacao::Disponivel | Situacao::ComErro(_));
    if !pode_conectar && !linha.pode_desconectar {
        return;
    }
    Caixa::linha().largura(Medida::Preencher).espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
        let botao = |rotulo| Botao::novo(rotulo).tamanho(Tamanho::Pequeno).desabilitado(!livre);
        if pode_conectar && botao("Conectar").icone(Icone::CONECTAR).mostrar(ui) {
            *pedido = Some(Pedido::Conectar(cliente));
        }
        if linha.pode_desconectar && botao("Desconectar").icone(Icone::FECHAR).mostrar(ui) {
            *pedido = Some(Pedido::Desconectar(cliente));
        }
        if linha.situacao == Situacao::Conectado && botao("Testar conexão").icone(Icone::ATUALIZAR).mostrar(ui) {
            *pedido = Some(Pedido::Testar(cliente));
        }
    });
}

fn registro(ui: &mut Ui, quadro: &Quadro, livre: bool, pedido: &mut Option<Pedido>) {
    Secao::nova("Chamadas recentes", Icone::DATA).mostrar(ui, |ui| {
        if quadro.registro.is_empty() {
            Texto::secundario("Nenhuma IA chamou o app ainda.").mostrar(ui);
        }
        for entrada in &quadro.registro {
            Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
                Texto::corpo(&format!("{} · {} · {}", entrada.hora, entrada.cliente, entrada.ferramenta)).mostrar(ui);
                if !entrada.arquivo.is_empty() {
                    Texto::secundario(&entrada.arquivo).selecionavel().mostrar(ui);
                }
                let resultado = match entrada.vezes {
                    0 | 1 => entrada.resultado.clone(),
                    vezes => format!("{} ({vezes} vezes)", entrada.resultado),
                };
                Texto::legenda(&resultado).mostrar(ui);
            });
        }
        Caixa::linha().mostrar(ui, |ui| {
            if Botao::novo("Atualizar lista").tamanho(Tamanho::Pequeno).icone(Icone::ATUALIZAR).desabilitado(!livre).mostrar(ui) {
                *pedido = Some(Pedido::Atualizar);
            }
        });
    });
}
