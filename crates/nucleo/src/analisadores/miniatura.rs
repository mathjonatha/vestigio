//! A miniatura mostra a mesma coisa que a imagem? As duas são reduzidas a uma grade de
//! cinza e comparadas, em qualquer giro ou espelhamento. Só diferença grande conta.

use jpeg_decoder::{Decoder, PixelFormat};

/// Colunas da grade; as linhas seguem a proporção da miniatura.
const COLUNAS: usize = 64;
const MAX_PIXELS: usize = 100_000_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Resultado {
    Igual,
    OutraImagem,
    TrechoDiferente,
    OutraProporcao,
}

impl Resultado {
    pub fn rotulo(self) -> &'static str {
        match self {
            Resultado::Igual => "mostra a mesma imagem",
            Resultado::OutraImagem => "mostra outra imagem ou outro enquadramento",
            Resultado::TrechoDiferente => "mostra um trecho diferente do que está na imagem",
            Resultado::OutraProporcao => "tem outra proporção: a imagem pode ter sido recortada",
        }
    }
}

#[derive(Clone)]
struct Cinza {
    l: usize,
    a: usize,
    p: Vec<f32>,
}

fn decodificar(bytes: &[u8]) -> Option<Cinza> {
    let mut leitor = Decoder::new(bytes);
    leitor.set_max_decoding_buffer_size(MAX_PIXELS);
    leitor.read_info().ok()?;
    // Reduzir já na decodificação poupa tempo e memória.
    leitor.scale(512, 512).ok()?;
    let pixels = leitor.decode().ok()?;
    let info = leitor.info()?;
    let p: Vec<f32> = match info.pixel_format {
        PixelFormat::L8 => pixels.iter().map(|&v| f32::from(v)).collect(),
        PixelFormat::RGB24 => {
            pixels.as_chunks::<3>().0.iter().map(|c| 0.299 * f32::from(c[0]) + 0.587 * f32::from(c[1]) + 0.114 * f32::from(c[2])).collect()
        }
        _ => return None,
    };
    let (l, a) = (usize::from(info.width), usize::from(info.height));
    (l >= 8 && a >= 8 && p.len() == l * a).then_some(Cinza { l, a, p })
}

impl Cinza {
    fn em(&self, x: usize, y: usize) -> f32 {
        self.p[y * self.l + x]
    }

    fn montar(l: usize, a: usize, valor: impl Fn(usize, usize) -> f32) -> Cinza {
        Cinza { l, a, p: (0..a).flat_map(|y| (0..l).map(move |x| (x, y))).map(|(x, y)| valor(x, y)).collect() }
    }

    fn recortar(&self, x: usize, y: usize, l: usize, a: usize) -> Cinza {
        Cinza::montar(l, a, |i, j| self.em(x + i, y + j))
    }

    /// O maior recorte centrado com a proporção `l`:`a`.
    fn centro(&self, l: usize, a: usize) -> Cinza {
        let largo = (self.a * l / a).clamp(1, self.l);
        let alto = (self.l * a / l).clamp(1, self.a);
        self.recortar((self.l - largo) / 2, (self.a - alto) / 2, largo, alto)
    }

    /// Média de área.
    fn reduzir(&self, l: usize, a: usize) -> Cinza {
        let faixa = |i: usize, n: usize, total: usize| {
            let de = i * total / n;
            de..((i + 1) * total / n).max(de + 1)
        };
        Cinza::montar(l, a, |i, j| {
            let (xs, ys) = (faixa(i, l, self.l), faixa(j, a, self.a));
            let n = (xs.len() * ys.len()) as f32;
            ys.flat_map(|y| xs.clone().map(move |x| self.em(x, y))).sum::<f32>() / n
        })
    }

    /// Giros de 90 graus (0 a 3) e, de 4 a 7, os mesmos espelhados.
    fn orientar(&self, como: u8) -> Cinza {
        let deitada = como % 2 == 1;
        let (l, a) = if deitada { (self.a, self.l) } else { (self.l, self.a) };
        Cinza::montar(l, a, |x, y| {
            let x = if como >= 4 { l - 1 - x } else { x };
            match como % 4 {
                0 => self.em(x, y),
                1 => self.em(y, self.a - 1 - x),
                2 => self.em(self.l - 1 - x, self.a - 1 - y),
                _ => self.em(self.l - 1 - y, x),
            }
        })
    }

