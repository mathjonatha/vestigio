//! Os bytes do arquivo além do começo: uma janela de 64 KB lida sob demanda e a busca que
//! percorre o arquivo em blocos. Só leitura, e nunca o arquivo inteiro na memória.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::SystemTime;

use design_system::prelude::CampoTexto;

/// Bytes mostrados de cada vez.
pub const JANELA: u64 = 64 * 1024;
/// Lidos de cada vez na busca.
const BLOCO: usize = 1024 * 1024;
/// O que se procura não passa disto.
const MAIOR_PROCURA: usize = 1024;

/// Começo do arquivo de cada formato conhecido: posição, bytes e nome.
const ASSINATURAS: &[(usize, &[u8], &str)] = &[
    (0, b"%PDF-", "PDF"),
    (0, b"\x89PNG\r\n\x1a\n", "PNG"),
    (0, b"\xff\xd8\xff", "JPEG"),
    (0, b"GIF87a", "GIF"),
    (0, b"GIF89a", "GIF"),
    (0, b"PK\x03\x04", "ZIP (também Office e OpenDocument)"),
    (0, b"PK\x05\x06", "ZIP vazio"),
    (0, b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1", "Composto OLE (Office antigo, MSG)"),
    (4, b"ftyp", "MP4, MOV, HEIC e parentes"),
    (0, b"RIFF", "RIFF (WAV, AVI, WebP)"),
    (0, b"7z\xbc\xaf\x27\x1c", "7-Zip"),
    (0, b"Rar!\x1a\x07", "RAR"),
    (0, b"\x1f\x8b", "gzip"),
    (0, b"MZ", "Programa do Windows"),
    (0, b"{\\rtf", "RTF"),
    (0, b"ID3", "MP3"),
    (0, b"OggS", "Ogg"),
    (0, b"SQLite format 3\x00", "Banco SQLite"),
    (0, b"II*\x00", "TIFF"),
    (0, b"MM\x00*", "TIFF"),
    (0, b"BM", "Bitmap"),
];

/// A assinatura no começo do arquivo: nome, posição e tamanho.
pub fn assinatura(inicio: &[u8]) -> Option<(&'static str, usize, usize)> {
    ASSINATURAS.iter().find(|(p, b, _)| inicio.get(*p..*p + b.len()) == Some(*b)).map(|(p, b, nome)| (*nome, *p, b.len()))
}

/// O que procurar. `hexa` aceita pares como "89 50 4E 47"; sem isso, o texto em UTF-8.
pub fn padrao(texto: &str, hexa: bool) -> Result<Vec<u8>, &'static str> {
    let bytes = if hexa {
        let digitos: Vec<u8> = texto.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
        if !digitos.len().is_multiple_of(2) || !digitos.iter().all(u8::is_ascii_hexdigit) {
            return Err("Escreva pares de dígitos hexadecimais, como 89 50 4E 47.");
        }
        let valor = |d: u8| (d as char).to_digit(16).unwrap_or(0) as u8;
        digitos.chunks(2).map(|p| valor(p[0]) * 16 + valor(p[1])).collect()
    } else {
        texto.as_bytes().to_vec()
    };
    match bytes.len() {
        0 => Err("Escreva o que procurar."),
        n if n > MAIOR_PROCURA => Err("O que se procura é longo demais."),
        _ => Ok(bytes),
    }
}

/// "1024" ou "0x400".
pub fn posicao(texto: &str) -> Option<u64> {
    let texto = texto.trim();
    match texto.strip_prefix("0x").or_else(|| texto.strip_prefix("0X")) {
        Some(hexa) => u64::from_str_radix(hexa, 16).ok(),
        None => texto.parse().ok(),
    }
}

/// Tamanho e data de modificação, para saber se o arquivo mudou.
fn retrato(arquivo: &File) -> Option<(u64, SystemTime)> {
    let dados = arquivo.metadata().ok()?;
    Some((dados.len(), dados.modified().ok()?))
}

