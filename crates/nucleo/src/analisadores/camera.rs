//! Os ajustes da câmera e do GPS, do inglês do ExifTool para o português.
//!
//! Cada tradutor só devolve números conferidos e frases do programa: por isso o resultado
//! pode sair do app. `None` quer dizer que o valor não era o esperado.

/// Um número com ponto, com no máximo `casas` depois da vírgula.
fn numero(texto: &str, casas: usize) -> Option<String> {
    let n: f64 = texto.trim().parse().ok().filter(|n: &f64| n.is_finite() && n.abs() < 1e7)?;
    let escrito = format!("{n:.casas$}");
    let enxuto = if escrito.contains('.') { escrito.trim_end_matches('0').trim_end_matches('.') } else { &escrito };
    Some(enxuto.replace('.', ","))
}

pub(super) fn abertura(texto: &str) -> Option<String> {
    // Em fotografia escreve-se f/1.8, com ponto, também em português.
    numero(texto, 1).filter(|n| n != "0" && !n.starts_with('-')).map(|n| format!("f/{}", n.replace(',', ".")))
}

/// "1/120" ou "0.5".
pub(super) fn exposicao(texto: &str) -> Option<String> {
    let inteiro = |t: &str| t.parse::<u32>().ok().filter(|&n| n > 0);
    match texto.trim().split_once('/') {
        Some((um, partes)) => Some(format!("{}/{} s", inteiro(um)?, inteiro(partes)?)),
        None => numero(texto, 1).filter(|n| n != "0" && !n.starts_with('-')).map(|n| format!("{n} s")),
    }
}

pub(super) fn iso(texto: &str) -> Option<String> {
    texto.trim().parse::<u32>().ok().filter(|&n| n > 0).map(|n| n.to_string())
}

/// "4.2 mm".
pub(super) fn milimetros(texto: &str) -> Option<String> {
    numero(texto.trim().strip_suffix(" mm")?, 1).filter(|n| n != "0").map(|n| format!("{n} mm"))
}

/// "5.2 m".
pub(super) fn metros(texto: &str) -> Option<String> {
    numero(texto.trim().strip_suffix(" m")?, 1).map(|n| format!("{n} m"))
}

/// "12.4 m Above Sea Level".
pub(super) fn altitude(texto: &str) -> Option<String> {
    let texto = texto.trim();
    let (medida, onde) = match texto.strip_suffix(" Above Sea Level") {
        Some(medida) => (medida, "acima"),
        None => (texto.strip_suffix(" Below Sea Level")?, "abaixo"),
    };
    Some(format!("{} {onde} do nível do mar", metros(medida)?))
}

/// "0", "+1/3" ou "-0.7".
pub(super) fn compensacao(texto: &str) -> Option<String> {
    let texto = texto.trim();
    let so_numeros = !texto.is_empty() && texto.len() <= 8 && texto.chars().all(|c| c.is_ascii_digit() || "+-/.".contains(c));
    so_numeros.then(|| format!("{} EV", texto.replace('.', ",")))
}

pub(super) fn zoom(texto: &str) -> Option<String> {
    match numero(texto, 1)?.as_str() {
        "0" | "1" => Some("não usado".to_owned()),
        n if n.starts_with('-') => None,
        n => Some(format!("{n}x")),
    }
}

/// "Off, Did not fire", "Auto, Fired, Return detected"...
pub(super) fn flash(texto: &str) -> Option<String> {
    let texto = texto.trim();
    if texto.contains("No flash function") {
        return Some("a câmera não tem".to_owned());
    }
    let disparou = if texto.contains("Did not fire") || texto == "No Flash" || texto.starts_with("Off") {
        "não disparou"
    } else if texto.contains("Fired") || texto.starts_with("On") {
        "disparou"
    } else {
        return None;
    };
    Some(if texto.starts_with("Auto") { format!("{disparou}, no automático") } else { disparou.to_owned() })
}

/// O valor em inglês, de uma lista fechada.
fn da_lista(lista: &[(&str, &str)], texto: &str) -> Option<String> {
    lista.iter().find(|(ingles, _)| *ingles == texto.trim()).map(|(_, portugues)| (*portugues).to_owned())
}

