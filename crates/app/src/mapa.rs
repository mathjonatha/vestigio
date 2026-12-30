//! O que o mapa do laudo mostra em cada aproximação, e os endereços dos mapas de fora.

use design_system::prelude::PontoDoMapa;
use lugares::{EmVolta, Posicao, QUADRO};

pub const NIVEIS: [&str; 3] = ["Arredores", "Região", "Mundo"];
const MUNDO: usize = 2;
/// Quilômetros de largura e a régua de cada nível; o mundo é em graus.
const LARGURAS: [(f64, f32, &str); 2] = [(120.0, 20.0, "20 km"), (1400.0, 200.0, "200 km")];
/// Largura e altura do mundo em graus, e a latitude do meio, entre o Ártico e a Patagônia.
const VISTA_DO_MUNDO: (f32, f32) = (360.0, 146.0);
const MEIO_DO_MUNDO: f32 = 13.0;
/// Num quadro só; as menos populosas ficam de fora.
const MAXIMO: usize = 3000;
/// Quantos nomes o mapa tenta escrever.
const NOMES: usize = 24;

/// A aproximação escolhida e as cidades dela, guardadas entre os quadros.
pub struct MapaDoLaudo {
    pub nivel: usize,
    pronto: Option<(Posicao, usize, Vec<EmVolta>)>,
    cidade: Option<(Posicao, Option<String>)>,
}

impl Default for MapaDoLaudo {
    fn default() -> Self {
        Self { nivel: 1, pronto: None, cidade: None }
    }
}

/// O que passar ao componente.
pub struct Vista<'a> {
    pub pontos: Vec<PontoDoMapa<'a>>,
    pub tamanho: (f32, f32),
    pub marca: (f32, f32),
    pub escala: Option<(f32, &'static str)>,
}

impl MapaDoLaudo {
    /// "Campinas, São Paulo, Brasil (a 3 km do centro)".
    pub fn cidade(&mut self, posicao: Posicao) -> Option<&str> {
        if self.cidade.as_ref().is_none_or(|(p, _)| *p != posicao) {
            self.cidade = Some((posicao, lugares::descrever(posicao)));
        }
        self.cidade.as_ref()?.1.as_deref()
    }

    /// `largura` é a da tela, em pontos: os quadros do mundo encolhem com ela.
    pub fn vista(&mut self, posicao: Posicao, largura: f32) -> Vista<'_> {
        let Some(&(quilometros, regua, rotulo)) = LARGURAS.get(self.nivel) else {
            let raio = (largura / VISTA_DO_MUNDO.0 * QUADRO * 0.36).clamp(0.6, 3.0);
            let ponto = |&(x, y): &(f32, f32)| PontoDoMapa { x, y: MEIO_DO_MUNDO - y, raio, nome: None };
            return Vista {
                pontos: lugares::mundo().iter().map(ponto).collect(),
                tamanho: VISTA_DO_MUNDO,
                marca: (posicao.longitude as f32, MEIO_DO_MUNDO - posicao.latitude as f32),
                escala: None,
            };
        };
        let nivel = self.nivel;
        let guardado = self.pronto.take().filter(|(p, n, _)| (*p, *n) == (posicao, nivel));
        let (.., cidades) =
            self.pronto.insert(guardado.unwrap_or_else(|| (posicao, nivel, lugares::em_volta(posicao, quilometros, quilometros, MAXIMO))));
        let aumento = if nivel == 0 { 1.5 } else { 1.0 };
        let ponto = |(i, c): (usize, &EmVolta)| PontoDoMapa {
            x: c.x,
            y: c.y,
            raio: aumento * (c.cidade.populacao.max(1.0).log10() - 2.0).clamp(1.2, 5.0),
            nome: (i < NOMES).then_some(c.cidade.nome),
        };
        let pontos = cidades.iter().enumerate().map(ponto).collect();
        Vista { pontos, tamanho: (quilometros as f32, 1.0), marca: (0.0, 0.0), escala: Some((regua, rotulo)) }
    }

    pub fn no_mundo(&self) -> bool {
        self.nivel >= MUNDO
    }
}

/// Os endereços são montados só com os dois números, nunca com texto do arquivo.
pub fn no_openstreetmap(p: Posicao) -> String {
    let (lat, lon) = (p.latitude, p.longitude);
    format!("https://www.openstreetmap.org/?mlat={lat:.6}&mlon={lon:.6}#map=17/{lat:.6}/{lon:.6}")
}

pub fn no_google(p: Posicao) -> String {
    format!("https://www.google.com/maps/search/?api=1&query={:.6},{:.6}", p.latitude, p.longitude)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn os_enderecos_levam_so_a_coordenada() {
        let p = Posicao::nova(-23.5505, -46.6333).unwrap();
        assert_eq!(no_google(p), "https://www.google.com/maps/search/?api=1&query=-23.550500,-46.633300");
        assert_eq!(no_openstreetmap(p), "https://www.openstreetmap.org/?mlat=-23.550500&mlon=-46.633300#map=17/-23.550500/-46.633300");
    }

    #[test]
    fn cada_nivel_mostra_o_seu_e_troca_com_a_foto() {
        let (sp, paris) = (Posicao::nova(-23.5505, -46.6333).unwrap(), Posicao::nova(48.8566, 2.3522).unwrap());
        let mut mapa = MapaDoLaudo::default();
        assert_eq!(mapa.vista(sp, 700.0).pontos[0].nome, Some("São Paulo"));
        assert_eq!(mapa.vista(paris, 700.0).marca, (0.0, 0.0));
        assert!(mapa.vista(paris, 700.0).pontos.iter().any(|p| p.nome == Some("Paris")));
        assert!(mapa.cidade(sp).unwrap().starts_with("São Paulo") && mapa.cidade(paris).unwrap().contains("França"));
        mapa.nivel = MUNDO;
        let mundo = mapa.vista(sp, 700.0);
        assert!(mundo.escala.is_none() && mundo.marca.0 < 0.0 && mundo.marca.1 > 0.0);
    }
}