/// Arquivo de rede não é aberto: o caminho pode vir de um caso guardado.
fn abrir(caminho: &Path) -> Result<(File, u64), String> {
    let falha = || "O arquivo não pôde ser lido".to_owned();
    let lendo = |e: std::io::Error| nucleo::motivo_de_leitura(&e).to_owned();
    if caminho.to_string_lossy().starts_with(r"\\") {
        return Err("Arquivos de rede não são lidos aqui.".into());
    }
    let arquivo = File::open(caminho).map_err(lendo)?;
    let dados = arquivo.metadata().map_err(lendo)?;
    if !dados.is_file() {
        return Err(falha());
    }
    Ok((arquivo, dados.len()))
}

fn ler_de(arquivo: &mut File, desde: u64, quanto: u64) -> std::io::Result<Vec<u8>> {
    arquivo.seek(SeekFrom::Start(desde))?;
    let mut lido = Vec::new();
    arquivo.take(quanto).read_to_end(&mut lido)?;
    Ok(lido)
}

/// A posição, no padrão, do byte que se espera menos no arquivo: o que menos aparece na
/// janela mostrada e, no empate, um que não seja zero, 0xFF nem espaço, os que enchem
/// arquivos binários e texto. Procurar por ele evita comparar o padrão em cada posição
/// de um longo trecho de zeros.
fn ancora(o_que: &[u8], amostra: &[u8]) -> usize {
    let mut vezes = [0usize; 256];
    for &b in amostra {
        vezes[usize::from(b)] += 1;
    }
    let peso = |b: u8| (matches!(b, 0 | 0xFF | b' '), vezes[usize::from(b)]);
    (0..o_que.len()).min_by_key(|&i| peso(o_que[i])).unwrap_or(0)
}

/// A primeira ocorrência a partir de `desde`, lendo em blocos que se sobrepõem.
fn procurar(caminho: &Path, o_que: &[u8], k: usize, desde: u64, parar: &AtomicBool, feito: &AtomicU64) -> Result<Option<u64>, String> {
    let (mut arquivo, _) = abrir(caminho)?;
    let erro = |_| "A leitura falhou no meio da busca.".to_owned();
    arquivo.seek(SeekFrom::Start(desde)).map_err(erro)?;
    let mut bloco = vec![0u8; BLOCO];
    // Quantos bytes do começo do bloco vieram do anterior.
    let mut sobra = 0;
    let mut inicio = desde;
    let raro = o_que[k];
    loop {
        if parar.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let lidos = arquivo.read(&mut bloco[sobra..]).map_err(erro)?;
        if lidos == 0 {
            return Ok(None);
        }
        let cheio = sobra + lidos;
        // `i` é a posição do byte raro; a ocorrência começaria `k` antes.
        let mut i = k;
        while i < cheio {
            let Some(j) = bloco[i..cheio].iter().position(|&b| b == raro) else { break };
            i += j;
            if bloco[i - k..cheio].starts_with(o_que) {
                return Ok(Some(inicio + (i - k) as u64));
            }
            i += 1;
        }
        // Guarda o que pode ser o começo de uma ocorrência cortada.
        let guardar = (o_que.len() - 1).min(cheio);
        bloco.copy_within(cheio - guardar..cheio, 0);
        inicio += (cheio - guardar) as u64;
        sobra = guardar;
        feito.store(inicio, Ordering::Relaxed);
    }
}

struct Busca {
    parar: Arc<AtomicBool>,
    feito: Arc<AtomicU64>,
    chegada: Receiver<Result<Option<u64>, String>>,
    padrao: Vec<u8>,
    /// Começou do meio: se não achar, recomeça do começo uma vez.
    desde: u64,
}

type Avisar = Arc<dyn Fn() + Send + Sync>;

