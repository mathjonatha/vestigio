//! Arquivos criados pelo teste: um mesmo modelo de relatório (cabeçalho, aviso e fonte) e
//! itens sorteados por semente.

use std::path::{Path, PathBuf};
use std::process::Command;

use lopdf::content::{Content, Operation};
use lopdf::{Document, Object, Stream, dictionary};
use nucleo::{Impressao, extrair_impressao};

const SUJEITOS: &[&str] = &[
    "o equipamento",
    "a filial",
    "o contrato",
    "o fornecedor",
    "a remessa",
    "o projeto",
    "a fatura",
    "o sistema",
    "a equipe",
    "o estoque",
    "a auditoria",
    "o veículo",
    "a licença",
    "o servidor",
    "a reunião",
    "o orçamento",
];
const VERBOS: &[&str] = &[
    "apresenta",
    "registra",
    "aguarda",
    "conclui",
    "atrasa",
    "renova",
    "solicita",
    "entrega",
    "revisa",
    "cancela",
    "aprova",
    "transfere",
    "atualiza",
    "substitui",
    "recebe",
    "encerra",
];
const OBJETOS: &[&str] = &[
    "duas pendências abertas",
    "um prazo novo",
    "custo acima do previsto",
    "documentos sem assinatura",
    "medição abaixo da meta",
    "pagamento em duplicidade",
    "peças de reposição",
    "acesso temporário",
    "relatório parcial",
    "visita no local",
    "troca de responsável",
    "parecer favorável",
    "saldo remanescente",
    "garantia estendida",
    "ajuste de cadastro",
    "inspeção anual",
    "laudo do fabricante",
    "reembolso aprovado",
    "chave de reserva",
    "ordem de serviço",
];
const FINAIS: &[&str] = &[
    "até o fim do mês",
    "conforme o pedido anterior",
    "sem custo adicional",
    "na unidade de origem",
    "depois da vistoria",
    "com aviso ao setor",
    "em caráter provisório",
    "segundo a planilha anexa",
    "antes do fechamento",
    "a pedido da diretoria",
    "na próxima semana",
    "por falta de material",
    "após a conferência",
    "em duas parcelas",
];

/// Gerador simples e reprodutível.
pub struct Sorte(u64);

impl Sorte {
    pub fn nova(semente: u64) -> Self {
        Self(semente.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn proximo(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn de<'a>(&mut self, lista: &[&'a str]) -> &'a str {
        lista[self.proximo(lista.len())]
    }
}

pub fn frase(sorte: &mut Sorte) -> String {
    format!(
        "{} {} {} {} e {} {}",
        sorte.de(SUJEITOS),
        sorte.de(VERBOS),
        sorte.de(OBJETOS),
        sorte.de(FINAIS),
        sorte.de(VERBOS),
        sorte.de(OBJETOS)
    )
}

pub const CABECALHO: &str = "Empresa Exemplo - Relatório mensal de operações - Responsável e período de referência";
pub const AVISOS: &[&str] = &[
    "Este documento é de uso interno e não deve ser encaminhado sem autorização da área.",
    "Os valores informados seguem o fechamento contábil do último dia útil do período.",
    "Pendências sem responsável definido voltam automaticamente para a gerência do setor.",
    "Anexos e comprovantes ficam arquivados pelo prazo previsto na norma de guarda.",
    "Dúvidas sobre o preenchimento devem ser enviadas à equipe responsável pelo controle.",
];

/// As linhas de cada página: capa com os avisos e páginas de itens.
pub fn documento(semente: u64, paginas: usize, itens: usize) -> Vec<Vec<String>> {
    let mut sorte = Sorte::nova(semente);
    let mut capa = vec![CABECALHO.to_owned()];
    capa.extend(AVISOS.iter().map(|i| (*i).to_owned()));
    let mut todas = vec![capa];
    for p in 0..paginas {
        let mut linhas = vec![CABECALHO.to_owned()];
        for q in 0..itens {
            linhas.push(format!("Item {} - {}.", p * itens + q + 1, frase(&mut sorte)));
            linhas.push(format!("A) {}  B) {}  C) {}", sorte.de(OBJETOS), sorte.de(OBJETOS), sorte.de(OBJETOS)));
        }
        todas.push(linhas);
    }
    todas
}

