//! A câmera, os ajustes da foto e o lugar em que ela foi tirada, reunidos dos metadados.

use design_system::dialogos::abrir_documento;
use design_system::prelude::*;
use lugares::Posicao;
use nucleo::{Certeza, Laudo, TipoSecao};

use crate::mapa::{self, NIVEIS};
use crate::partes::{meio, selo_certeza};
use crate::vista_laudo::VistaLaudo;

/// O que a ficha mostra, nesta ordem. Os nomes são os do laudo.
const FICHA: [&str; 16] = [
    "Fabricante da câmera",
    "Câmera",
    "Lente",
    "Abertura",
    "Tempo de exposição",
    "ISO",
    "Distância focal",
    "Distância focal em 35 mm",
    "Flash",
    "Zoom digital",
    "Compensação de exposição",
    "Modo de exposição",
    "Medição de luz",
    "Balanço de branco",
    "Número de série",
    "Capturado em",
];
/// O que está no lugar, junto do mapa.
const DO_LUGAR: [&str; 4] = ["Altitude (GPS)", "Precisão do GPS", "Direção da câmera", "Data do GPS"];
/// Um valor maior que isto não é ajuste de câmera; inteiro, ele está nos metadados.
const LETRAS: usize = 60;

fn valor(laudo: &Laudo, campo: &str) -> Option<String> {
    let dados = laudo.secoes.iter().filter(|s| s.tipo == TipoSecao::Metadados).flat_map(|s| &s.dados);
    dados.into_iter().find(|d| &*d.campo == campo).map(|d| d.valor.to_string())
}

fn posicao(laudo: &Laudo) -> Option<Posicao> {
    Posicao::ler(&valor(laudo, nucleo::LOCALIZACAO)?)
}

/// Uma data sozinha não faz uma ficha: qualquer arquivo tem.
fn ha_ficha(laudo: &Laudo) -> bool {
    FICHA[..FICHA.len() - 2].iter().any(|campo| valor(laudo, campo).is_some())
}

pub fn ha(laudo: &Laudo) -> bool {
    ha_ficha(laudo) || posicao(laudo).is_some()
}

pub fn titulo(laudo: &Laudo) -> &'static str {
    match (ha_ficha(laudo), posicao(laudo).is_some()) {
        (true, false) => "Câmera",
        (false, true) => "Localização",
        _ => "Câmera e localização",
    }
}

pub fn mostrar(ui: &mut Ui, laudo: &Laudo, vista: &mut VistaLaudo) {
    let icone = if ha_ficha(laudo) { Icone::CAMERA } else { Icone::LUGAR };
    Secao::nova(titulo(laudo), icone).mostrar(ui, |ui| {
        if ha_ficha(laudo) {
            Cartao::novo().mostrar(ui, |ui| campos(ui, laudo, &FICHA));
        }
        if let Some(posicao) = posicao(laudo) {
            Cartao::novo().mostrar(ui, |ui| lugar(ui, laudo, posicao, vista));
        }
    });
}

fn campos(ui: &mut Ui, laudo: &Laudo, nomes: &[&str]) {
    Caixa::grade(4, 150.0).largura(Medida::Preencher).espaco(Espaco::M).mostrar(ui, |ui| {
        for nome in nomes {
            let Some(valor) = valor(laudo, nome) else { continue };
            Caixa::coluna().espaco(Espaco::Xxs).mostrar(ui, |ui| {
                Texto::legenda(nome).mostrar(ui);
                Texto::corpo(&quebrar_palavras(&meio(&valor, LETRAS), 18)).selecionavel().mostrar(ui);
            });
        }
    });
}

fn lugar(ui: &mut Ui, laudo: &Laudo, posicao: Posicao, vista: &mut VistaLaudo) {
    let coordenada = format!("{:.6}, {:.6}", posicao.latitude, posicao.longitude);
    let estreita = ui.estreita();
    let linha = if estreita { Caixa::coluna() } else { Caixa::linha() };
    linha.largura(Medida::Preencher).espaco(Espaco::S).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
            Texto::rotulo(vista.mapa.cidade(posicao).unwrap_or("Lugar gravado no arquivo")).mostrar(ui);
            Caixa::linha().espaco(Espaco::Xs).mostrar(ui, |ui| {
                Caixa::linha().mostrar(ui, |ui| Texto::mono(&coordenada).mostrar(ui));
                botao_copiar(ui, "copiar-coordenada", &coordenada);
                selo_certeza(ui, Certeza::Indicio);
            });
        });
        let abrir = Botao::novo("Abrir na internet").icone(Icone::ORIGEM).tamanho(Tamanho::Pequeno);
        if abrir.dica("Ver o ponto exato, com as ruas, num site de mapas").mostrar(ui) {
            vista.mapa_na_internet = Some(posicao);
        }
    });
    Caixa::linha().mostrar(ui, |ui| Segmentado::novo("aproximacao", &NIVEIS).mostrar(ui, &mut vista.mapa.nivel));
    let largura = (vista.largura - 80.0).max(200.0);
    // O mundo é mais largo que alto: numa janela estreita, uma caixa alta teria só vazio.
    let altura = if vista.mapa.no_mundo() { (largura * 0.42).clamp(160.0, 320.0) } else { 300.0 };
    let desenho = vista.mapa.vista(posicao, largura);
    let mut quadro = Mapa::novo("mapa", &desenho.pontos, desenho.tamanho).marca(desenho.marca.0, desenho.marca.1);
    if let Some((medida, rotulo)) = desenho.escala {
        quadro = quadro.escala(medida, rotulo);
    }
    quadro.mostrar(ui, altura);
    Texto::legenda(&format!(
        "Cada ponto é uma cidade, e o vermelho é o lugar gravado no arquivo, que pode ter sido alterado. \
         O mapa é do próprio app e não usa a internet. {}.",
        lugares::CREDITO
    ))
    .mostrar(ui);
    if DO_LUGAR.iter().any(|campo| valor(laudo, campo).is_some()) {
        campos(ui, laudo, &DO_LUGAR);
    }
}

/// Um site de mapas fica sabendo do lugar: só com o usuário de acordo.
pub fn confirmar_mapa(ui: &mut Ui, vista: &mut VistaLaudo) {
    let Some(posicao) = vista.mapa_na_internet else { return };
    let (mut aberto, mut endereco) = (true, None);
    let descricao = format!(
        "O navegador vai abrir o site que você escolher, e ele fica sabendo da coordenada {:.6}, {:.6}, gravada neste \
         arquivo. O arquivo e o laudo não são enviados.",
        posicao.latitude, posicao.longitude
    );
    Dialogo::novo("Abrir o lugar na internet?", &descricao).mostrar(ui, &mut aberto, |ui| {
        let cancelou = Botao::novo("Cancelar").mostrar(ui);
        if Botao::novo("Google Maps").mostrar(ui) {
            endereco = Some(mapa::no_google(posicao));
        }
        if Botao::primario("OpenStreetMap").mostrar(ui) {
            endereco = Some(mapa::no_openstreetmap(posicao));
        }
        cancelou || endereco.is_some()
    });
    if let Some(endereco) = &endereco {
        abrir_documento(endereco);
    }
    if !aberto || endereco.is_some() {
        vista.mapa_na_internet = None;
    }
}