pub struct VisorDeBytes {
    de: Option<PathBuf>,
    /// Onde começa a janela mostrada.
    pub inicio: u64,
    pub tamanho: u64,
    pub dados: Vec<u8>,
    pub assinatura: Option<(&'static str, usize, usize)>,
    pub ir: CampoTexto,
    pub procura: CampoTexto,
    /// 0 procura texto, 1 procura hexadecimal.
    pub modo: usize,
    /// A última ocorrência achada: posição e tamanho.
    pub achado: Option<(u64, usize)>,
    pub aviso: Option<String>,
    /// Manda o visor rolar até esta posição, relativa à janela.
    pub rolar: Option<usize>,
    busca: Option<Busca>,
    /// Tamanho e data de modificação de quando foi aberto aqui.
    visto: Option<(u64, SystemTime)>,
    /// O arquivo mudou desde então.
    pub mudou: bool,
}

impl Default for VisorDeBytes {
    fn default() -> Self {
        Self {
            de: None,
            inicio: 0,
            tamanho: 0,
            dados: Vec::new(),
            assinatura: None,
            ir: CampoTexto::novo(40),
            procura: CampoTexto::novo(2 * MAIOR_PROCURA + 1),
            modo: 0,
            achado: None,
            aviso: None,
            rolar: None,
            busca: None,
            visto: None,
            mudou: false,
        }
    }
}

impl VisorDeBytes {
    /// Passa a mostrar `caminho`, do começo.
    pub fn abrir(&mut self, caminho: &Path) {
        if self.de.as_deref() == Some(caminho) {
            return;
        }
        self.parar();
        self.de = Some(caminho.to_owned());
        (self.inicio, self.tamanho, self.achado, self.aviso, self.assinatura) = (0, 0, None, None, None);
        self.dados.clear();
        (self.visto, self.mudou) = (None, false);
        self.ir.definir("");
        self.mostrar_de(0);
        self.assinatura = assinatura(&self.dados);
    }

    /// Lê de novo, do começo, o arquivo que mudou.
    pub fn recarregar(&mut self) {
        let Some(caminho) = self.de.take() else { return };
        self.abrir(&caminho);
    }

    /// Lê a janela que contém `posicao`.
    pub fn mostrar_de(&mut self, posicao: u64) {
        // A posição pedida fica perto do alto, com um pouco do que vem antes.
        let inicio = if posicao < JANELA / 2 { 0 } else { (posicao & !15) - 256 };
        if self.ler_janela(inicio) {
            self.rolar = Some(posicao.saturating_sub(inicio) as usize);
        }
    }

    fn ler_janela(&mut self, inicio: u64) -> bool {
        let Some(caminho) = &self.de else { return false };
        let lido = abrir(caminho).and_then(|(mut arquivo, tamanho)| {
            let visto = retrato(&arquivo);
            let dados = ler_de(&mut arquivo, inicio, JANELA).map_err(|e| nucleo::motivo_de_leitura(&e).to_owned())?;
            Ok((tamanho, dados, visto))
        });
        match lido {
            Ok((tamanho, dados, visto)) => {
                self.mudou |= self.visto.is_some() && visto != self.visto;
                self.visto = self.visto.or(visto);
                (self.inicio, self.tamanho, self.dados, self.rolar) = (inicio, tamanho, dados, Some(0));
                true
            }
            Err(motivo) => {
                self.aviso = Some(motivo);
                false
            }
        }
    }

    pub fn ir_para_o_campo(&mut self) {
        self.aviso = None;
        match posicao(&self.ir.texto()) {
            Some(p) if p < self.tamanho => self.mostrar_de(p),
            Some(_) => self.aviso = Some("O arquivo não chega a essa posição.".into()),
            None => self.aviso = Some("Escreva a posição em decimal ou como 0x1F00.".into()),
        }
    }

    pub fn janela_anterior(&mut self) {
        self.aviso = None;
        self.ler_janela(self.inicio.saturating_sub(JANELA));
    }

    pub fn proxima_janela(&mut self) {
        self.aviso = None;
        if self.inicio + JANELA < self.tamanho {
            self.ler_janela(self.inicio + JANELA);
        }
    }

    /// Procura a próxima ocorrência depois da última achada, ou desde a janela.
    pub fn procurar(&mut self, avisar: &Avisar) {
        self.parar();
        self.aviso = None;
        let o_que = match padrao(&self.procura.texto(), self.modo == 1) {
            Ok(p) => p,
            Err(motivo) => return self.aviso = Some(motivo.into()),
        };
        // Só continua da última se ela está na tela e tem o tamanho do que se procura.
        let repete = self.achado.filter(|(p, n)| *n == o_que.len() && *p >= self.inicio && *p < self.inicio + JANELA);
        let desde = repete.map_or(self.inicio, |(p, _)| p + 1);
        self.disparar(o_que, desde, avisar);
    }

