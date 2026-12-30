//! Onde fica uma coordenada, sem internet: a cidade de referência e o que há em volta.
//!
//! A base são as 111 mil cidades de 2 mil habitantes ou mais do geonames.org (CC BY 4.0),
//! gravadas dentro do programa por `ferramentas/gerar_lugares.py`, que explica o formato.

use std::sync::OnceLock;

static BASE: &[u8] = include_bytes!("../dados/cidades.bin");
/// O crédito que a licença da base pede. Vai junto do mapa.
pub const CREDITO: &str = "Cidades: GeoNames (CC BY 4.0)";

const CABECALHO: usize = 8;
const REGISTRO: usize = 14;
const RAIO_DA_TERRA: f64 = 6371.0;
/// Quilômetros de um grau de latitude.
const KM_POR_GRAU: f64 = 111.195;

/// Latitude e longitude em graus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Posicao {
    pub latitude: f64,
    pub longitude: f64,
}

impl Posicao {
    /// `None` fora do globo e em 0, 0, o que um aparelho sem sinal de GPS costuma gravar.
    pub fn nova(latitude: f64, longitude: f64) -> Option<Self> {
        let no_globo = (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude);
        (no_globo && (latitude, longitude) != (0.0, 0.0)).then_some(Self { latitude, longitude })
    }

    /// De `-23.550500, -46.633300`, como o laudo escreve.
    pub fn ler(texto: &str) -> Option<Self> {
        let (latitude, longitude) = texto.split_once(',')?;
        Self::nova(latitude.trim().parse().ok()?, longitude.trim().parse().ok()?)
    }

    /// Distância pela superfície, em quilômetros.
    pub fn distancia(self, outra: Self) -> f64 {
        let [a, b] = [self.latitude, outra.latitude].map(f64::to_radians);
        let longe = (outra.longitude - self.longitude).to_radians();
        let h = ((b - a) / 2.0).sin().powi(2) + a.cos() * b.cos() * (longe / 2.0).sin().powi(2);
        2.0 * RAIO_DA_TERRA * h.sqrt().min(1.0).asin()
    }
}

/// Uma cidade da base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cidade {
    pub nome: &'static str,
    pub regiao: &'static str,
    pub pais: &'static str,
    /// Aproximada, para o tamanho do ponto no mapa.
    pub populacao: f32,
    pub posicao: Posicao,
}

impl Cidade {
    /// "Campinas, São Paulo, Brasil".
    pub fn por_extenso(&self) -> String {
        let partes = [self.nome, self.regiao, self.pais];
        partes.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(", ")
    }
}

struct Base {
    total: usize,
    /// Os países e, depois deles, as regiões.
    listas: Vec<&'static str>,
    paises: usize,
    nomes: &'static [u8],
}

fn base() -> &'static Base {
    static LIDA: OnceLock<Base> = OnceLock::new();
    LIDA.get_or_init(|| {
        let u16_em = |i: usize| usize::from(u16::from_le_bytes([BASE[i], BASE[i + 1]]));
        let total = u32::from_le_bytes([BASE[0], BASE[1], BASE[2], BASE[3]]) as usize;
        let (paises, regioes) = (u16_em(4), u16_em(6));
        let mut resto = &BASE[CABECALHO + total * REGISTRO..];
        let mut listas = Vec::with_capacity(paises + regioes);
        for _ in 0..paises + regioes {
            let fim = resto.iter().position(|&b| b == b'\n').unwrap_or(resto.len());
            listas.push(std::str::from_utf8(&resto[..fim]).unwrap_or_default());
            resto = resto.get(fim + 1..).unwrap_or_default();
        }
        Base { total, listas, paises, nomes: resto }
    })
}

fn registros() -> impl Iterator<Item = &'static [u8; REGISTRO]> {
    BASE[CABECALHO..CABECALHO + base().total * REGISTRO].as_chunks().0.iter()
}

fn posicao_de(r: &[u8; REGISTRO]) -> Posicao {
    // Os três bytes no alto de um i32, para o sinal vir junto.
    let fracao = |i: usize| f64::from(i32::from_le_bytes([0, r[i], r[i + 1], r[i + 2]]) >> 8) / f64::from(1 << 23);
    Posicao { latitude: fracao(0) * 90.0, longitude: fracao(3) * 180.0 }
}

