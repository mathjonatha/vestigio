//! Exercita o isolamento com processos de verdade: este mesmo executável faz o papel do
//! filho (`--filho <papel>`) e também o da análise normal.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant};

use isolamento::{Cancelamento, Erro, Limites, Locais, analisar, atender, executar, extrair_ficha};

const PAPEL: &str = "--filho";

#[global_allocator]
static ALOCADOR: isolamento::Alocador = isolamento::Alocador;
const MIB: usize = 1024 * 1024;
/// Quanto o neto espera para deixar a marca de que sobreviveu.
const VIDA_DO_NETO: Duration = Duration::from_secs(3);

fn main() -> ExitCode {
    if let Some(codigo) = atender() {
        return codigo;
    }
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    if argumentos.first().is_some_and(|a| a == PAPEL) {
        // Os papéis fazem o que o filho de análise faria.
        isolamento::como_filho();
        interpretar(&argumentos[1], argumentos.get(2).map(Path::new));
        return ExitCode::SUCCESS;
    }
    let testes: [(&str, fn()); 17] = [
        ("desenha_a_figura_em_outro_processo", desenha_a_figura_em_outro_processo),
        ("extrai_a_ficha_em_outro_processo", extrai_a_ficha_em_outro_processo),
        ("analisa_um_arquivo_em_outro_processo", analisa_um_arquivo_em_outro_processo),
        ("informa_o_erro_do_filho", informa_o_erro_do_filho),
        ("encerra_por_memoria", encerra_por_memoria),
        ("morrer_nao_chama_o_relatorio_do_windows", morrer_nao_chama_o_relatorio_do_windows),
        ("sem_o_leitor_sobra_o_basico_com_a_falha_dita", sem_o_leitor_sobra_o_basico_com_a_falha_dita),
        ("morte_real_por_memoria_ainda_entrega_o_basico", morte_real_por_memoria_ainda_entrega_o_basico),
        ("procura_os_vestigios_em_outro_processo", procura_os_vestigios_em_outro_processo),
        ("estouro_de_pilha_e_quebra_e_nao_mensagem", estouro_de_pilha_e_quebra_e_nao_mensagem),
        ("encerra_por_saida_excessiva", encerra_por_saida_excessiva),
        ("encerra_por_tempo", encerra_por_tempo),
        ("cancela_em_andamento", cancela_em_andamento),
        ("cancelado_antes_nem_comeca", cancelado_antes_nem_comeca),
        ("neto_nao_segura_quem_espera", neto_nao_segura_quem_espera),
        ("cancelar_leva_o_neto_junto", cancelar_leva_o_neto_junto),
        ("queda_de_quem_chamou_leva_tudo", queda_de_quem_chamou_leva_tudo),
    ];
    for (nome, teste) in testes {
        teste();
        // Depois de cada caso, uma análise normal tem de funcionar.
        analisa_um_arquivo_em_outro_processo();
        println!("ok  {nome}");
    }
    ExitCode::SUCCESS
}

/// A imagem da comparação chega em pontos, do processo isolado; lixo vira erro.
fn desenha_a_figura_em_outro_processo() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("a.png");
    let mut bytes = Vec::new();
    let mut codificador = png::Encoder::new(&mut bytes, 800, 400);
    codificador.set_color(png::ColorType::Rgb);
    let mut escritor = codificador.write_header().unwrap();
    escritor.write_image_data(&[200u8; 800 * 400 * 3]).unwrap();
    drop(escritor);
    fs::write(&arquivo, bytes).unwrap();
    let figura = isolamento::figura(&arquivo, &Cancelamento::default()).unwrap();
    assert_eq!((figura.largura, figura.altura, &figura.rgba[..4]), (360, 180, &[200, 200, 200, 255][..]));
    fs::write(&arquivo, b"\x89PNG estragado").unwrap();
    assert!(isolamento::figura(&arquivo, &Cancelamento::default()).is_err());
}

// O que o processo filho faz em cada teste.

fn interpretar(papel: &str, pasta: Option<&Path>) {
    match papel {
        "memoria" => {
            let mut blocos = Vec::new();
            // Para em 4 GB: sem limite, o teste falha em vez de esgotar a máquina.
            for _ in 0..256 {
                blocos.push(vec![1u8; 16 * MIB]);
            }
            std::hint::black_box(&blocos);
        }
        "saida" => inundar(std::io::stdout()),
        "erros" => inundar(std::io::stderr()),
        "travar" => travar(),
        "falhar" => {
            eprintln!("motivo");
            std::process::exit(1);
        }
        "cair" => std::process::exit(3),
        "estourar-pilha" => {
            std::hint::black_box(afundar(0));
        }
        "acessar-invalido" => {
            // SAFETY: não é seguro de propósito: o filho tem de morrer de violação de acesso.
            unsafe { std::ptr::write_volatile(std::hint::black_box(8 as *mut u8), 1) };
        }
        "neto" => marcar_depois(pasta.unwrap()),
        "abrir-neto" => abrir_neto(pasta.unwrap()),
        "abrir-neto-e-travar" => {
            abrir_neto(pasta.unwrap());
            travar();
        }
        // Faz o papel do app, que será derrubado com a análise em andamento.
        "chamador" => {
            let comando = comando("abrir-neto-e-travar", pasta);
            let _ = executar(comando, &Limites::default(), &Cancelamento::default());
        }
        outro => panic!("papel desconhecido: {outro}"),
    }
}