    fn disparar(&mut self, o_que: Vec<u8>, desde: u64, avisar: &Avisar) {
        let Some(caminho) = self.de.clone() else { return };
        let (parar, feito) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicU64::new(desde)));
        let (envio, chegada) = channel();
        let k = ancora(&o_que, &self.dados);
        let (p, f, a, padrao) = (Arc::clone(&parar), Arc::clone(&feito), Arc::clone(avisar), o_que.clone());
        std::thread::spawn(move || {
            if envio.send(procurar(&caminho, &padrao, k, desde, &p, &f)).is_ok() {
                a();
            }
        });
        self.busca = Some(Busca { parar, feito, chegada, padrao: o_que, desde });
    }

    pub fn parar(&mut self) {
        if let Some(busca) = self.busca.take() {
            busca.parar.store(true, Ordering::Relaxed);
        }
    }

    /// Fração do arquivo já percorrida, se há busca em andamento.
    pub fn andamento(&self) -> Option<f32> {
        self.busca.as_ref().map(|b| (b.feito.load(Ordering::Relaxed) as f64 / self.tamanho.max(1) as f64) as f32)
    }

    pub fn receber(&mut self, avisar: &Avisar) {
        let Some(resposta) = self.busca.as_ref().and_then(|b| b.chegada.try_recv().ok()) else { return };
        let Some(busca) = self.busca.take() else { return };
        match resposta {
            Ok(Some(p)) => {
                self.achado = Some((p, busca.padrao.len()));
                self.mostrar_de(p);
            }
            Ok(None) if busca.desde > 0 => {
                self.disparar(busca.padrao, 0, avisar);
                self.aviso = Some("Chegou ao fim do arquivo; a busca recomeçou do começo.".into());
            }
            Ok(None) => self.aviso = Some("Não foi encontrado no arquivo.".into()),
            Err(motivo) => self.aviso = Some(motivo),
        }
    }
}

#[cfg(test)]
mod testes {
    use std::time::{Duration, Instant};

    use super::*;

