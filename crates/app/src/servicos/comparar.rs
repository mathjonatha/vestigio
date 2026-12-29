//! Lê os dois arquivos no processo isolado e compara as fichas, fora da thread da tela.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use comparacao::Comparacao;
use isolamento::{Cancelamento, Figura};
use nucleo::{Impressao, TipoImpresso};
use relatorio::DocumentoDeComparacao;

/// Letras de texto de cada lado no comparador: acima disto a tela ficaria lenta.
pub const MAX_TEXTO_NA_TELA: usize = 200_000;

/// O que a comparação dos dois deu, com o que a tela mostra.
pub struct Feita {
    pub comparacao: Comparacao,
    pub textos: [String; 2],
    /// Os textos foram cortados em [`MAX_TEXTO_NA_TELA`].
    pub texto_cortado: bool,
    /// Só dos lados que são imagem.
    pub figuras: [Option<Figura>; 2],
    /// SHA-256 e tamanho de cada lado.
    pub identidades: [(String, u64); 2],
}

/// A ficha de um arquivo e, se for imagem, os pontos dela.
pub type Extrair = Arc<dyn Fn(&Path, &Cancelamento) -> Result<(Impressao, Option<Figura>), String> + Send + Sync>;

/// A extração de verdade: tudo no processo isolado.
pub fn isolada() -> Extrair {
    Arc::new(|caminho, cancelamento| {
        let json = isolamento::extrair_ficha(caminho, cancelamento).map_err(|e| e.to_string())?;
        let ficha = Impressao::de_json(&json).map_err(|e| e.to_string())?;
        // Sem a figura a comparação continua valendo.
        let figura = if ficha.tipo == TipoImpresso::Imagem { isolamento::figura(caminho, cancelamento).ok() } else { None };
        Ok((ficha, figura))
    })
}

type Resposta = (u64, Result<Box<Feita>, String>);
type Gravada = Result<PathBuf, String>;

pub struct Comparador {
    extrair: Extrair,
    avisar: Arc<dyn Fn() + Send + Sync>,
    envio: Sender<Resposta>,
    chegada: Receiver<Resposta>,
    gravadas: (Sender<Gravada>, Receiver<Gravada>),
    /// Só vale a resposta do último pedido.
    vez: u64,
    cancelamento: Cancelamento,
}

impl Comparador {
    pub fn novo(extrair: Extrair, avisar: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (envio, chegada) = channel();
        Self { extrair, avisar, envio, chegada, gravadas: channel(), vez: 0, cancelamento: Cancelamento::default() }
    }

    /// Compara `a` com `b`; o pedido anterior é cancelado.
    pub fn comparar(&mut self, a: PathBuf, b: PathBuf) {
        self.cancelar();
        self.cancelamento = Cancelamento::default();
        let (vez, cancelamento) = (self.vez, self.cancelamento.clone());
        let (extrair, envio, avisar) = (Arc::clone(&self.extrair), self.envio.clone(), Arc::clone(&self.avisar));
        std::thread::spawn(move || {
            let resultado = fazer(&extrair, &a, &b, &cancelamento).map(Box::new);
            // Se a janela fechou, não há a quem avisar.
            if envio.send((vez, resultado)).is_ok() {
                avisar();
            }
        });
    }

    pub fn cancelar(&mut self) {
        self.cancelamento.cancelar();
        self.vez += 1;
    }

    pub fn proxima(&self) -> Option<Result<Box<Feita>, String>> {
        self.chegada.try_iter().find(|(vez, _)| *vez == self.vez).map(|(_, r)| r)
    }

    /// Grava o PDF como arquivo novo em `pasta`.
    pub fn exportar(&self, documento: DocumentoDeComparacao, pasta: PathBuf) {
        let (envio, avisar) = (self.gravadas.0.clone(), Arc::clone(&self.avisar));
        std::thread::spawn(move || {
            if envio.send(gravar(&documento, &pasta)).is_ok() {
                avisar();
            }
        });
    }

    pub fn gravada(&self) -> Option<Gravada> {
        self.gravadas.1.try_recv().ok()
    }
}

fn fazer(extrair: &Extrair, a: &Path, b: &Path, cancelamento: &Cancelamento) -> Result<Feita, String> {
    let ler = |caminho: &Path| {
        let nome = caminho.file_name().unwrap_or(caminho.as_os_str()).to_string_lossy();
        extrair(caminho, cancelamento).map_err(|e| format!("{nome}: {e}"))
    };
    let (ficha_a, figura_a) = ler(a)?;
    if cancelamento.cancelado() {
        return Err("cancelada".into());
    }
    let (ficha_b, figura_b) = ler(b)?;
    let comparacao = comparacao::comparar(&ficha_a, &ficha_b);
    let (ta, cortado_a) = texto_de(&ficha_a);
    let (tb, cortado_b) = texto_de(&ficha_b);
    Ok(Feita {
        comparacao,
        textos: [ta, tb],
        texto_cortado: cortado_a || cortado_b,
        figuras: [figura_a, figura_b],
        identidades: [(ficha_a.sha256, ficha_a.tamanho), (ficha_b.sha256, ficha_b.tamanho)],
    })
}

/// O texto das páginas, uma depois da outra, e se precisou cortar.
fn texto_de(ficha: &Impressao) -> (String, bool) {
    let mut texto = String::new();
    let varias = ficha.paginas.len() > 1;
    for (i, pagina) in ficha.paginas.iter().enumerate() {
        if varias {
            texto.push_str(&format!("— página {} —\n", i + 1));
        }
        texto.push_str(&pagina.texto);
        if !texto.ends_with('\n') {
            texto.push('\n');
        }
        if texto.len() > MAX_TEXTO_NA_TELA {
            break;
        }
    }
    let fim = texto.floor_char_boundary(MAX_TEXTO_NA_TELA);
    let cortado = fim < texto.len();
    texto.truncate(fim);
    (texto, cortado)
}

fn gravar(documento: &DocumentoDeComparacao, pasta: &Path) -> Gravada {
    let agora = jiff::Zoned::now();
    let bytes = relatorio::comparacao_pdf(documento, &agora).map_err(|e| e.to_string())?;
    let dia = agora.strftime("%Y-%m-%d");
    for n in 1..1000 {
        let nome = if n == 1 { format!("comparacao-{dia}.pdf") } else { format!("comparacao-{dia} ({n}).pdf") };
        match relatorio::gravar_novo(pasta, &nome, &bytes) {
            Ok(()) => return Ok(pasta.join(nome)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{nome} não pôde ser gravado: {e}")),
        }
    }
    Err("há comparações demais de hoje nessa pasta".into())
}
