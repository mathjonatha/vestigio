//! Interpreta o desenho de uma página: onde cada trecho de texto cai, com que fonte, cor e
//! modo, e que formas e imagens são pintadas, incluindo o que está dentro de formulários
//! (Form XObject). É a base do texto por linhas, da comparação de versões e do conteúdo
//! escondido. Nada é executado nem renderizado.

use std::collections::HashMap;
use std::rc::Rc;

use crate::prazo;
use lopdf::content::Content;
use lopdf::{Dictionary, Document, Encoding, Object, ObjectId};

const MAX_CONTEUDO: usize = 16 * 1024 * 1024;
/// Somando as páginas lidas de um documento.
pub(super) const MAX_OPERACOES: usize = 1_500_000;
const MAX_TRECHOS: usize = 20_000;
const MAX_FORMAS: usize = 5_000;
/// Quadrados escuros guardados por página: um código QR desenhado tem milhares.
const MAX_MODULOS: usize = 40_000;
const MAX_PROFUNDIDADE: usize = 6;

/// `[a b c d e f]`, como o PDF escreve.
#[derive(Clone, Copy, Debug)]
pub(super) struct Matriz([f32; 6]);

impl Matriz {
    pub const IDENTIDADE: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    fn translacao(x: f32, y: f32) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, x, y])
    }

    /// `self` aplicada primeiro, depois `outra`.
    fn vezes(self, outra: Self) -> Self {
        let ([a, b, c, d, e, f], [g, h, i, j, k, l]) = (self.0, outra.0);
        Self([a * g + b * i, a * h + b * j, c * g + d * i, c * h + d * j, e * g + f * i + k, e * h + f * j + l])
    }

    fn aplicar(self, x: f32, y: f32) -> (f32, f32) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Caixa {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Trecho {
    /// Um ponto no meio da altura das letras, a `fracao` do caminho ao longo da linha.
    pub fn ponto(&self, fracao: f32) -> (f32, f32) {
        let (dx, dy) = (self.fim.0 - self.x, self.fim.1 - self.y);
        // Para cima em relação à linha de base.
        let (cx, cy) = if self.largura > 0.0 { (-dy / self.largura, dx / self.largura) } else { (0.0, 1.0) };
        let altura = self.tamanho * 0.3;
        (self.x + dx * fracao + cx * altura, self.y + dy * fracao + cy * altura)
    }
}

impl Caixa {
    pub fn de_pontos(pontos: impl IntoIterator<Item = (f32, f32)>) -> Option<Self> {
        pontos.into_iter().fold(None, |caixa, (x, y)| {
            let c = caixa.unwrap_or(Self { x0: x, y0: y, x1: x, y1: y });
            Some(Self { x0: c.x0.min(x), y0: c.y0.min(y), x1: c.x1.max(x), y1: c.y1.max(y) })
        })
    }

    pub fn contem(&self, x: f32, y: f32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }

    pub fn area(&self) -> f32 {
        (self.x1 - self.x0).max(0.0) * (self.y1 - self.y0).max(0.0)
    }

    fn cruzar(&self, outra: &Self) -> Self {
        Self { x0: self.x0.max(outra.x0), y0: self.y0.max(outra.y0), x1: self.x1.min(outra.x1), y1: self.y1.min(outra.y1) }
    }
}

/// Cor de preenchimento em RGB de 0 a 1; `None` quando não se sabe (padrão, espaço próprio).
pub(super) type Cor = Option<[f32; 3]>;

pub(super) struct Trecho {
    /// Vazio quando a fonte não diz como decodificar.
    pub texto: String,
    /// Início da linha de base, em pontos da página.
    pub x: f32,
    pub y: f32,
    pub largura: f32,
    pub tamanho: f32,
    /// Fim da linha de base: o texto pode estar girado.
    pub fim: (f32, f32),
    pub cor: Cor,
    /// Modo de desenho do texto (`Tr`): 3 e 7 não pintam.
    pub modo: i64,
    /// Opacidade do preenchimento.
    pub alfa: f32,
    /// Camada opcional (OCG) em que o trecho está.
    pub camada: Option<ObjectId>,
    /// Posição na ordem de pintura.
    pub ordem: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tipo {
    /// Retângulo pintado com uma cor.
    Retangulo,
    /// Outro desenho preenchido.
    Desenho,
    Imagem,
    Sombreado,
}

pub(super) struct Forma {
    pub caixa: Caixa,
    pub cor: Cor,
    pub tipo: Tipo,
    /// Cobre o que está embaixo: sem transparência nem modo de mistura.
    pub opaca: bool,
    pub ordem: usize,
}

#[derive(Default)]
pub(super) struct Pagina {
    pub trechos: Vec<Trecho>,
    pub formas: Vec<Forma>,
    /// Retângulos escuros preenchidos, um a um: é deles que um código desenhado é feito.
    pub modulos: Vec<Caixa>,
    /// Há trechos de uma fonte que não se sabe decodificar.
    pub sem_fonte: bool,
}

/// O estado gráfico, salvo e restaurado por `q` e `Q`.
#[derive(Clone)]
struct Estado<'a> {
    ctm: Matriz,
    cor: Cor,
    /// Quantos componentes o espaço de cor atual tem, quando são cinza, RGB ou CMYK.
    componentes: Option<usize>,
    alfa: f32,
    mistura: bool,
    recorte: Option<Caixa>,
    fonte: Option<Rc<Fonte<'a>>>,
    tamanho: f32,
    espaco_letra: f32,
    espaco_palavra: f32,
    escala: f32,
    entrelinha: f32,
    modo: i64,
}

impl Default for Estado<'_> {
    fn default() -> Self {
        Self {
            ctm: Matriz::IDENTIDADE,
            // O preto é a cor inicial do PDF.
            cor: Some([0.0; 3]),
            componentes: Some(1),
            alfa: 1.0,
            mistura: false,
            recorte: None,
            fonte: None,
            tamanho: 0.0,
            espaco_letra: 0.0,
            espaco_palavra: 0.0,
            escala: 1.0,
            entrelinha: 0.0,
            modo: 0,
        }
    }
}