    /// Tira as barras pretas que a câmera acrescenta para completar a miniatura. Só em
    /// pares iguais, para não confundir um céu escuro com barra.
    fn sem_barras(&self) -> Cinza {
        let preta = |x: usize, y: usize| self.em(x, y) < 24.0;
        let linhas = (0..self.a / 3).take_while(|&i| (0..self.l).all(|x| preta(x, i) && preta(x, self.a - 1 - i))).count();
        let colunas = (0..self.l / 3).take_while(|&i| (0..self.a).all(|y| preta(i, y) && preta(self.l - 1 - i, y))).count();
        self.recortar(colunas, linhas, self.l - 2 * colunas, self.a - 2 * linhas)
    }

    fn media_e_desvio(&self) -> (f32, f32) {
        let media = self.p.iter().sum::<f32>() / self.p.len() as f32;
        let variancia = self.p.iter().map(|v| (v - media).powi(2)).sum::<f32>() / self.p.len() as f32;
        (media, variancia.sqrt())
    }
}

/// Correlação entre duas grades do mesmo tamanho. `None` quando uma é quase lisa.
fn correlacao(a: &Cinza, b: &Cinza) -> Option<f32> {
    let ((ma, da), (mb, db)) = (a.media_e_desvio(), b.media_e_desvio());
    if da < 8.0 || db < 8.0 {
        return None;
    }
    let soma: f32 = a.p.iter().zip(&b.p).map(|(x, y)| (x - ma) * (y - mb)).sum();
    Some(soma / (a.p.len() as f32 * da * db))
}

/// Média dos vizinhos, um ponto para cada lado. Aplicada às duas, apaga o que a nitidez e a
/// compressão de cada programa puseram de diferente.
fn borrar(c: &Cinza) -> Cinza {
    Cinza::montar(c.l, c.a, |x, y| {
        let (xs, ys) = (x.saturating_sub(1)..(x + 2).min(c.l), y.saturating_sub(1)..(y + 2).min(c.a));
        let n = (xs.len() * ys.len()) as f32;
        ys.flat_map(|j| xs.clone().map(move |i| c.em(i, j))).sum::<f32>() / n
    })
}

/// Largura de cada faixa de tons da curva.
const FAIXA: usize = 8;

/// O tom da imagem que corresponde a cada tom da miniatura. Cada programa clareia e
/// contrasta do seu jeito, e em texto isso não é só brilho e ganho. Vale a mediana, para
/// uma região alterada, que é minoria, não puxar a curva.
fn curva(imagem: &Cinza, miniatura: &Cinza) -> [f32; 256 / FAIXA] {
    let mut tons: [Vec<f32>; 256 / FAIXA] = std::array::from_fn(|_| Vec::new());
    for (&m, &i) in miniatura.p.iter().zip(&imagem.p) {
        tons[(m as usize).min(255) / FAIXA].push(i);
    }
    let medianas = tons.map(|mut t| {
        t.sort_by(f32::total_cmp);
        t.get(t.len() / 2).copied()
    });
    // Tom que a miniatura não tem fica com o do vizinho mais próximo.
    std::array::from_fn(|f| {
        (0..256 / FAIXA)
            .find_map(|d| medianas.get(f.wrapping_sub(d)).copied().flatten().or_else(|| medianas.get(f + d).copied().flatten()))
            .unwrap_or(0.0)
    })
}

/// Blocos na largura em que se compara.
const BLOCOS: usize = 16;
/// Diferença de claro e escuro, na média de um bloco, a partir da qual ele mudou.
const MUDOU: f32 = 40.0;
/// Menos blocos vizinhos que isto é ruído, e não uma região.
const REGIAO: usize = 4;