fn cidade(r: &[u8; REGISTRO]) -> Cidade {
    let base = base();
    let inicio = u32::from_le_bytes([r[10], r[11], r[12], 0]) as usize;
    let nome = base.nomes.get(inicio..inicio + usize::from(r[13])).unwrap_or_default();
    let regiao = usize::from(u16::from_le_bytes([r[7], r[8]]));
    Cidade {
        nome: std::str::from_utf8(nome).unwrap_or_default(),
        regiao: base.listas.get(base.paises + regiao).copied().unwrap_or_default(),
        pais: base.listas.get(usize::from(r[6])).copied().unwrap_or_default(),
        populacao: (f32::from(r[9]) / 8.0).exp2(),
        posicao: posicao_de(r),
    }
}

/// A diferença de longitude pelo lado mais curto, de -180 a 180.
fn ate(de: f64, para: f64) -> f64 {
    (para - de + 540.0).rem_euclid(360.0) - 180.0
}

/// A cidade que situa a posição e a distância até o centro dela, em quilômetros.
///
/// Não é só a mais perto: a base tem lugarejos e bairros, e o centro de uma cidade grande
/// fica longe das pontas dela. A raiz quarta da população dá a vantagem na medida: Copacabana
/// é Rio de Janeiro, Niterói é Niterói, e uma vila a 40 km de São Paulo é a vila.
pub fn de_referencia(posicao: Posicao) -> Option<(Cidade, f64)> {
    let perto = |r: &&[u8; REGISTRO]| posicao.distancia(posicao_de(r));
    // A população vem como 8 * log2: um quarto do expoente é a raiz quarta.
    let peso = |r: &&[u8; REGISTRO]| perto(r) / (f64::from(r[9]) / 32.0).exp2();
    let achada = registros().min_by(|a, b| peso(a).total_cmp(&peso(b)))?;
    Some((cidade(achada), perto(&achada)))
}

/// "Campinas, São Paulo, Brasil (a 3 km do centro)".
pub fn descrever(posicao: Posicao) -> Option<String> {
    let (cidade, km) = de_referencia(posicao)?;
    let distancia = if km < 1.0 { "a menos de 1 km".to_owned() } else { format!("a {km:.0} km") };
    Some(format!("{} ({distancia} do centro)", cidade.por_extenso()))
}

/// Uma cidade num mapa plano centrado numa posição: quilômetros para leste e para o sul.
#[derive(Clone, Copy, Debug)]
pub struct EmVolta {
    pub x: f32,
    pub y: f32,
    pub cidade: Cidade,
}

/// As cidades a até `largura / 2` para os lados e `altura / 2` para cima e para baixo, em
/// quilômetros: as mais populosas primeiro, e no máximo `maximo`.
pub fn em_volta(centro: Posicao, largura: f64, altura: f64, maximo: usize) -> Vec<EmVolta> {
    let encolhe = centro.latitude.to_radians().cos().max(0.05);
    let no_mapa = |p: Posicao| {
        let x = ate(centro.longitude, p.longitude) * KM_POR_GRAU * encolhe;
        (x, (centro.latitude - p.latitude) * KM_POR_GRAU)
    };
    registros()
        .filter_map(|r| {
            let (x, y) = no_mapa(posicao_de(r));
            (x.abs() <= largura / 2.0 && y.abs() <= altura / 2.0).then(|| EmVolta { x: x as f32, y: y as f32, cidade: cidade(r) })
        })
        .take(maximo)
        .collect()
}

/// Lado de um quadro do mapa-múndi, em graus.
pub const QUADRO: f32 = 2.1;