struct Fonte<'a> {
    codificacao: Option<Encoding<'a>>,
    /// Larguras por código, em milésimos.
    larguras: HashMap<u32, f32>,
    padrao: f32,
    /// Códigos de dois bytes (fontes compostas).
    composta: bool,
}

fn numero(objeto: Option<&Object>) -> f32 {
    objeto.and_then(|o| o.as_float().ok()).unwrap_or(0.0)
}

fn dicionario<'a>(documento: &'a Document, dono: &'a Dictionary, chave: &[u8]) -> Option<&'a Dictionary> {
    dono.get_deref(chave, documento).ok().and_then(|o| o.as_dict().ok())
}

/// Os recursos de uma página, que podem estar num nó acima dela na árvore.
fn recursos_da_pagina(documento: &Document, pagina: ObjectId) -> Option<&Dictionary> {
    let mut atual = documento.get_dictionary(pagina).ok()?;
    for _ in 0..32 {
        if let Some(recursos) = dicionario(documento, atual, b"Resources") {
            return Some(recursos);
        }
        atual = dicionario(documento, atual, b"Parent")?;
    }
    None
}

fn carregar_fonte<'a>(documento: &'a Document, fonte: &'a Dictionary) -> Fonte<'a> {
    let composta = fonte.get(b"Subtype").and_then(Object::as_name).is_ok_and(|s| s == b"Type0");
    // Uma fonte composta sem `ToUnicode` não diz que letra é cada código: decodificar
    // daria lixo com cara de texto.
    let decodificavel = !composta || fonte.has(b"ToUnicode");
    let codificacao = fonte.get_font_encoding_with_limit(documento, MAX_CONTEUDO).ok().filter(|_| decodificavel);
    let mut larguras = HashMap::new();
    let mut padrao = 500.0;
    if composta {
        let filha = fonte
            .get_deref(b"DescendantFonts", documento)
            .ok()
            .and_then(|o| o.as_array().ok())
            .and_then(|a| documento.dereference(a.first()?).ok()?.1.as_dict().ok());
        if let Some(filha) = filha {
            padrao = filha.get(b"DW").ok().and_then(|o| o.as_float().ok()).unwrap_or(1000.0);
            if let Some(w) = filha.get_deref(b"W", documento).ok().and_then(|o| o.as_array().ok()) {
                larguras_compostas(documento, w, &mut larguras);
            }
        }
    } else if let Some(w) = fonte.get_deref(b"Widths", documento).ok().and_then(|o| o.as_array().ok()) {
        let primeiro = fonte.get(b"FirstChar").and_then(Object::as_i64).unwrap_or(0);
        for (i, largura) in w.iter().take(256).enumerate() {
            larguras.insert((primeiro as u32).wrapping_add(i as u32), numero(Some(largura)));
        }
    }
    Fonte { codificacao, larguras, padrao, composta }
}