/// PDF com uma linha de texto por item; `recuo` muda só a posição.
pub fn pdf(paginas: &[Vec<String>], autor: &str, recuo: i64) -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let raiz = doc.new_object_id();
    let fonte =
        doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding" });
    let mut filhas = Vec::new();
    for linhas in paginas {
        let mut operacoes = vec![Operation::new("BT", vec![]), Operation::new("Tf", vec!["F1".into(), 9.into()])];
        operacoes.push(Operation::new("Td", vec![(30 + recuo).into(), 760.into()]));
        for linha in linhas {
            let bytes: Vec<u8> = linha.chars().map(|c| u8::try_from(u32::from(c)).unwrap_or(b'-')).collect();
            operacoes.push(Operation::new("Tj", vec![Object::string_literal(bytes)]));
            operacoes.push(Operation::new("Td", vec![0.into(), (-16).into()]));
        }
        operacoes.push(Operation::new("ET", vec![]));
        let conteudo = doc.add_object(Stream::new(dictionary! {}, Content { operations: operacoes }.encode().unwrap()));
        let pagina = doc.add_object(dictionary! { "Type" => "Page", "Parent" => raiz, "Contents" => conteudo,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
        "Resources" => dictionary! { "Font" => dictionary! { "F1" => fonte } } });
        filhas.push(pagina.into());
    }
    let quantas = filhas.len() as i64;
    doc.objects.insert(raiz, dictionary! { "Type" => "Pages", "Kids" => filhas, "Count" => quantas }.into());
    let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => raiz });
    doc.trailer.set("Root", catalogo);
    let info = doc.add_object(dictionary! { "Author" => Object::string_literal(autor) });
    doc.trailer.set("Info", info);
    let mut saida = Vec::new();
    doc.save_to(&mut saida).unwrap();
    saida
}

/// PNG das linhas, desenhado pelo Windows. `giro` em graus; `escala` em porcentagem.
pub fn desenhar(linhas: &[String], giro: f32, escala: u32, destino: &Path) {
    let pasta = tempfile::tempdir().unwrap();
    let entrada = pasta.path().join("linhas.txt");
    std::fs::write(&entrada, linhas.join("\n")).unwrap();
    let (largura, altura) = (1500 * escala / 100, (80 + 56 * linhas.len() as u32) * escala / 100);
    let roteiro = format!(
        "Add-Type -AssemblyName System.Drawing; $b = New-Object System.Drawing.Bitmap {largura}, {altura}; \
         $g = [System.Drawing.Graphics]::FromImage($b); $g.Clear('White'); $g.TextRenderingHint = 'AntiAlias'; \
         $g.TranslateTransform({mx}, {my}); $g.RotateTransform({giro}); $g.TranslateTransform(-{mx}, -{my}); \
         $g.ScaleTransform({e}, {e}); $f = New-Object System.Drawing.Font 'Times New Roman', 16; $y = 30; \
         foreach ($l in [IO.File]::ReadAllLines('{entrada}', [Text.Encoding]::UTF8)) {{ \
         $g.DrawString($l, $f, [System.Drawing.Brushes]::Black, 30, $y); $y += 56 }}; \
         $b.Save('{saida}', [System.Drawing.Imaging.ImageFormat]::Png)",
        mx = largura / 2,
        my = altura / 2,
        e = f32::from(u16::try_from(escala).unwrap()) / 100.0,
        entrada = entrada.display(),
        saida = destino.display(),
    );
    let feito = Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &roteiro]).output().unwrap();
    assert!(destino.is_file(), "{}", String::from_utf8_lossy(&feito.stderr));
}

pub fn gravar(pasta: &Path, nome: &str, conteudo: &[u8]) -> PathBuf {
    let caminho = pasta.join(nome);
    std::fs::write(&caminho, conteudo).unwrap();
    caminho
}

pub fn ficha(pasta: &Path, nome: &str, conteudo: &[u8]) -> Impressao {
    extrair_impressao(&gravar(pasta, nome, conteudo)).unwrap()
}

/// `modelo` sorteia quase todas as marcas; `preenchedor`, só as das seis primeiras
/// linhas: dois formulários quase iguais.
pub fn folha_com(modelo: u64, preenchedor: u64) -> Vec<u8> {
    let (largura, altura) = (600u32, 800u32);
    let mut pontos = vec![255u8; (largura * altura) as usize];
    let mut pintar = |x0: u32, y0: u32, x1: u32, y1: u32, cor: u8| {
        for y in y0..y1 {
            pontos[(y * largura + x0) as usize..(y * largura + x1) as usize].fill(cor);
        }
    };
    pintar(30, 30, 570, 36, 0);
    pintar(30, 60, 570, 130, 60);
    pintar(30, 770, 570, 776, 0);
    let mut sorte = Sorte::nova(modelo);
    let mut propria = Sorte::nova(preenchedor + 1000);
    for linha_marcada in 0..30u32 {
        let (coluna, linha) = (linha_marcada / 15, linha_marcada % 15);
        let comum = sorte.proximo(5) as u32;
        let marcada = if linha_marcada < 6 { propria.proximo(5) as u32 } else { comum };
        for alternativa in 0..5u32 {
            let (x, y) = (60 + coluna * 280 + alternativa * 40, 170 + linha * 38);
            pintar(x, y, x + 22, y + 22, 0);
            if alternativa != marcada {
                pintar(x + 3, y + 3, x + 19, y + 19, 255);
            }
        }
    }
    let mut saida = Vec::new();
    let mut codificador = png::Encoder::new(&mut saida, largura, altura);
    codificador.set_color(png::ColorType::Grayscale);
    codificador.write_header().unwrap().write_image_data(&pontos).unwrap();
    saida
}