/// O mapa-múndi em quadros: o centro (longitude, latitude) de cada um em que há cidade.
/// Juntos eles desenham os continentes.
pub fn mundo() -> &'static [(f32, f32)] {
    static QUADROS: OnceLock<Vec<(f32, f32)>> = OnceLock::new();
    QUADROS.get_or_init(|| {
        let quadro = |graus: f64| (graus / f64::from(QUADRO)).floor() as i32;
        let mut quadros: Vec<_> = registros().map(posicao_de).map(|p| (quadro(p.latitude), quadro(p.longitude))).collect();
        quadros.sort_unstable();
        quadros.dedup();
        let centro = |q: i32| (q as f32 + 0.5) * QUADRO;
        quadros.into_iter().map(|(y, x)| (centro(x), centro(y))).collect()
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn em(latitude: f64, longitude: f64) -> Posicao {
        Posicao::nova(latitude, longitude).unwrap()
    }

    #[test]
    fn acha_a_cidade_pelo_nome_em_portugues() {
        for (latitude, longitude, esperado) in [
            (-23.5505, -46.6333, "São Paulo, São Paulo, Brasil (a menos de 1 km do centro)"),
            (-25.4284, -49.2733, "Curitiba, Paraná, Brasil"),
            (-22.9707, -43.1823, "Rio de Janeiro, Rio de Janeiro, Brasil (a 7 km do centro)"),
            (-22.8832, -43.1034, "Niterói, Rio de Janeiro, Brasil"),
            (-23.2640, -47.2992, "Itu, São Paulo, Brasil"),
            (38.7223, -9.1393, "Lisboa, Lisboa, Portugal"),
        ] {
            let texto = descrever(em(latitude, longitude)).unwrap();
            assert!(texto.starts_with(esperado), "{texto}");
        }
        // No meio do Atlântico: diz a distância, e não que a foto é de lá.
        let (_, km) = de_referencia(em(-25.0, -25.0)).unwrap();
        assert!(km > 500.0, "{km}");
    }

    #[test]
    fn mede_a_distancia() {
        let km = em(-23.5505, -46.6333).distancia(em(-22.9068, -43.1729));
        assert!((355.0..365.0).contains(&km), "São Paulo ao Rio: {km}");
        let km = em(0.0, 179.9).distancia(em(0.0, -179.9));
        assert!((20.0..25.0).contains(&km), "dos dois lados da linha de data: {km}");
    }

    #[test]
    fn le_so_o_que_e_posicao() {
        assert_eq!(Posicao::ler("-23.550500, -46.633300"), Some(em(-23.5505, -46.6333)));
        assert_eq!(Posicao::ler("+48.850000, +2.350000"), Some(em(48.85, 2.35)));
        for ruim in ["", "0.000000, 0.000000", "91.0, 10.0", "10.0, 181.0", "NaN, 1.0", "inf, 1.0", "norte, sul", "10.0"] {
            assert_eq!(Posicao::ler(ruim), None, "{ruim}");
        }
    }

    #[test]
    fn traz_o_que_ha_em_volta() {
        let perto = em_volta(em(-23.5505, -46.6333), 150.0, 60.0, 500);
        assert_eq!(perto[0].cidade.nome, "São Paulo");
        assert!(perto.len() > 40 && perto.iter().all(|c| c.x.abs() <= 75.0 && c.y.abs() <= 30.0));
        assert!(perto.windows(2).all(|p| p[0].cidade.populacao >= p[1].cidade.populacao));
        assert_eq!(em_volta(em(-23.5505, -46.6333), 1500.0, 600.0, 100).len(), 100);
        // Fiji fica dos dois lados da linha de data.
        let fiji = em_volta(em(-17.0, 179.99), 800.0, 600.0, 500);
        assert!(fiji.iter().any(|c| c.x < 0.0), "{}", fiji.len());
    }

    /// Todo registro da base é legível e está no globo.
    #[test]
    fn a_base_esta_inteira() {
        let todas: Vec<_> = registros().map(cidade).collect();
        assert!(todas.len() > 100_000);
        assert!(todas.iter().all(|c| !c.nome.is_empty() && !c.pais.is_empty() && c.populacao >= 1.0));
        assert!(todas.iter().all(|c| Posicao::nova(c.posicao.latitude, c.posicao.longitude).is_some()));
        assert!((2000..5000).contains(&mundo().len()), "{}", mundo().len());
    }
}