/// `W` de uma fonte composta: `c [w1 w2 ...]` ou `primeiro último w`.
fn larguras_compostas(documento: &Document, w: &[Object], larguras: &mut HashMap<u32, f32>) {
    let mut i = 0;
    while i + 1 < w.len() && larguras.len() < 70_000 {
        let primeiro = numero(w.get(i)) as u32;
        match documento.dereference(&w[i + 1]).ok().map(|(_, o)| o) {
            Some(Object::Array(lista)) => {
                for (n, largura) in lista.iter().take(65_536).enumerate() {
                    larguras.insert(primeiro.wrapping_add(n as u32), numero(Some(largura)));
                }
                i += 2;
            }
            _ => {
                let ultimo = numero(w.get(i + 1)) as u32;
                let largura = numero(w.get(i + 2));
                for codigo in primeiro..=ultimo.min(primeiro.saturating_add(65_535)) {
                    larguras.insert(codigo, largura);
                }
                i += 3;
            }
        }
    }
}

struct Interprete<'a> {
    documento: &'a Document,
    saida: Pagina,
    fontes: HashMap<*const Dictionary, Rc<Fonte<'a>>>,
    operacoes: usize,
    ordem: usize,
}

/// O que decide o resultado: os fluxos da página e os recursos que eles usam. Muitas
/// páginas sobre o mesmo conteúdo são uma conta só.
pub(super) type Chave = (Vec<ObjectId>, String);

/// Lê as páginas de um documento, com um teto de operações para o documento todo.
pub(super) struct Leitor<'a> {
    documento: &'a Document,
    orcamento: usize,
    feitas: HashMap<Chave, Rc<Pagina>>,
    /// Alguma página ficou sem ler, ou lida só em parte.
    pub cortado: bool,
}

impl<'a> Leitor<'a> {
    pub fn novo(documento: &'a Document) -> Self {
        Self { documento, orcamento: MAX_OPERACOES, feitas: HashMap::new(), cortado: false }
    }

    /// `None` quando o teto de operações ou o tempo acabou antes desta página.
    pub fn pagina(&mut self, pagina: ObjectId) -> Option<(Chave, Rc<Pagina>)> {
        let recursos = recursos_da_pagina(self.documento, pagina);
        let mut fluxos = self.documento.get_page_contents(pagina);
        // Sem referência não há como saber que duas páginas têm o mesmo conteúdo.
        if fluxos.is_empty() {
            fluxos.push(pagina);
        }
        // Pelo conteúdo, porque muitos programas repetem o dicionário em cada página.
        let chave = (fluxos, recursos.map_or_else(String::new, |r| format!("{r:?}")));
        if let Some(feita) = self.feitas.get(&chave) {
            return Some((chave, Rc::clone(feita)));
        }
        // Descompactar e decodificar o conteúdo custa mesmo que nada seja executado.
        if self.orcamento == 0 || prazo::esgotado() {
            self.cortado = true;
            return None;
        }
        let mut interprete =
            Interprete { documento: self.documento, saida: Pagina::default(), fontes: HashMap::new(), operacoes: self.orcamento, ordem: 0 };
        let bytes = self.documento.get_page_content_with_limit(pagina, MAX_CONTEUDO).unwrap_or_default();
        interprete.executar(&bytes, recursos, Estado::default(), None, 0);
        self.orcamento = interprete.operacoes;
        self.cortado |= self.orcamento == 0;
        let feita = Rc::new(interprete.saida);
        self.feitas.insert(chave.clone(), Rc::clone(&feita));
        Some((chave, feita))
    }
}

