use design_system::prelude::*;

use super::{procurar_arquivo, procurar_pasta};
use crate::estado::Estado;
use crate::servicos::exemplo;

/// Sem arquivos: explica o app e recebe arquivos.
pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    Caixa::coluna().preencher().margem(Espaco::Xl).alinhar(Alinhar::Centro).distribuir(Distribuir::Centro).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Preencher).largura_maxima(560.0).espaco(Espaco::L).mostrar(ui, |ui| {
            Caixa::coluna().espaco(Espaco::Xs).mostrar(ui, |ui| {
                Texto::titulo("Analisar arquivos").mostrar(ui);
                Texto::secundario("Mostra o que ficou escondido, o que mudou e de onde cada arquivo veio. O original nunca é alterado.")
                    .mostrar(ui);
            });
            match AreaArquivos::nova("soltar", "Solte arquivos ou pastas aqui", "ou clique para escolher").mostrar(ui) {
                // Soltos fora da área também valem.
                Entrega::Nada => estado.adicionar(ui.arquivos_soltos()),
                Entrega::Procurar => procurar_arquivo(ui, estado),
                Entrega::Soltos(caminhos) => estado.adicionar(caminhos),
            }
            Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
                if Botao::novo("Analisar uma pasta inteira").icone(Icone::PASTA).mostrar(ui) {
                    procurar_pasta(ui, estado);
                }
                if Botao::novo("Ver um exemplo").icone(Icone::DOCUMENTO).mostrar(ui) {
                    match exemplo::gravar() {
                        Ok(caminho) => estado.adicionar([caminho]),
                        Err(e) => estado.lista.aviso = Some(format!("O exemplo não pôde ser criado: {e}")),
                    }
                }
            });
            if let Some(aviso) = &estado.lista.aviso {
                Texto::secundario(aviso).mostrar(ui);
            }
        });
    });
}
