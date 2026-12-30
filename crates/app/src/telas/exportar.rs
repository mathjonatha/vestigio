//! "Exportar laudo": quais arquivos, em que formato e para onde.

use std::path::PathBuf;

use design_system::dialogos::{abrir_documento, escolher_pasta};
use design_system::prelude::*;

use super::procurar_arquivo;
use crate::estado::Estado;
use crate::painel_exportacao::{FORMATOS, PainelExportacao};
use crate::partes::meio;

/// Mais arquivos que isto rolam num quadro próprio, e o resto da tela não foge.
const A_VISTA: usize = 8;
const LINHA: f32 = 32.0;

pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    let apoio = "O PDF é para ler e entregar; a planilha, para filtrar e somar.";
    if Topo::novo("Exportar laudo", apoio).mostrar(ui, |_| {}) {
        estado.fechar_paineis();
    }
    if estado.prontos().next().is_none() {
        Caixa::coluna().preencher().margem(Espaco::L).alinhar(Alinhar::Centro).distribuir(Distribuir::Centro).mostrar(ui, |ui| {
            let vazio =
                EstadoVazio::novo(Icone::DOCUMENTO, "Nenhum laudo para exportar", "Analise um arquivo e o laudo dele aparece aqui.");
            if vazio.acao("Adicionar arquivo").mostrar(ui) {
                procurar_arquivo(ui, estado);
            }
        });
        return;
    }
    Rolagem::nova("exportar").margem(Espaco::L).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Preencher).largura_maxima(LARGURA_DE_LEITURA).espaco(Espaco::Xl).mostrar(ui, |ui| {
            resultado(ui, &estado.exportacao);
            arquivos(ui, estado);
            opcoes(ui, &mut estado.exportacao);
        });
    });
    let painel = &estado.exportacao;
    let falta = painel.marcados.is_empty() || painel.pasta.is_none();
    let mut exportar = false;
    rodape(ui, &situacao(painel), |ui| {
        exportar = Botao::primario("Exportar laudo").icone(Icone::EXPORTAR).desabilitado(falta).carregando(painel.ocupado).mostrar(ui);
    });
    if exportar {
        estado.exportar();
    }
}

/// O que falta para exportar ou o que vai ser gravado.
fn situacao(painel: &PainelExportacao) -> String {
    match (painel.marcados.len(), &painel.pasta) {
        _ if painel.ocupado => "Gerando os documentos...".into(),
        // Quem está no fim da página não vê o resultado, que fica no começo dela.
        _ if matches!(painel.resultado, Some(Ok(_))) => "Exportado: os documentos estão no alto desta tela.".into(),
        _ if painel.resultado.is_some() => "Não foi exportado: o motivo está no alto desta tela.".into(),
        (0, _) => "Marque pelo menos um arquivo.".into(),
        (_, None) => "Falta escolher a pasta de destino.".into(),
        (1, Some(_)) => "1 arquivo pronto para exportar.".into(),
        (n, Some(_)) => format!("{n} arquivos prontos para exportar."),
    }
}