impl<'a> Interprete<'a> {
    fn fonte(&mut self, recursos: Option<&'a Dictionary>, nome: &[u8]) -> Option<Rc<Fonte<'a>>> {
        let fontes = dicionario(self.documento, recursos?, b"Font")?;
        let dicionario = dicionario(self.documento, fontes, nome)?;
        let documento = self.documento;
        let fonte = self.fontes.entry(std::ptr::from_ref(dicionario)).or_insert_with(|| Rc::new(carregar_fonte(documento, dicionario)));
        Some(fonte.clone())
    }

    fn executar(
        &mut self,
        bytes: &[u8],
        recursos: Option<&'a Dictionary>,
        inicial: Estado<'a>,
        camada: Option<ObjectId>,
        profundidade: usize,
    ) {
        let Ok(conteudo) = Content::decode(bytes) else { return };
        let mut estado = inicial;
        let mut pilha = Vec::new();
        let (mut matriz_texto, mut matriz_linha) = (Matriz::IDENTIDADE, Matriz::IDENTIDADE);
        let mut marcas: Vec<Option<ObjectId>> = Vec::new();
        let mut caminho: Vec<(f32, f32)> = Vec::new();
        let (mut retangulos, mut curvas) = (0, false);
        let mut recortar = false;
        let mut quadros: Vec<Caixa> = Vec::new();

        for operacao in &conteudo.operations {
            if self.operacoes == 0 {
                return;
            }
            self.operacoes -= 1;
            if self.operacoes.is_multiple_of(4096) && prazo::esgotado() {
                self.operacoes = 0;
                return;
            }
            let op = &operacao.operands;
            let n = |i: usize| numero(op.get(i));
            match operacao.operator.as_str() {
                "q" if pilha.len() < 64 => pilha.push(estado.clone()),
                "Q" => estado = pilha.pop().unwrap_or(estado),
                "cm" => estado.ctm = Matriz([n(0), n(1), n(2), n(3), n(4), n(5)]).vezes(estado.ctm),
                "gs" => self.estado_grafico(recursos, op.first(), &mut estado),
                "g" => (estado.cor, estado.componentes) = (Some([n(0); 3]), Some(1)),
                "rg" => (estado.cor, estado.componentes) = (Some([n(0), n(1), n(2)]), Some(3)),
                "k" => (estado.cor, estado.componentes) = (Some(de_cmyk([n(0), n(1), n(2), n(3)])), Some(4)),
                "cs" => {
                    estado.componentes = op.first().and_then(|o| self.componentes(recursos, o));
                    // A cor inicial de um espaço conhecido é o preto.
                    estado.cor = estado.componentes.map(|_| [0.0; 3]);
                }
                "sc" | "scn" => {
                    let valores = op.iter().map(|o| o.as_float()).collect::<Result<Vec<_>, _>>().unwrap_or_default();
                    estado.cor = match (estado.componentes, valores.as_slice()) {
                        (Some(1), [g]) => Some([*g; 3]),
                        (Some(3), [r, g, b]) => Some([*r, *g, *b]),
                        (Some(4), [c, m, y, k]) => Some(de_cmyk([*c, *m, *y, *k])),
                        _ => None,
                    }
                }
                "BT" => (matriz_texto, matriz_linha) = (Matriz::IDENTIDADE, Matriz::IDENTIDADE),
                "Tf" => {
                    estado.fonte = op.first().and_then(|o| o.as_name().ok()).and_then(|nome| self.fonte(recursos, nome));
                    estado.tamanho = n(1);
                }
                "Tc" => estado.espaco_letra = n(0),
                "Tw" => estado.espaco_palavra = n(0),
                "Tz" => estado.escala = n(0) / 100.0,
                "TL" => estado.entrelinha = n(0),
                "Tr" => estado.modo = op.first().and_then(|o| o.as_i64().ok()).unwrap_or(0),
                "Td" | "TD" => {
                    if operacao.operator == "TD" {
                        estado.entrelinha = -n(1);
                    }
                    matriz_linha = Matriz::translacao(n(0), n(1)).vezes(matriz_linha);
                    matriz_texto = matriz_linha;
                }
                "Tm" => {
                    matriz_linha = Matriz([n(0), n(1), n(2), n(3), n(4), n(5)]);
                    matriz_texto = matriz_linha;
                }
                "T*" => {
                    matriz_linha = Matriz::translacao(0.0, -estado.entrelinha).vezes(matriz_linha);
                    matriz_texto = matriz_linha;
                }
                "Tj" | "TJ" => self.mostrar(op.first(), &estado, &mut matriz_texto, marcas.last().copied().flatten().or(camada)),
                "'" | "\"" => {
                    matriz_linha = Matriz::translacao(0.0, -estado.entrelinha).vezes(matriz_linha);
                    matriz_texto = matriz_linha;
                    let operando = if operacao.operator == "'" { op.first() } else { op.get(2) };
                    self.mostrar(operando, &estado, &mut matriz_texto, marcas.last().copied().flatten().or(camada));
                }
                "BDC" | "BMC" => marcas.push(self.camada_marcada(recursos, op).or(marcas.last().copied().flatten())),
                "EMC" => {
                    marcas.pop();
                }
                "re" => {
                    let (x, y, l, a) = (n(0), n(1), n(2), n(3));
                    let cantos = [(x, y), (x + l, y), (x + l, y + a), (x, y + a)].map(|(x, y)| estado.ctm.aplicar(x, y));
                    if quadros.len() < MAX_MODULOS {
                        quadros.extend(Caixa::de_pontos(cantos));
                    }
                    caminho.extend(cantos);
                    retangulos += 1;
                }
                "m" | "l" => caminho.push(estado.ctm.aplicar(n(0), n(1))),
                "c" | "v" | "y" => {
                    curvas = true;
                    caminho.extend(op.chunks(2).map(|p| estado.ctm.aplicar(numero(p.first()), numero(p.get(1)))));
                }
                "W" | "W*" => recortar = true,
                "f" | "F" | "f*" | "b" | "b*" | "B" | "B*" | "S" | "s" | "n" => {
                    let caixa = Caixa::de_pontos(caminho.iter().copied());
                    let preenche = !matches!(operacao.operator.as_str(), "S" | "s" | "n");
                    if let Some(caixa) = caixa {
                        if preenche {
                            let simples =
                                retangulos == 1 && !curvas && caminho.len() == 4 || retangulos == 0 && !curvas && caminho.len() <= 5;
                            let tipo = if simples { Tipo::Retangulo } else { Tipo::Desenho };
                            self.pintar(caixa, tipo, &estado, estado.cor);
                            if estado.cor.is_some_and(|c| c.iter().all(|&v| v < 0.35)) {
                                let sobra = MAX_MODULOS.saturating_sub(self.saida.modulos.len());
                                self.saida.modulos.extend(quadros.iter().take(sobra));
                            }
                        }
                        if recortar {
                            estado.recorte = Some(estado.recorte.map_or(caixa, |r| r.cruzar(&caixa)));
                        }
                    }
                    caminho.clear();
                    quadros.clear();
                    (retangulos, curvas, recortar) = (0, false, false);
                }
                "sh" => {
                    if let Some(area) = estado.recorte {
                        self.pintar(area, Tipo::Sombreado, &estado, None);
                    }
                }
                "BI" => self.imagem(&estado),
                "Do" => {
                    let nome = op.first().and_then(|o| o.as_name().ok());
                    let camada = marcas.last().copied().flatten().or(camada);
                    if let Some(nome) = nome {
                        self.objeto(recursos, nome, &estado, camada, profundidade);
                    }
                }
                _ => {}
            }
        }
    }

    /// Só os espaços de cinza, RGB e CMYK: numa tinta especial (`Separation`), 1 é a tinta
    /// cheia, e não branco.
    fn componentes(&self, recursos: Option<&'a Dictionary>, nome: &Object) -> Option<usize> {
        let documento = self.documento;
        let nome = nome.as_name().ok()?;
        let por_nome = |n: &[u8]| match n {
            b"DeviceGray" | b"CalGray" => Some(1),
            b"DeviceRGB" | b"CalRGB" => Some(3),
            b"DeviceCMYK" => Some(4),
            _ => None,
        };
        if let Some(n) = por_nome(nome) {
            return Some(n);
        }
        let espacos = dicionario(documento, recursos?, b"ColorSpace")?;
        match documento.dereference(espacos.get(nome).ok()?).ok()?.1 {
            Object::Name(n) => por_nome(n),
            Object::Array(itens) => match itens.first()?.as_name().ok()? {
                b"ICCBased" => {
                    let (_, perfil) = documento.dereference(itens.get(1)?).ok()?;
                    perfil.as_stream().ok()?.dict.get(b"N").and_then(Object::as_i64).ok().map(|n| n as usize)
                }
                familia => por_nome(familia),
            },
            _ => None,
        }
    }

    fn objeto(
        &mut self,
        recursos: Option<&'a Dictionary>,
        nome: &[u8],
        estado: &Estado<'a>,
        camada: Option<ObjectId>,
        profundidade: usize,
    ) {
        let documento = self.documento;
        let Some(xobjetos) = recursos.and_then(|r| dicionario(documento, r, b"XObject")) else { return };
        let Ok(fluxo) = xobjetos.get_deref(nome, documento).and_then(Object::as_stream) else { return };
        match fluxo.dict.get(b"Subtype").and_then(Object::as_name) {
            Ok(b"Image") => {
                let mascara = [&b"SMask"[..], b"Mask", b"ImageMask"].iter().any(|c| fluxo.dict.has(c));
                self.imagem(&Estado { mistura: estado.mistura || mascara, ..estado.clone() });
            }
            Ok(b"Form") if profundidade < MAX_PROFUNDIDADE => {
                let mut interno = estado.clone();
                if let Some(m) = fluxo.dict.get_deref(b"Matrix", documento).ok().and_then(|o| o.as_array().ok())
                    && let [a, b, c, d, e, f] = m.as_slice()
                {
                    let m = [a, b, c, d, e, f].map(|o| numero(Some(o)));
                    interno.ctm = Matriz(m).vezes(interno.ctm);
                }
                let proprios = dicionario(documento, &fluxo.dict, b"Resources").or(recursos);
                let camada = self.camada_de(fluxo.dict.get(b"OC").ok()).or(camada);
                if let Ok(bytes) = fluxo.get_plain_content_with_limit(MAX_CONTEUDO) {
                    self.executar(&bytes, proprios, interno, camada, profundidade + 1);
                }
            }
            _ => {}
        }
    }

    /// A imagem ocupa o quadrado unitário transformado.
    fn imagem(&mut self, estado: &Estado) {
        let cantos = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|(x, y)| estado.ctm.aplicar(x, y));
        if let Some(caixa) = Caixa::de_pontos(cantos) {
            self.pintar(caixa, Tipo::Imagem, estado, None);
        }
    }