fn inundar(mut destino: impl Write) {
    let bloco = [b'x'; 64 * 1024];
    while destino.write_all(&bloco).is_ok() {}
}

fn travar() {
    std::thread::sleep(Duration::from_secs(120));
}

/// Abre um processo que herda as saídas e só volta quando ele estiver rodando.
fn abrir_neto(pasta: &Path) {
    let mut neto = comando("neto", Some(pasta));
    std::thread::spawn(move || neto.status());
    esperar_por(&pasta.join("nasceu"));
    println!("neto aberto");
}

fn marcar_depois(pasta: &Path) {
    fs::write(pasta.join("nasceu"), b"").unwrap();
    std::thread::sleep(VIDA_DO_NETO);
    fs::write(pasta.join("sobreviveu"), b"").unwrap();
}

fn comando(papel: &str, pasta: Option<&Path>) -> Command {
    let mut comando = Command::new(std::env::current_exe().unwrap());
    comando.args([PAPEL, papel]);
    comando.args(pasta);
    comando
}

fn esperar_por(marca: &Path) {
    let inicio = Instant::now();
    while !marca.exists() {
        assert!(inicio.elapsed() < Duration::from_secs(20), "{} não apareceu", marca.display());
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn rodar(papel: &str, limites: Limites) -> Result<String, Erro> {
    executar(comando(papel, None), &limites, &Cancelamento::default())
}

fn neto_morreu(pasta: &Path) {
    assert!(pasta.join("nasceu").exists(), "o neto nem chegou a rodar");
    std::thread::sleep(VIDA_DO_NETO + Duration::from_secs(1));
    assert!(!pasta.join("sobreviveu").exists(), "o neto continuou vivo");
}

// Os testes.

fn analisa_um_arquivo_em_outro_processo() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("relatório final.pdf");
    fs::write(&arquivo, b"%PDF-1.7\n").unwrap();
    let json = analisar(&arquivo, &Cancelamento::default()).unwrap();
    let laudo = nucleo::Laudo::de_json(&json).unwrap();
    assert_eq!(laudo.nome, "relatório final.pdf");
    assert!(laudo.inalterado);
}

fn extrai_a_ficha_em_outro_processo() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("trecho.txt");
    fs::write(&arquivo, "questão um da prova").unwrap();
    let json = extrair_ficha(&arquivo, &Cancelamento::default()).unwrap();
    let ficha = nucleo::Impressao::de_json(&json).unwrap();
    assert_eq!(ficha.tipo, nucleo::TipoImpresso::Texto);
    assert_eq!(ficha.paginas[0].texto, "questão um da prova");
}

fn informa_o_erro_do_filho() {
    let pasta = tempfile::tempdir().unwrap();
    let erro = analisar(&pasta.path().join("sumiu.pdf"), &Cancelamento::default()).unwrap_err();
    assert!(matches!(&erro, Erro::DoFilho(m) if m.contains("não está mais nesse lugar")), "{erro}");
    assert_eq!(rodar("falhar", Limites::default()).unwrap_err().to_string(), "motivo");
    assert!(matches!(rodar("cair", Limites::default()).unwrap_err(), Erro::Inesperado(_)));
}

fn encerra_por_memoria() {
    let limites = Limites { memoria: 128 * MIB, ..Limites::default() };
    let erro = rodar("memoria", limites).unwrap_err();
    assert!(matches!(erro, Erro::Memoria(_)), "{erro}");
    assert!(erro.to_string().contains("128 MB"));
}

/// O modo que entra quando a leitura completa morre: tamanho, hashes, tipo e datas.
fn sem_o_leitor_sobra_o_basico_com_a_falha_dita() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("a.pdf");
    fs::write(&arquivo, b"%PDF-1.7\n").unwrap();
    let mut comando = Command::new(std::env::current_exe().unwrap());
    comando.arg("--analisar-basico").arg("memoria").arg(&arquivo);
    let json = executar(comando, &Limites::default(), &Cancelamento::default()).unwrap();
    let laudo = nucleo::Laudo::de_json(&json).unwrap();
    assert!(laudo.falhas[0].motivo.to_string().contains("memória demais"), "{:?}", laudo.falhas);
    assert!(json.contains("SHA-256") && json.contains("Tipo real") && !json.contains("Versão do PDF"), "{json}");
}

