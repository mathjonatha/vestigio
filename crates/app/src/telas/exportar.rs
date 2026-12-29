//! "Exportar laudo": quais arquivos, em que formato e para onde.

use std::path::PathBuf;

use design_system::dialogos::{abrir_documento, escolher_pasta};
use design_system::prelude::*;

use crate::estado::Estado;
use crate::painel_exportacao::{FORMATOS, PainelExportacao};

pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    let mut exportar = false;
    Rolagem::nova("exportar").margem(Espaco::L).espaco(Espaco::Xl).mostrar(ui, |ui| {
        Cabecalho::novo("Exportar laudo", "O PDF é para ler e entregar; a planilha, para filtrar e somar.").sem_acoes(ui);
        resultado(ui, &estado.exportacao);
        arquivos(ui, estado);
        opcoes(ui, &mut estado.exportacao);
        let painel = &estado.exportacao;
        let falta = painel.marcados.is_empty() || painel.pasta.is_none() || painel.ocupado;
        Caixa::linha().mostrar(ui, |ui| {
            exportar = Botao::primario("Exportar laudo").icone(Icone::EXPORTAR).desabilitado(falta).carregando(painel.ocupado).mostrar(ui);
        });
    });
    if exportar {
        estado.exportar();
    }
}

fn arquivos(ui: &mut Ui, estado: &mut Estado) {
    let lista: Vec<(u64, String)> = estado.prontos().map(|(i, _)| (i.id(), i.nome())).collect();
    let sem_laudo = estado.itens.len() - lista.len();
    let marcados = &mut estado.exportacao.marcados;
    Secao::nova("Arquivos", Icone::DOCUMENTO).mostrar(ui, |ui| {
        for (id, nome) in &lista {
            let mut marcado = marcados.contains(id);
            ui.escopo(&id.to_string(), |ui| {
                // O rótulo da caixa não quebra no meio de um nome sem espaços.
                if CaixaMarcar::nova(&encurtar(nome, if ui.estreita() { 24 } else { 70 })).mostrar(ui, &mut marcado) {
                    if marcado {
                        marcados.insert(*id);
                    } else {
                        marcados.remove(id);
                    }
                }
            });
        }
        if sem_laudo > 0 {
            Texto::secundario(&format!("Sem laudo, e por isso de fora: {sem_laudo}.")).mostrar(ui);
        }
        Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
            if Botao::discreto("Marcar todos").tamanho(Tamanho::Pequeno).mostrar(ui) {
                marcados.extend(lista.iter().map(|(id, _)| *id));
            }
            if Botao::discreto("Desmarcar todos").tamanho(Tamanho::Pequeno).mostrar(ui) {
                marcados.clear();
            }
        });
    });
}

/// O começo e o fim do nome, que é onde está a extensão.
fn encurtar(nome: &str, maximo: usize) -> String {
    let letras: Vec<char> = nome.chars().collect();
    if letras.len() <= maximo {
        return nome.to_owned();
    }
    let metade = maximo / 2;
    let comeco: String = letras[..metade].iter().collect();
    let fim: String = letras[letras.len() - metade..].iter().collect();
    format!("{comeco}…{fim}")
}

fn opcoes(ui: &mut Ui, painel: &mut PainelExportacao) {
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
    Secao::nova("Pasta de destino", Icone::PASTA).mostrar(ui, |ui| {
        match &painel.pasta {
            Some(pasta) => Texto::corpo(&pasta.to_string_lossy()).selecionavel().mostrar(ui),
            None => Texto::secundario("Nenhuma pasta escolhida. Nada é sobrescrito nela.").mostrar(ui),
        }
        Caixa::linha().mostrar(ui, |ui| {
            if Botao::novo("Escolher pasta").icone(Icone::PASTA_ABERTA).mostrar(ui)
                && let Some(pasta) = escolher_pasta(ui, "Escolha onde gravar o laudo")
            {
                painel.pasta = Some(PathBuf::from(pasta));
            }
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
