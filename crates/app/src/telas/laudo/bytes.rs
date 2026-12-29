//! A aba "Bytes": a janela lida sob demanda, ir a uma posição e procurar.

use std::path::Path;

use design_system::prelude::*;

use crate::visor_bytes::JANELA;
use crate::vista_laudo::VistaLaudo;

const ALTURA: f32 = 480.0;

pub fn mostrar(ui: &mut Ui, caminho: &Path, vista: &mut VistaLaudo) {
    let avisar = vista.avisar.clone();
    let visor = &mut vista.bytes;
    visor.abrir(caminho);
    visor.receber(&avisar);
    if let Some(aviso) = &visor.aviso
        && visor.dados.is_empty()
    {
        EstadoVazio::novo(Icone::BYTES, "Não há bytes para mostrar", aviso).mostrar(ui);
        return;
    }
    if visor.tamanho == 0 {
        EstadoVazio::novo(Icone::BYTES, "O arquivo está vazio", "Não há bytes para mostrar.").mostrar(ui);
        return;
    }
    let fim = visor.inicio + visor.dados.len() as u64;
    Texto::secundario(&format!("Bytes {} a {} de {}.", visor.inicio, fim.saturating_sub(1), visor.tamanho)).mostrar(ui);
    if let Some((nome, posicao, tamanho)) = visor.assinatura {
        let ultimo = posicao + tamanho - 1;
        Texto::legenda(&format!("Assinatura no começo do arquivo: {nome} (bytes {posicao} a {ultimo}).")).mostrar(ui);
    }
    if visor.mudou {
        Alerta::novo("O arquivo mudou desde que foi aberto aqui", Tom::Atencao)
            .descricao("O que está na tela pode misturar o antes e o depois.")
            .mostrar(ui);
        Caixa::linha().mostrar(ui, |ui| {
            if Botao::novo("Recarregar o arquivo").icone(Icone::ATUALIZAR).tamanho(Tamanho::Pequeno).mostrar(ui) {
                visor.recarregar();
            }
        });
    }
    let estreita = ui.estreita();
    let linha = || if estreita { Caixa::coluna() } else { Caixa::linha() };
    linha().largura(Medida::Preencher).espaco(Espaco::Xs).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Pontos(220.0)).mostrar(ui, |ui| {
            if Campo::novo("ir-bytes", "Posição: 4096 ou 0x1000").enviado(ui, &mut visor.ir) {
                visor.ir_para_o_campo();
            }
        });
        Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
            if Botao::novo("Ir").tamanho(Tamanho::Pequeno).mostrar(ui) {
                visor.ir_para_o_campo();
            }
            if visor.inicio > 0 && Botao::discreto("Anterior").tamanho(Tamanho::Pequeno).mostrar(ui) {
                visor.janela_anterior();
            }
            if visor.inicio + JANELA < visor.tamanho && Botao::discreto("Seguinte").tamanho(Tamanho::Pequeno).mostrar(ui) {
                visor.proxima_janela();
            }
        });
    });
    linha().largura(Medida::Preencher).espaco(Espaco::Xs).mostrar(ui, |ui| {
        Segmentado::novo("modo-bytes", &["Texto", "Hexadecimal"]).mostrar(ui, &mut visor.modo);
        let exemplo = if visor.modo == 1 { "Ex.: 25 25 45 4F 46" } else { "Procurar um texto" };
        Caixa::coluna().largura(Medida::Preencher).mostrar(ui, |ui| {
            if Campo::novo("procurar-bytes", exemplo).enviado(ui, &mut visor.procura) {
                visor.procurar(&avisar);
            }
        });
        Caixa::linha().espaco(Espaco::Xs).mostrar(ui, |ui| {
            if let Some(feito) = visor.andamento() {
                giro(ui);
                Texto::secundario(&format!("{:.0}%", feito * 100.0)).mostrar(ui);
                if Botao::novo("Cancelar").tamanho(Tamanho::Pequeno).mostrar(ui) {
                    visor.parar();
                }
            } else if Botao::novo("Procurar").tamanho(Tamanho::Pequeno).mostrar(ui) {
                visor.procurar(&avisar);
            }
        });
    });
    if let Some(aviso) = &visor.aviso {
        Texto::secundario(aviso).mostrar(ui);
    }
    // As marcas são em posições dentro da janela mostrada.
    let dentro = |p: u64| (p >= visor.inicio && p < fim).then(|| (p - visor.inicio) as usize);
    let mut marcas = Vec::new();
    if let Some((nome, posicao, tamanho)) = visor.assinatura
        && let Some(inicio) = dentro(posicao as u64)
    {
        marcas.push(Marca { inicio, tamanho, tom: Tom::Informacao, rotulo: nome });
    }
    if let Some((p, tamanho)) = visor.achado
        && let Some(inicio) = dentro(p)
    {
        marcas.push(Marca { inicio, tamanho, tom: Tom::Atencao, rotulo: "Encontrado" });
    }
    VisorHex::novo("bytes", &visor.dados, ALTURA).base(visor.inicio).marcas(&marcas).mostrar(ui);
    if let Some(posicao) = visor.rolar.take() {
        VisorHex::ir_para(ui, "bytes", posicao);
    }
}