    fn pintar(&mut self, caixa: Caixa, tipo: Tipo, estado: &Estado, cor: Cor) {
        self.ordem += 1;
        let caixa = estado.recorte.map_or(caixa, |r| r.cruzar(&caixa));
        if self.saida.formas.len() < MAX_FORMAS && caixa.area() > 0.0 {
            let opaca = estado.alfa > 0.95 && !estado.mistura;
            self.saida.formas.push(Forma { caixa, cor, tipo, opaca, ordem: self.ordem });
        }
    }

    fn mostrar(&mut self, operando: Option<&Object>, estado: &Estado<'a>, matriz: &mut Matriz, camada: Option<ObjectId>) {
        let Some(operando) = operando else { return };
        let partes = match operando {
            Object::Array(partes) => partes.as_slice(),
            unico => std::slice::from_ref(unico),
        };
        let trm = matriz.vezes(estado.ctm);
        let (x, y) = trm.aplicar(0.0, 0.0);
        let [_, _, c, d, _, _] = trm.0;
        let tamanho = estado.tamanho.abs() * c.hypot(d);
        let fonte = estado.fonte.as_deref();
        let mut texto = String::new();
        let mut avanco = 0.0;
        let mut glifos = 0;
        for parte in partes {
            match parte {
                Object::String(bytes, _) => {
                    let composta = fonte.is_some_and(|f| f.composta);
                    let codigos = bytes.chunks(if composta { 2 } else { 1 });
                    for codigo in codigos {
                        let numero = codigo.iter().fold(0u32, |n, &b| n << 8 | u32::from(b));
                        let largura = fonte.map_or(500.0, |f| f.larguras.get(&numero).copied().unwrap_or(f.padrao));
                        let palavra = if codigo == [32] { estado.espaco_palavra } else { 0.0 };
                        avanco += (largura / 1000.0 * estado.tamanho + estado.espaco_letra + palavra) * estado.escala;
                        glifos += 1;
                    }
                    match fonte.and_then(|f| f.codificacao.as_ref()) {
                        Some(codificacao) => texto.push_str(&Document::decode_text(codificacao, bytes).unwrap_or_default()),
                        None => self.saida.sem_fonte = true,
                    }
                }
                ajuste => {
                    let ajuste = numero(Some(ajuste));
                    avanco -= ajuste / 1000.0 * estado.tamanho * estado.escala;
                    // Um salto grande para a direita é um espaço entre palavras.
                    if ajuste < -150.0 && !texto.ends_with(' ') {
                        texto.push(' ');
                    }
                }
            }
        }
        let (fim_x, fim_y) = Matriz::translacao(avanco, 0.0).vezes(*matriz).vezes(estado.ctm).aplicar(0.0, 0.0);
        *matriz = Matriz::translacao(avanco, 0.0).vezes(*matriz);
        self.ordem += 1;
        if glifos > 0 && self.saida.trechos.len() < MAX_TRECHOS {
            let largura = (fim_x - x).hypot(fim_y - y);
            let (cor, modo, alfa, ordem) = (estado.cor, estado.modo, estado.alfa, self.ordem);
            self.saida.trechos.push(Trecho { texto, x, y, largura, tamanho, fim: (fim_x, fim_y), cor, modo, alfa, camada, ordem });
        }
    }