/// Há uma região contígua em que a distribuição de claros e escuros é outra? As duas vêm no
/// tamanho da miniatura.
fn trecho_diferente(imagem: &Cinza, miniatura: &Cinza) -> bool {
    let (imagem, miniatura) = (borrar(imagem), borrar(miniatura));
    let tons = curva(&imagem, &miniatura);
    let lado = imagem.l.div_ceil(BLOCOS).max(4);
    let (l, a) = (imagem.l / lado, imagem.a / lado);
    let mut marcado: Vec<bool> = (0..l * a)
        .map(|i| {
            let (bx, by) = ((i % l) * lado, (i / l) * lado);
            // Um ponto de deslocamento é arredondamento da redução, não edição.
            let menor = (-1..=1isize)
                .flat_map(|dy| (-1..=1isize).map(move |dx| (dx, dy)))
                .map(|(dx, dy)| {
                    let soma: f32 = (0..lado * lado)
                        .map(|k| {
                            let (x, y) = (bx + k % lado, by + k / lado);
                            let (mx, my) = (x.saturating_add_signed(dx).min(imagem.l - 1), y.saturating_add_signed(dy).min(imagem.a - 1));
                            imagem.em(x, y) - tons[(miniatura.em(mx, my) as usize).min(255) / FAIXA]
                        })
                        .sum();
                    (soma / (lado * lado) as f32).abs()
                })
                .fold(f32::MAX, f32::min);
            menor > MUDOU
        })
        .collect();
    // O maior grupo de blocos vizinhos.
    for inicio in 0..marcado.len() {
        let mut fila = vec![inicio];
        let mut tamanho = 0;
        while let Some(i) = fila.pop() {
            if !std::mem::take(&mut marcado[i]) {
                continue;
            }
            tamanho += 1;
            let (x, y) = (i % l, i / l);
            fila.extend((x > 0).then(|| i - 1));
            fila.extend((x + 1 < l).then(|| i + 1));
            fila.extend((y > 0).then(|| i - l));
            fila.extend((y + 1 < a).then(|| i + l));
        }
        if tamanho >= REGIAO {
            return true;
        }
    }
    false
}

/// `None` quando não dá para comparar: não decodifica ou é uma imagem quase lisa.
pub(super) fn comparar(imagem: &[u8], miniatura: &[u8]) -> Option<Resultado> {
    let inteira = decodificar(miniatura)?;
    let grande = decodificar(imagem)?;
    // Fundo preto em volta da cena parece barra: compara-se com e sem o corte, e vale o
    // que casar melhor.
    let sem_barras = inteira.sem_barras();
    let mut melhor: Option<(f32, Cinza, Cinza, bool)> = None;
    for pequena in [inteira, sem_barras] {
        if pequena.l < 8 || pequena.a < 8 {
            continue;
        }
        let linhas = (COLUNAS * pequena.a / pequena.l).clamp(16, 4 * COLUNAS);
        let alvo = pequena.reduzir(COLUNAS, linhas);
        for como in 0..8 {
            let girada = grande.orientar(como);
            let proporcao = (girada.l as f32 / girada.a as f32) / (pequena.l as f32 / pequena.a as f32);
            let mesma_proporcao = (0.9..=1.1).contains(&proporcao);
            for recorte in [girada.clone(), girada.centro(pequena.l, pequena.a)] {
                if let Some(c) = correlacao(&recorte.reduzir(COLUNAS, linhas), &alvo)
                    && melhor.as_ref().is_none_or(|(m, ..)| c > *m)
                {
                    melhor = Some((c, recorte.reduzir(pequena.l, pequena.a), pequena.clone(), mesma_proporcao));
                }
            }
        }
    }
    let (semelhanca, candidata, miniatura, mesma_proporcao) = melhor?;
    // Em texto, a nitidez de cada programa derruba a correlação ponto a ponto de uma mesma
    // página: vale também a das duas borradas.
    let borradas = correlacao(&borrar(&candidata), &borrar(&miniatura)).unwrap_or(semelhanca);
    Some(if semelhanca.max(borradas) < 0.5 {
        Resultado::OutraImagem
    } else if trecho_diferente(&candidata, &miniatura) {
        Resultado::TrechoDiferente
    } else if !mesma_proporcao {
        Resultado::OutraProporcao
    } else {
        Resultado::Igual
    })
}