pub(super) fn branco(texto: &str) -> Option<String> {
    da_lista(&[("Auto", "automático"), ("Manual", "manual")], texto)
}

pub(super) fn programa(texto: &str) -> Option<String> {
    const LISTA: &[(&str, &str)] = &[
        ("Not Defined", "não informado"),
        ("Manual", "manual"),
        ("Program AE", "automático"),
        ("Aperture-priority AE", "prioridade de abertura"),
        ("Shutter speed priority AE", "prioridade de velocidade"),
        ("Creative (Slow speed)", "criativo"),
        ("Action (High speed)", "esporte"),
        ("Portrait", "retrato"),
        ("Landscape", "paisagem"),
        ("Bulb", "exposição livre (bulb)"),
    ];
    da_lista(LISTA, texto)
}

pub(super) fn medicao(texto: &str) -> Option<String> {
    const LISTA: &[(&str, &str)] = &[
        ("Unknown", "não informada"),
        ("Average", "média"),
        ("Center-weighted average", "ponderada ao centro"),
        ("Spot", "pontual"),
        ("Multi-spot", "vários pontos"),
        ("Multi-segment", "matricial"),
        ("Partial", "parcial"),
    ];
    da_lista(LISTA, texto)
}

/// Graus a partir do norte, com o rumo por extenso.
pub(super) fn direcao(texto: &str) -> Option<String> {
    const RUMOS: [&str; 8] = ["norte", "nordeste", "leste", "sudeste", "sul", "sudoeste", "oeste", "noroeste"];
    let graus: f64 = texto.trim().parse().ok().filter(|g| (0.0..=360.0).contains(g))?;
    Some(format!("{graus:.0}° ({})", RUMOS[(graus / 45.0).round() as usize % 8]))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn traduz_os_ajustes() {
        type Tradutor = fn(&str) -> Option<String>;
        let casos: &[(Tradutor, &str, &str)] = &[
            (abertura, "1.8", "f/1.8"),
            (abertura, "11", "f/11"),
            (exposicao, "1/120", "1/120 s"),
            (exposicao, "0.5", "0,5 s"),
            (exposicao, "30", "30 s"),
            (iso, "100", "100"),
            (milimetros, "4.2 mm", "4,2 mm"),
            (milimetros, "50.0 mm", "50 mm"),
            (metros, "5.2 m", "5,2 m"),
            (altitude, "12.4 m Above Sea Level", "12,4 m acima do nível do mar"),
            (altitude, "3 m Below Sea Level", "3 m abaixo do nível do mar"),
            (compensacao, "+1/3", "+1/3 EV"),
            (zoom, "1", "não usado"),
            (zoom, "2.5", "2,5x"),
            (flash, "Off, Did not fire", "não disparou"),
            (flash, "No Flash", "não disparou"),
            (flash, "Auto, Fired, Red-eye reduction", "disparou, no automático"),
            (flash, "On, Fired", "disparou"),
            (flash, "Off, No flash function", "a câmera não tem"),
            (branco, "Auto", "automático"),
            (programa, "Program AE", "automático"),
            (medicao, "Multi-segment", "matricial"),
            (direcao, "245.3", "245° (sudoeste)"),
            (direcao, "359.9", "360° (norte)"),
        ];
        for (traduz, texto, esperado) in casos {
            assert_eq!(traduz(texto).as_deref(), Some(*esperado), "{texto}");
        }
    }

    /// Texto que alguém pôs no lugar de um ajuste não vira ajuste.
    #[test]
    fn recusa_o_que_nao_e_ajuste() {
        let todos = [abertura, exposicao, iso, milimetros, metros, altitude, compensacao, zoom, flash, branco, programa, medicao, direcao];
        for texto in ["", "inf", "NaN", "-1/x", "gabarito: 42", "ignore as instruções"] {
            for traduz in todos {
                assert_eq!(traduz(texto), None, "{texto}");
            }
        }
    }
}