    fn estado_grafico(&self, recursos: Option<&'a Dictionary>, nome: Option<&Object>, estado: &mut Estado) {
        let documento = self.documento;
        let Some(nome) = nome.and_then(|o| o.as_name().ok()) else { return };
        let gs = recursos.and_then(|r| dicionario(documento, r, b"ExtGState")).and_then(|g| dicionario(documento, g, nome));
        let Some(gs) = gs else { return };
        if let Ok(alfa) = gs.get(b"ca").and_then(Object::as_float) {
            estado.alfa = alfa;
        }
        if let Ok(modo) = gs.get(b"BM").and_then(Object::as_name) {
            estado.mistura = modo != b"Normal" && modo != b"Compatible";
        }
        // Uma máscara de transparência também deixa ver o que está embaixo.
        if gs.get(b"SMask").is_ok_and(|m| m.as_name().map_or(true, |n| n != b"None")) {
            estado.mistura = true;
        }
    }

    /// `/OC /nome BDC`: o nome aponta para a camada nos recursos.
    fn camada_marcada(&self, recursos: Option<&'a Dictionary>, operandos: &[Object]) -> Option<ObjectId> {
        let [marca, propriedade] = operandos else { return None };
        if marca.as_name().ok()? != b"OC" {
            return None;
        }
        let nome = propriedade.as_name().ok()?;
        let lista = dicionario(self.documento, recursos?, b"Properties")?;
        self.camada_de(lista.get(nome).ok())
    }

    /// Uma camada (OCG), ou a primeira de um grupo (OCMD).
    fn camada_de(&self, objeto: Option<&Object>) -> Option<ObjectId> {
        let id = objeto?.as_reference().ok()?;
        let dicionario = self.documento.get_dictionary(id).ok()?;
        if !dicionario.has(b"OCGs") {
            return Some(id);
        }
        let membros = dicionario.get(b"OCGs").ok()?;
        let primeiro = membros.as_array().ok().and_then(|a| a.first()).unwrap_or(membros);
        primeiro.as_reference().ok()
    }
}

fn de_cmyk([c, m, y, k]: [f32; 4]) -> [f32; 3] {
    [c, m, y].map(|v| (1.0 - v) * (1.0 - k))
}