fn arquivos(ui: &mut Ui, estado: &mut Estado) {
    let lista: Vec<(u64, String)> = estado.prontos().map(|(i, _)| (i.id(), i.nome())).collect();
    let sem_laudo = estado.itens.len() - lista.len();
    let marcados = &mut estado.exportacao.marcados;
    Secao::nova("Arquivos", Icone::DOCUMENTO).mostrar(ui, |ui| {
        if lista.len() > 1 {
            let mut todos = lista.iter().all(|(id, _)| marcados.contains(id));
            let alguns = !todos && !marcados.is_empty();
            if CaixaMarcar::nova(&format!("Todos os {}", lista.len())).parcial(alguns).mostrar(ui, &mut todos) {
                marcados.clear();
                if todos {
                    marcados.extend(lista.iter().map(|(id, _)| *id));
                }
            }
            separador(ui);
        }
        let maximo = if ui.estreita() { 40 } else { 80 };
        let mut um = |ui: &mut Ui, (id, nome): &(u64, String)| {
            let mut marcado = marcados.contains(id);
            ui.escopo(&id.to_string(), |ui| {
                // O rótulo da caixa não quebra no meio de um nome sem espaços.
                if CaixaMarcar::nova(&meio(nome, maximo)).mostrar(ui, &mut marcado) {
                    if marcado {
                        marcados.insert(*id);
                    } else {
                        marcados.remove(id);
                    }
                }
            });
        };
        if lista.len() > A_VISTA {
            Caixa::coluna().largura(Medida::Preencher).altura(Medida::Pontos(LINHA * A_VISTA as f32)).mostrar(ui, |ui| {
                ListaVirtual::nova("para-exportar", lista.len(), LINHA).mostrar(ui, |ui, linha| um(ui, &lista[linha]));
            });
        } else {
            for item in &lista {
                um(ui, item);
            }
        }
        if sem_laudo > 0 {
            Texto::secundario(&format!("Sem laudo, e por isso de fora: {sem_laudo}.")).mostrar(ui);
        }
    });
}

fn opcoes(ui: &mut Ui, painel: &mut PainelExportacao) {
    Secao::nova("Pasta de destino", Icone::PASTA).mostrar(ui, |ui| {
        let (nome, apoio) = match &painel.pasta {
            Some(pasta) => (pasta.display().to_string(), "Nada é sobrescrito nela."),
            None => ("Nenhuma pasta escolhida".to_owned(), "É preciso escolher uma. Nada é sobrescrito nela."),
        };
        let letras = if ui.estreita() { 40 } else { 70 };
        LinhaAjuste::nova(&quebrar_palavras(&nome, letras), apoio).mostrar(ui, |ui| {
            if Botao::novo("Escolher pasta").icone(Icone::PASTA_ABERTA).mostrar(ui)
                && let Some(pasta) = escolher_pasta(ui, "Escolha onde gravar o laudo")
            {
                painel.pasta = Some(PathBuf::from(pasta));
            }
        });
    });
    Secao::nova("Formato", Icone::CODIGO).mostrar(ui, |ui| {
        Caixa::linha().mostrar(ui, |ui| {
            Segmentado::novo("formato", &FORMATOS).mostrar(ui, &mut painel.formato);
        });
        CaixaMarcar::nova("Gravar também o manifesto com os hashes").mostrar(ui, &mut painel.manifesto);
    });
    Secao::nova("No laudo (opcional)", Icone::IMPRESSAO_DIGITAL).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Preencher).largura_maxima(480.0).espaco(Espaco::Xs).mostrar(ui, |ui| {
            Campo::novo("responsavel", "Responsável").mostrar(ui, &mut painel.responsavel);
            Campo::novo("caso", "Caso").mostrar(ui, &mut painel.caso);
        });
    });
}

fn resultado(ui: &mut Ui, painel: &PainelExportacao) {
    match &painel.resultado {
        None => {}
        Some(Err(motivo)) => Alerta::novo("O laudo não foi exportado", Tom::Perigo).descricao(motivo).mostrar(ui),
        Some(Ok(gerados)) => Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::M).mostrar(ui, |ui| {
            Alerta::novo("Laudo exportado", Tom::Sucesso)
                .descricao("Guarde o SHA-256 de cada documento para conferir depois se é o mesmo.")
                .mostrar(ui);
            for gerado in gerados {
                let caminho = gerado.caminho.to_string_lossy();
                ui.escopo(&caminho, |ui| {
                    Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
                        Texto::corpo(&caminho).selecionavel().mostrar(ui);
                        Texto::mono(&gerado.sha256).mostrar(ui);
                        Caixa::linha().espaco(Espaco::Xs).mostrar(ui, |ui| {
                            if Botao::novo("Abrir arquivo").tamanho(Tamanho::Pequeno).mostrar(ui) {
                                abrir_documento(&caminho);
                            }
                            botao_copiar(ui, "copiar-hash", &gerado.sha256);
                        });
                    });
                });
            }
        }),
    }
}