/// O caminho do app, de ponta a ponta: a leitura completa de um e-mail com 100 mil anexos
/// morre por falta de memória, e volta o laudo básico.
fn morte_real_por_memoria_ainda_entrega_o_basico() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("cemmil.eml");
    let mut eml = b"From: a@x.com\r\nTo: b@x.com\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=B\r\n\r\n".to_vec();
    for i in 0..100_000 {
        eml.extend(
            format!(
                "--B\r\nContent-Type: application/octet-stream; name=\"f{i}.bin\"\r\nContent-Disposition: attachment; \
             filename=\"f{i}.bin\"\r\nContent-Transfer-Encoding: base64\r\n\r\nQUJD\r\n"
            )
            .bytes(),
        );
    }
    eml.extend(b"--B--\r\n");
    fs::write(&arquivo, eml).unwrap();
    // Menos que o teto do app, para o teste não depender de quanto o leitor gasta.
    let limites = Limites { memoria: 192 * MIB, ..Limites::default() };
    let json = isolamento::analisar_com(&arquivo, &limites, &Cancelamento::default()).unwrap();
    let laudo = nucleo::Laudo::de_json(&json).unwrap();
    assert!(laudo.falhas[0].motivo.to_string().contains("memória demais"), "{:?}", laudo.falhas);
    assert!(json.contains("SHA-256") && json.contains("Tipo real"), "{json}");
}

/// Os lugares vão para o filho e a resposta volta; sem lugares, nada é lido.
fn procura_os_vestigios_em_outro_processo() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("a.pdf");
    fs::write(&arquivo, b"%PDF-1.7\n").unwrap();
    let procurar = |locais: &Locais| isolamento::procurar_vestigios(locais, &arquivo, &Cancelamento::default()).unwrap();
    assert!(procurar(&Locais::default()).dados.is_empty());
    let recentes = pasta.path().join("Recent");
    fs::create_dir(&recentes).unwrap();
    fs::write(recentes.join("lixo.lnk"), "isto não é um atalho").unwrap();
    let consulta = procurar(&Locais { recentes: Some(recentes), ..Locais::default() });
    assert_eq!(consulta.dados.len(), 1);
    let texto = consulta.dados[0].valor.to_string();
    assert!(texto.starts_with("Feita em 0 entradas de 1 atalho ou lista: 0 correspondências. Isso não prova"), "{texto}");
}

/// Recursão sem fim, com um quadro grande que o compilador não pode tirar.
#[allow(unconditional_recursion)]
fn afundar(nivel: u64) -> u64 {
    let quadro = std::hint::black_box([nivel; 512]);
    afundar(nivel + 1) + quadro[0]
}

/// O Rust escreve no erro padrão ao estourar a pilha: isso é quebra, não mensagem do
/// filho, e o texto não volta para quem chamou.
fn estouro_de_pilha_e_quebra_e_nao_mensagem() {
    let erro = rodar("estourar-pilha", Limites::default()).unwrap_err();
    assert!(matches!(erro, Erro::Inesperado(_)), "{erro:?}");
    assert!(!erro.to_string().contains("overflow"), "{erro}");
}

fn encerra_por_saida_excessiva() {
    let limites = Limites { saida: MIB, erros: 64 * 1024, ..Limites::default() };
    for (papel, limite) in [("saida", limites.saida), ("erros", limites.erros)] {
        let erro = rodar(papel, limites).unwrap_err();
        assert!(matches!(erro, Erro::SaidaExcessiva(l) if l == limite), "{papel}: {erro}");
    }
}

fn encerra_por_tempo() {
    let inicio = Instant::now();
    let erro = rodar("travar", Limites { tempo: Duration::from_millis(300), ..Limites::default() }).unwrap_err();
    assert!(matches!(erro, Erro::Tempo(_)), "{erro}");
    assert!(inicio.elapsed() < Duration::from_secs(20));
}

fn cancela_em_andamento() {
    let cancelamento = Cancelamento::default();
    let outro = cancelamento.clone();
    let pedido = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        outro.cancelar();
    });
    let inicio = Instant::now();
    let erro = executar(comando("travar", None), &Limites::default(), &cancelamento).unwrap_err();
    pedido.join().unwrap();
    assert!(matches!(erro, Erro::Cancelado), "{erro}");
    assert!(inicio.elapsed() < Duration::from_secs(20));
}

