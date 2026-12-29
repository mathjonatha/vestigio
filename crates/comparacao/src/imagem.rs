//! Semelhança entre duas imagens pelas grades de cinza. Fundo branco não conta: duas
//! páginas de texto diferentes têm quase tudo em branco e não podem parecer iguais.

use nucleo::Grade;

const BLOCO: usize = 8;

/// A grade redimensionada por vizinho médio.
fn ajustar(g: &Grade, largura: usize, altura: usize) -> Vec<f32> {
    (0..largura * altura)
        .map(|i| {
            let x = (i % largura) * g.largura / largura;
            let y = (i / largura) * g.altura / altura;
            f32::from(g.pontos[y * g.largura + x])
        })
        .collect()
}

fn media_e_desvio(v: &[f32]) -> (f32, f32) {
    let media = v.iter().sum::<f32>() / v.len() as f32;
    (media, (v.iter().map(|x| (x - media).powi(2)).sum::<f32>() / v.len() as f32).sqrt())
}

/// Diferença média de cinza, num bloco, que recompressão e redimensionamento não causam:
/// há ali outra coisa (uma marca preenchida, um número, um nome).
const BLOCO_DIFERENTE: f32 = 40.0;

/// Fração, de 0 a 1, dos blocos com desenho em que as duas mostram a mesma coisa.
pub(crate) fn semelhanca(a: &Grade, b: &Grade) -> f32 {
    medir(a, b).0
}

/// A semelhança e a maior diferença média entre blocos de mesma posição.
pub(crate) fn medir(a: &Grade, b: &Grade) -> (f32, f32) {
    let valida = |g: &Grade| g.largura >= BLOCO && g.altura >= BLOCO && g.pontos.len() == g.largura * g.altura;
    if !valida(a) || !valida(b) {
        return (0.0, 255.0);
    }
    let proporcao = (a.largura * b.altura) as f32 / (a.altura * b.largura) as f32;
    if !(0.9..=1.1).contains(&proporcao) {
        return (0.0, 255.0);
    }
    let (l, h) = (a.largura, a.altura);
    let (pa, pb) = (ajustar(a, l, h), ajustar(b, l, h));
    let (mut com_desenho, mut iguais, mut pior) = (0, 0, 0f32);
    for by in 0..h / BLOCO {
        for bx in 0..l / BLOCO {
            let bloco =
                |p: &[f32]| -> Vec<f32> { (0..BLOCO * BLOCO).map(|k| p[(by * BLOCO + k / BLOCO) * l + bx * BLOCO + k % BLOCO]).collect() };
            let (va, vb) = (bloco(&pa), bloco(&pb));
            pior = pior.max(va.iter().zip(&vb).map(|(x, y)| (x - y).abs()).sum::<f32>() / va.len() as f32);
            let ((ma, da), (mb, db)) = (media_e_desvio(&va), media_e_desvio(&vb));
            if da < 6.0 && db < 6.0 {
                // Dois blocos lisos: só contam se forem de cores diferentes.
                if (ma - mb).abs() > 40.0 {
                    com_desenho += 1;
                }
                continue;
            }
            com_desenho += 1;
            if da < 6.0 || db < 6.0 {
                continue;
            }
            let soma: f32 = va.iter().zip(&vb).map(|(x, y)| (x - ma) * (y - mb)).sum();
            if soma / (va.len() as f32 * da * db) > 0.85 && (ma - mb).abs() < 40.0 {
                iguais += 1;
            }
        }
    }
    (if com_desenho == 0 { 0.0 } else { iguais as f32 / com_desenho as f32 }, pior)
}

/// Alguma área das duas mostra claramente coisas diferentes?
pub(crate) fn area_diferente(a: &Grade, b: &Grade) -> bool {
    medir(a, b).1 > BLOCO_DIFERENTE
}

/// Diferença média de cinza de um bloco a partir da qual ele mudou, entre duas imagens de
/// mesmas dimensões: regravar o JPEG fica bem abaixo disto.
const MUDOU: f32 = 14.0;
/// Acima desta fração da imagem, já não é "uma área".
const MAIOR_AREA: f32 = 0.35;

/// A única área em que duas grades de mesmo tamanho diferem.
pub(crate) struct Alteracao {
    /// Fração da imagem.
    pub fracao: f32,
    /// Centro da área, de 0 a 1.
    pub centro: (f32, f32),
    /// O retângulo da área: esquerda, topo, largura e altura, em frações da imagem.
    pub caixa: [f32; 4],
    /// Qual das duas (0 é a primeira) mostra ali uma cor só, como sob uma tarja.
    pub lisa: Option<usize>,
}

/// `Some` quando tudo é igual, blocos lisos inclusive, fora de uma área compacta. Marcas
/// espalhadas (um formulário preenchido de outro jeito) não são "uma área".
pub(crate) fn area_alterada(a: &Grade, b: &Grade) -> Option<Alteracao> {
    if a.largura != b.largura || a.altura != b.altura || a.pontos.len() != b.pontos.len() || a.pontos.len() != a.largura * a.altura {
        return None;
    }
    let (l, h) = (a.largura / BLOCO, a.altura / BLOCO);
    if l == 0 || h == 0 {
        return None;
    }
    let bloco = |g: &Grade, i: usize| -> Vec<f32> {
        let (bx, by) = (i % l, i / l);
        (0..BLOCO * BLOCO).map(|k| f32::from(g.pontos[(by * BLOCO + k / BLOCO) * g.largura + bx * BLOCO + k % BLOCO])).collect()
    };
    let mudados: Vec<usize> = (0..l * h)
        .filter(|&i| {
            let soma: f32 = bloco(a, i).iter().zip(bloco(b, i)).map(|(x, y)| (x - y).abs()).sum();
            soma / (BLOCO * BLOCO) as f32 > MUDOU
        })
        .collect();
    let fracao = mudados.len() as f32 / (l * h) as f32;
    if mudados.is_empty() || fracao > MAIOR_AREA {
        return None;
    }
    let xs = || mudados.iter().map(|i| i % l);
    let ys = || mudados.iter().map(|i| i / l);
    let (x0, x1) = (xs().min()?, xs().max()?);
    let (y0, y1) = (ys().min()?, ys().max()?);
    // Compacta: os blocos mudados enchem o retângulo que os contém.
    if mudados.len() * 10 < (x1 - x0 + 1) * (y1 - y0 + 1) * 6 {
        return None;
    }
    // Fração dos blocos mudados que são de uma cor só; os da borda são mistos.
    let lisos = |g: &Grade| mudados.iter().filter(|&&i| media_e_desvio(&bloco(g, i)).1 < 6.0).count() as f32 / mudados.len() as f32;
    let (la, lb) = (lisos(a), lisos(b));
    let lisa = if lb >= 0.3 && lb > 2.0 * la {
        Some(1)
    } else if la >= 0.3 && la > 2.0 * lb {
        Some(0)
    } else {
        None
    };
    let centro = ((x0 + x1 + 1) as f32 / 2.0 / l as f32, (y0 + y1 + 1) as f32 / 2.0 / h as f32);
    let (lx, ly) = (BLOCO as f32 / a.largura as f32, BLOCO as f32 / a.altura as f32);
    let caixa = [x0 as f32 * lx, y0 as f32 * ly, (x1 - x0 + 1) as f32 * lx, (y1 - y0 + 1) as f32 * ly];
    Some(Alteracao { fracao, centro, caixa, lisa })
}
