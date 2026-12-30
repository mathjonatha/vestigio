use design_system::prelude::*;
use nucleo::Dado;
use relatorio::leitura;

use super::selo_certeza;
use crate::vista_laudo::VistaLaudo;

/// Os dados de uma seção do laudo, com a fonte e a certeza de cada um. `prefixo` dá nome
/// a cada linha: a linha `i` é a âncora `<prefixo>-<i>`. Na janela estreita a tabela
/// esconderia o valor de lado, e os dados vêm empilhados.
pub fn tabela_dados(ui: &mut Ui, id: &str, dados: &[Dado], prefixo: &str, vista: &mut VistaLaudo) {
    // Campos de um conjunto, como os de uma assinatura, vêm sob um subtítulo.
    let mut inicio = 0;
    for conjunto in dados.chunk_by(|a, b| leitura::grupo_do_campo(&a.campo).0 == leitura::grupo_do_campo(&b.campo).0) {
        let grupo = conjunto.first().and_then(|d| leitura::grupo_do_campo(&d.campo).0);
        if let Some(nome) = grupo.or((inicio > 0).then_some("Geral")) {
            Texto::rotulo(nome).mostrar(ui);
        }
        let parte = Parte { id: format!("{id}-{inicio}"), dados: conjunto, inicio, prefixo };
        match ui.estreita() {
            true => empilhados(ui, &parte, vista),
            false => tabela(ui, &parte, vista),
        }
        inicio += conjunto.len();
    }
}

/// O que a tabela gasta fora da coluna do valor: as outras três, os respiros e as margens.
const FORA_DO_VALOR: f32 = 380.0;

/// Um trecho dos dados de uma seção, a partir da linha `inicio`.
struct Parte<'a> {
    id: String,
    dados: &'a [Dado],
    inicio: usize,
    prefixo: &'a str,
}

impl Parte<'_> {
    /// Cada linha com a âncora e o nome do campo sem o do conjunto.
    fn linhas(&self) -> impl Iterator<Item = (usize, String, String, &Dado)> {
        self.dados.iter().enumerate().map(|(i, dado)| {
            let indice = self.inicio + i;
            let nome = match leitura::grupo_do_campo(&dado.campo) {
                (Some(_), nome) => leitura::maiuscula(nome),
                (None, nome) => nome.to_owned(),
            };
            (indice, format!("{}-{indice}", self.prefixo), nome, dado)
        })
    }
}

fn tabela(ui: &mut Ui, parte: &Parte, vista: &mut VistaLaudo) {
    let colunas = [
        Coluna::nova("Campo", Medida::Pontos(160.0)),
        Coluna::nova("Valor e fonte", Medida::Preencher),
        Coluna::nova("Certeza", Medida::Pontos(104.0)),
        Coluna::nova("", Medida::Pontos(48.0)),
    ];
    Tabela::nova(&parte.id, &colunas).mostrar(ui, |tabela| {
        for (indice, chave, nome, dado) in parte.linhas() {
            tabela.linha(|linha| {
                linha.celula(|ui| Caixa::coluna().ancora(&chave).mostrar(ui, |ui| Texto::rotulo(&nome).mostrar(ui)));
                linha.celula(|ui| valor_e_fonte(ui, dado, &chave, vista));
                linha.celula(|ui| selo_certeza(ui, dado.certeza));
                linha.celula(|ui| botao_copiar(ui, &format!("copiar-{indice}"), &dado.valor.to_string()));
            });
        }
    });
}

fn empilhados(ui: &mut Ui, parte: &Parte, vista: &mut VistaLaudo) {
    ui.escopo(&parte.id, |ui| {
        for (indice, chave, nome, dado) in parte.linhas() {
            Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).ancora(&chave).mostrar(ui, |ui| {
                Texto::rotulo(&nome).mostrar(ui);
                valor_e_fonte(ui, dado, &chave, vista);
                Caixa::linha().espaco(Espaco::Xs).mostrar(ui, |ui| {
                    selo_certeza(ui, dado.certeza);
                    botao_copiar(ui, &format!("copiar-{indice}"), &dado.valor.to_string());
                });
            });
            separador(ui);
        }
    });
}

fn valor_e_fonte(ui: &mut Ui, dado: &Dado, chave: &str, vista: &mut VistaLaudo) {
    Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
        let aberto = vista.abertos.contains(chave);
        // Um hash mais largo que a coluna empurraria o botão de copiar para fora da tabela.
        let letras = (!ui.estreita()).then(|| ((vista.largura - FORA_DO_VALOR) / 7.4).clamp(24.0, 90.0) as usize);
        if TextoLongo::novo(chave, &dado.valor.to_string()).sem_copiar().letras(letras).mostrar(ui, aberto) {
            vista.alternar(chave);
        }
        Texto::legenda(&dado.fonte).mostrar(ui);
    });
}