    fn procurar_e_esperar(v: &mut VisorDeBytes) {
        let avisar: Avisar = Arc::new(|| {});
        v.procurar(&avisar);
        let inicio = Instant::now();
        while v.andamento().is_some() && inicio.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(2));
            v.receber(&avisar);
        }
    }

    #[test]
    fn le_por_partes_vai_a_uma_posicao_e_procura_na_divisa_dos_blocos() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("grande.pdf");
        let mut bytes = vec![b'.'; 3 * BLOCO];
        bytes[..5].copy_from_slice(b"%PDF-");
        // Atravessa a divisa entre o primeiro e o segundo bloco da busca.
        bytes[BLOCO - 3..BLOCO + 3].copy_from_slice(b"agulha");
        bytes[2 * BLOCO + 100..2 * BLOCO + 106].copy_from_slice(b"agulha");
        std::fs::write(&caminho, &bytes).unwrap();

        let mut v = VisorDeBytes::default();
        v.abrir(&caminho);
        assert_eq!((v.inicio, v.dados.len() as u64, v.tamanho), (0, JANELA, 3 * BLOCO as u64));
        assert_eq!(v.assinatura, Some(("PDF", 0, 5)));
        v.procura.definir("agulha");
        procurar_e_esperar(&mut v);
        assert_eq!(v.achado, Some((BLOCO as u64 - 3, 6)));
        assert!(v.dados[(BLOCO as u64 - 3 - v.inicio) as usize..].starts_with(b"agulha"));
        procurar_e_esperar(&mut v);
        assert_eq!(v.achado.unwrap().0, 2 * BLOCO as u64 + 100);
        // Depois da última, volta à primeira.
        procurar_e_esperar(&mut v);
        assert_eq!(v.achado.unwrap().0, BLOCO as u64 - 3);
        v.modo = 1;
        v.procura.definir("de ad be ef");
        procurar_e_esperar(&mut v);
        assert_eq!(v.aviso.as_deref(), Some("Não foi encontrado no arquivo."));

        v.ir.definir("0x200000");
        v.ir_para_o_campo();
        assert_eq!(v.inicio, 2 * BLOCO as u64 - 256);
        v.proxima_janela();
        assert_eq!(v.inicio, 2 * BLOCO as u64 - 256 + JANELA);
        v.janela_anterior();
        assert_eq!(v.inicio, 2 * BLOCO as u64 - 256);
        v.ir.definir("99999999");
        v.ir_para_o_campo();
        assert!(v.aviso.is_some());
        // O arquivo não é tocado.
        assert_eq!(std::fs::read(&caminho).unwrap(), bytes);
    }

    /// Um padrão que começa com zeros, num arquivo de zeros: a procura vai pelo byte raro,
    /// e a ocorrência é achada também na divisa dos blocos.
    #[test]
    fn padrao_que_comeca_com_zeros() {
        assert_eq!(ancora(&[0, 0, 0, 1], &[0; 100]), 3);
        assert_eq!(ancora(b"aaz", b"aaaa"), 2);
        assert_eq!(ancora(&[0, 0], &[0; 4]), 0);
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("zeros.bin");
        for onde in [BLOCO - 1, BLOCO - 3, BLOCO, 2 * BLOCO + 5] {
            let mut bytes = vec![0u8; 3 * BLOCO];
            bytes[onde] = 1;
            std::fs::write(&caminho, &bytes).unwrap();
            let mut v = VisorDeBytes::default();
            v.abrir(&caminho);
            v.modo = 1;
            v.procura.definir("00 00 00 01");
            procurar_e_esperar(&mut v);
            assert_eq!(v.achado, Some((onde as u64 - 3, 4)), "{onde}");
        }
    }

    /// Mudado, bloqueado ou apagado com a aba aberta: avisa, e o que estava na tela fica.
    #[test]
    fn arquivo_que_muda_some_ou_e_bloqueado() {
        use std::os::windows::fs::OpenOptionsExt;
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("a.bin");
        std::fs::write(&caminho, b"primeiro conteudo").unwrap();
        let mut v = VisorDeBytes::default();
        v.abrir(&caminho);
        assert!(!v.mudou);
        std::fs::write(&caminho, b"outro conteudo, maior que o primeiro").unwrap();
        v.ir.definir("0");
        v.ir_para_o_campo();
        assert!(v.mudou);
        v.recarregar();
        assert!(!v.mudou && v.dados.starts_with(b"outro"));

        let preso = std::fs::OpenOptions::new().read(true).share_mode(0).open(&caminho).unwrap();
        v.ir_para_o_campo();
        v.ir.definir("1");
        v.ir_para_o_campo();
        assert!(v.aviso.as_deref().unwrap().contains("Outro programa"), "{:?}", v.aviso);
        assert!(v.dados.starts_with(b"outro"));
        drop(preso);
        std::fs::remove_file(&caminho).unwrap();
        v.ir_para_o_campo();
        assert!(v.aviso.as_deref().unwrap().contains("não está mais nesse lugar"));
        assert!(v.dados.starts_with(b"outro"));
        v.procura.definir("x");
        procurar_e_esperar(&mut v);
        assert!(v.aviso.as_deref().unwrap().contains("não está mais nesse lugar"));
    }

    #[test]
    fn entradas_ruins() {
        assert_eq!(padrao("89 50 4e47", true), Ok(vec![0x89, 0x50, 0x4e, 0x47]));
        for ruim in ["", "8", "zz", "8é"] {
            assert!(padrao(ruim, true).is_err(), "{ruim}");
        }
        assert_eq!((posicao(" 0x1F "), posicao("31"), posicao("-1")), (Some(31), Some(31), None));
        assert_eq!(assinatura(b""), None);
        let mut v = VisorDeBytes::default();
        v.abrir(Path::new(r"\\servidor\pasta\a"));
        assert!(v.dados.is_empty() && v.aviso.is_some());
    }
}