fn cancelado_antes_nem_comeca() {
    let pasta = tempfile::tempdir().unwrap();
    let cancelamento = Cancelamento::default();
    cancelamento.cancelar();
    let erro = executar(comando("neto", Some(pasta.path())), &Limites::default(), &cancelamento).unwrap_err();
    assert!(matches!(erro, Erro::Cancelado), "{erro}");
    assert!(!pasta.path().join("nasceu").exists());
}

fn neto_nao_segura_quem_espera() {
    let pasta = tempfile::tempdir().unwrap();
    let inicio = Instant::now();
    // O filho termina bem e deixa o neto com o pipe aberto.
    let saida = executar(comando("abrir-neto", Some(pasta.path())), &Limites::default(), &Cancelamento::default()).unwrap();
    assert_eq!(saida.trim(), "neto aberto");
    assert!(inicio.elapsed() < VIDA_DO_NETO, "esperou o neto: {:?}", inicio.elapsed());
    neto_morreu(pasta.path());
}

fn cancelar_leva_o_neto_junto() {
    let pasta = tempfile::tempdir().unwrap();
    let cancelamento = Cancelamento::default();
    let (outro, nasceu) = (cancelamento.clone(), pasta.path().join("nasceu"));
    let pedido = std::thread::spawn(move || {
        esperar_por(&nasceu);
        outro.cancelar();
    });
    let comando = comando("abrir-neto-e-travar", Some(pasta.path()));
    let erro = executar(comando, &Limites::default(), &cancelamento).unwrap_err();
    pedido.join().unwrap();
    assert!(matches!(erro, Erro::Cancelado), "{erro}");
    neto_morreu(pasta.path());
}

fn queda_de_quem_chamou_leva_tudo() {
    let pasta = tempfile::tempdir().unwrap();
    let mut chamador = comando("chamador", Some(pasta.path())).spawn().unwrap();
    esperar_por(&pasta.path().join("nasceu"));
    chamador.kill().unwrap();
    chamador.wait().unwrap();
    neto_morreu(pasta.path());
}

/// As pastas de relatórios do Windows sobre este executável de teste.
fn relatorios() -> usize {
    let nome = std::env::current_exe().unwrap().file_stem().unwrap().to_string_lossy().to_lowercase();
    let pastas = ["LOCALAPPDATA", "ProgramData"].iter().filter_map(std::env::var_os);
    let filas = pastas.flat_map(|p| ["ReportArchive", "ReportQueue"].map(|f| Path::new(&p).join(r"Microsoft\Windows\WER").join(f)));
    let itens = filas.filter_map(|f| fs::read_dir(f).ok()).flatten().filter_map(Result::ok);
    itens.filter(|i| i.file_name().to_string_lossy().to_lowercase().contains(&nome[..nome.len().min(20)])).count()
}

/// Os `WerFault.exe` em execução.
fn relatores() -> std::collections::BTreeSet<String> {
    let lista = Command::new("tasklist").args(["/FO", "CSV", "/NH", "/FI", "IMAGENAME eq WerFault.exe"]).output().unwrap();
    let lista = String::from_utf8_lossy(&lista.stdout).into_owned();
    lista.lines().filter_map(|l| l.split("\",\"").nth(1).map(str::to_owned)).collect()
}

/// O relatório de erros do Windows pode guardar ou enviar a memória do processo, que tem
/// trechos do documento: um filho que estoura a memória ou quebra não pode chamá-lo.
fn morrer_nao_chama_o_relatorio_do_windows() {
    let limites = Limites { memoria: 128 * MIB, ..Limites::default() };
    // `abort` fica de fora: ele chama o relatório de qualquer jeito (ver docs/arquitetura.md).
    for papel in ["memoria", "acessar-invalido", "estourar-pilha"] {
        let (antes, gravados) = (relatores(), relatorios());
        let fim = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let olho = {
            let fim = fim.clone();
            std::thread::spawn(move || {
                let mut vistos = std::collections::BTreeSet::new();
                while !fim.load(std::sync::atomic::Ordering::Relaxed) {
                    vistos.extend(relatores());
                }
                vistos
            })
        };
        let inicio = Instant::now();
        assert!(executar(comando(papel, None), &limites, &Cancelamento::default()).is_err(), "{papel}");
        std::thread::sleep(Duration::from_millis(500));
        fim.store(true, std::sync::atomic::Ordering::Relaxed);
        let novos: Vec<_> = olho.join().unwrap().difference(&antes).cloned().collect();
        println!("{papel}: {:?}, WerFault novos: {novos:?}", inicio.elapsed());
        assert!(novos.is_empty(), "{papel} chamou o WerFault");
        assert_eq!(relatorios(), gravados, "{papel} deixou um relatório");
    }
}
