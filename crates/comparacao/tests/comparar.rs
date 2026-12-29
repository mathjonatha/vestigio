//! A comparação em camadas, com destaque para o que não pode acontecer: afirmar origem
//! comum entre dois documentos diferentes feitos no mesmo modelo.

mod arquivos;

use comparacao::{Camada, Comparacao, Relacao, comparar};
use nucleo::{Impressao, extrair_impressao};

use arquivos::{desenhar, documento, ficha, folha_com, pdf};

fn docx(paginas: &[Vec<String>], autor: &str) -> Vec<u8> {
    let paragrafos: String = paginas.iter().flatten().map(|l| format!("<w:p><w:r><w:t>{l}</w:t></w:r></w:p>")).collect();
    let documento = format!(r#"<w:document xmlns:w="urn:w"><w:body>{paragrafos}</w:body></w:document>"#);
    let nucleo = format!(r#"<p xmlns:dc="d"><dc:creator>{autor}</dc:creator></p>"#);
    let mut escritor = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (nome, conteudo) in [("[Content_Types].xml", "<Types/>"), ("word/document.xml", &documento), ("docProps/core.xml", &nucleo)] {
        escritor.start_file(nome, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut escritor, conteudo.as_bytes()).unwrap();
    }
    escritor.finish().unwrap().into_inner()
}

/// Uma folha no mesmo modelo: moldura, faixa do cabeçalho e uma grade de bolinhas. A capa
/// sem texto legível é o mesmo caso.
fn folha(semente: u64) -> Vec<u8> {
    folha_com(semente, semente)
}

fn comparados(a: (&str, &[u8]), b: (&str, &[u8])) -> Comparacao {
    let pasta = tempfile::tempdir().unwrap();
    comparar(&ficha(pasta.path(), a.0, a.1), &ficha(pasta.path(), b.0, b.1))
}

#[test]
fn copia_identica_e_mesmo_conteudo_com_outro_autor() {
    let paginas = documento(1, 2, 5);
    let original = pdf(&paginas, "Origem", 0);
    let r = comparados(("a.pdf", &original), ("b.pdf", &original));
    assert_eq!((r.camada, r.relacao), (Camada::Identicos, Relacao::MesmaOrigem));
    assert!(r.motivos[0].contains("de onde"), "{:?}", r.motivos);

    let r = comparados(("a.pdf", &original), ("b.pdf", &pdf(&paginas, "Outra pessoa", 0)));
    assert_eq!((r.camada, r.relacao), (Camada::MesmoConteudo, Relacao::MesmaOrigem), "{r:?}");
    assert!(r.diferencas.contains(&"autor: Origem em A, Outra pessoa em B".to_owned()), "{:?}", r.diferencas);

    let r = comparados(("a.docx", &docx(&paginas, "Um")), ("b.docx", &docx(&paginas, "Dois")));
    assert_eq!((r.camada, r.relacao), (Camada::MesmoConteudo, Relacao::MesmaOrigem), "{r:?}");
}

#[test]
fn diz_exatamente_o_que_difere() {
    let paginas = documento(2, 2, 5);
    let original = pdf(&paginas, "E", 0);
    // Só a posição de tudo mudou.
    let r = comparados(("a.pdf", &original), ("b.pdf", &pdf(&paginas, "E", 1)));
    assert_eq!(r.relacao, Relacao::MesmaOrigem, "{r:?}");
    assert_ne!(r.camada, Camada::MesmoConteudo);
    assert!(r.diferencas.iter().any(|d| d.starts_with("página 2: mesmo texto; difere o desenho")), "{:?}", r.diferencas);

    let mut outra = paginas.clone();
    outra[2][1] = "Item 6 - o depósito secreto da unidade sete fica sem registro.".to_owned();
    let r = comparados(("a.pdf", &original), ("b.pdf", &pdf(&outra, "E", 0)));
    assert_eq!((r.camada, r.relacao), (Camada::PartesIguais, Relacao::MesmaOrigem), "{r:?}");
    assert!(r.iguais.contains(&"página 1".to_owned()) && r.iguais.contains(&"página 2".to_owned()), "{:?}", r.iguais);
    let pagina = r.diferencas.iter().find(|d| d.starts_with("página 3")).unwrap();
    assert!(pagina.contains("só em B") && pagina.contains("unidade sete"), "{pagina}");
}

#[test]
fn gravacao_acrescentada_da_a_direcao() {
    let original = pdf(&documento(3, 1, 5), "E", 0);
    let mut depois = original.clone();
    let posicao = depois.len();
    depois.extend_from_slice(b"90 0 obj\n<< /Nota (revisto) >>\nendobj\n");
    let anterior = String::from_utf8_lossy(&original).rsplit("startxref\n").next().unwrap().split('\n').next().unwrap().to_owned();
    let tabela = depois.len();
    depois.extend_from_slice(
        format!("xref\n90 1\n{posicao:010} 00000 n \ntrailer\n<< /Size 91 /Root 1 0 R /Prev {anterior} >>\nstartxref\n{tabela}\n%%EOF\n")
            .as_bytes(),
    );
    let pasta = tempfile::tempdir().unwrap();
    let (a, b) = (ficha(pasta.path(), "a.pdf", &original), ficha(pasta.path(), "b.pdf", &depois));
    let r = comparar(&a, &b);
    assert_eq!(r.relacao, Relacao::AVersaoAnteriorDeB, "{r:?}");
    assert_ne!(r.camada, Camada::Nenhuma, "a direção está provada: a camada não pode dizer que não há nada");
    assert!(r.motivos.iter().any(|m| m.contains("são o arquivo A inteiro")), "{:?}", r.motivos);
    assert_eq!(comparar(&b, &a).relacao, Relacao::BVersaoAnteriorDeA);
}

/// O erro que não pode acontecer: documentos diferentes, mesmo modelo.
#[test]
fn documentos_diferentes_do_mesmo_modelo_nao_tem_relacao() {
    let pasta = tempfile::tempdir().unwrap();
    // Dez de cada tamanho; nos curtos, a capa igual é boa parte do texto.
    let mut maior: f32 = 0.0;
    for (paginas, questoes) in [(1, 2), (1, 3), (1, 8), (3, 6)] {
        let fichas: Vec<Impressao> = (0..10)
            .map(|s| ficha(pasta.path(), &format!("{paginas}-{questoes}-{s}.pdf"), &pdf(&documento(100 + s, paginas, questoes), "E", 0)))
            .collect();
        for (i, a) in fichas.iter().enumerate() {
            for b in &fichas[i + 1..] {
                let r = comparar(a, b);
                assert_eq!(r.relacao, Relacao::SemRelacao, "{paginas} {questoes}: {r:?}");
                maior = maior.max(r.semelhanca.unwrap_or(0.0));
            }
        }
    }
    eprintln!("MEDIDA maior fração de texto em comum entre documentos diferentes: {maior:.2}");
    assert!(maior < 0.8);
}

#[test]
fn imagens_iguais_recomprimidas_e_paginas_diferentes_do_mesmo_modelo() {
    let pasta = tempfile::tempdir().unwrap();
    let imagem = |nome: &str, linhas: &[String], escala: u32| {
        let caminho = pasta.path().join(nome);
        desenhar(linhas, 0.0, escala, &caminho);
        extrair_impressao(&caminho).unwrap()
    };
    let (um, outro) = (documento(5, 1, 5), documento(6, 1, 5));
    let a = imagem("a.png", &um[1], 100);
    let menor = imagem("b.png", &um[1], 70);
    let r = comparar(&a, &menor);
    assert_eq!(r.relacao, Relacao::MesmaOrigem, "{r:?}");
    let diferente = comparar(&a, &imagem("c.png", &outro[1], 100));
    assert_eq!(diferente.relacao, Relacao::SemRelacao, "{diferente:?}");
    // Várias duplas, com poucos e muitos itens: nenhuma pode sair como mesma origem.
    for (semente, questoes) in [(20, 1), (30, 2), (40, 5), (50, 8)] {
        let x = imagem("x.png", &documento(semente, 1, questoes)[1], 100);
        let y = imagem("y.png", &documento(semente + 1, 1, questoes)[1], 100);
        let r = comparar(&x, &y);
        assert_eq!(r.relacao, Relacao::SemRelacao, "{questoes}: {r:?}");
        eprintln!("MEDIDA {questoes} itens, outro documento: imagem {:?}", r.semelhanca);
    }
    eprintln!("MEDIDA mesma página a 70%: {:?}; outro documento do mesmo modelo: {:?}", r.semelhanca, diferente.semelhanca);
}

#[test]
fn entre_imagens_a_diferenca_e_dita_por_inteiro() {
    let r = comparados(("a.png", &folha(1)), ("b.png", &folha(2)));
    assert!(r.diferencas.contains(&"a imagem difere: nos pontos".to_owned()), "{:?}", r.diferencas);
    let frases = r.diferencas.iter().chain(&r.motivos);
    assert!(frases.clone().all(|f| !f.trim_end().ends_with("difere")), "{:?}", frases.collect::<Vec<_>>());
}

#[test]
fn sem_nada_em_comum() {
    let r = comparados(("a.txt", "uma receita de bolo de fubá com goiabada".as_bytes()), ("b.pdf", &pdf(&documento(8, 1, 3), "E", 0)));
    assert_eq!((r.camada, r.relacao), (Camada::Nenhuma, Relacao::SemRelacao), "{r:?}");
}

/// Sem texto lido (idioma não instalado, foto ruim, folha de respostas), imagem parecida
/// não acusa ninguém.
#[test]
fn sem_texto_imagem_parecida_nao_e_mesma_origem() {
    let pasta = tempfile::tempdir().unwrap();
    let sem_ocr = |semente: u64| {
        let mut f = ficha(pasta.path(), &format!("{semente}.png"), &folha(semente));
        f.paginas.clear();
        f
    };
    let (mut falsos, mut maior) = (0, 0f32);
    for par in 0..25u64 {
        let r = comparar(&sem_ocr(2 * par + 1), &sem_ocr(2 * par + 2));
        maior = maior.max(r.semelhanca.unwrap_or(0.0));
        falsos += usize::from(r.relacao != Relacao::SemRelacao);
    }
    eprintln!("MEDIDA 25 pares de folhas diferentes sem OCR: {falsos} falsos positivos, maior semelhança {maior:.2}");
    assert_eq!(falsos, 0);
    // E as que diferem em três marcas só: quase a mesma imagem, outro preenchimento.
    let (mut quase, mut maior) = (0, 0f32);
    for par in 0..25u64 {
        let ficha_de = |preenchedor: u64| {
            let mut f = ficha(pasta.path(), &format!("q{par}-{preenchedor}.png"), &folha_com(par, preenchedor));
            f.paginas.clear();
            f
        };
        let (a, b) = (ficha_de(2 * par), ficha_de(2 * par + 1));
        if a.pontos == b.pontos {
            continue;
        }
        let r = comparar(&a, &b);
        maior = maior.max(r.semelhanca.unwrap_or(0.0));
        quase += usize::from(r.relacao != Relacao::SemRelacao);
    }
    eprintln!("MEDIDA 25 pares que diferem em poucas marcas, sem OCR: {quase} falsos positivos, maior semelhança {maior:.2}");
    assert_eq!(quase, 0);

    // A mesma folha, ponto a ponto, continua a ser o mesmo conteúdo.
    let mesma = comparar(&sem_ocr(7), &ficha(pasta.path(), "copia.png", &folha(7)));
    assert_eq!(mesma.camada, Camada::Identicos);
}

/// Uma cena em cinza, com formas e áreas lisas; `tarja` cobre um pedaço dela.
fn cena(tarja: bool, qualidade_do_ruido: u8) -> Vec<u8> {
    let (largura, altura) = (640u32, 480u32);
    let mut pontos = vec![0u8; (largura * altura) as usize];
    for y in 0..altura {
        for x in 0..largura {
            let (u, v) = (x as f32 / largura as f32, y as f32 / altura as f32);
            let mut cor = if v < 0.4 { 200.0 } else { 90.0 + 120.0 * u };
            if (u - 0.3).powi(2) + (v - 0.6).powi(2) < 0.03 {
                cor = 30.0 + 200.0 * ((u * 40.0).sin().abs());
            }
            if tarja && (0.55..0.85).contains(&u) && (0.15..0.3).contains(&v) {
                cor = 0.0;
            } else if (0.55..0.85).contains(&u) && (0.15..0.3).contains(&v) && (x / 6 + y / 6) % 2 == 0 {
                cor = 40.0;
            }
            // Um ruído pequeno, como o de regravar a imagem.
            let ruido = ((x * 7 + y * 13) % u32::from(qualidade_do_ruido + 1)) as f32;
            pontos[(y * largura + x) as usize] = (cor + ruido).min(255.0) as u8;
        }
    }
    let mut saida = Vec::new();
    let mut codificador = png::Encoder::new(&mut saida, largura, altura);
    codificador.set_color(png::ColorType::Grayscale);
    codificador.write_header().unwrap().write_image_data(&pontos).unwrap();
    saida
}

#[test]
fn a_mesma_imagem_com_uma_tarja_e_dita_como_area_alterada() {
    let r = comparados(("a.png", &cena(false, 0)), ("b.png", &cena(true, 3)));
    assert_eq!((r.camada, r.relacao), (Camada::PartesIguais, Relacao::MesmaOrigem), "{r:?}");
    let frase = r.motivos.iter().find(|m| m.contains("iguais fora de uma área")).unwrap_or_else(|| panic!("{r:?}"));
    assert!(frase.contains("canto superior direito") && frase.contains("Em B, a área é de uma cor só"), "{frase}");
    assert!(r.semelhanca.is_some_and(|s| s > 0.9), "{r:?}");
    // Marcas espalhadas continuam a ser formulário, sem falar de origem.
    let r = comparados(("a.png", &folha(1)), ("b.png", &folha(2)));
    assert_eq!(r.relacao, Relacao::SemRelacao, "{r:?}");
    assert!(!r.motivos.iter().any(|m| m.contains("iguais fora de uma área")), "{r:?}");
}

#[test]
fn pecas_de_montagem_nao_sao_conteudo_em_comum_e_os_campos_sao_ditos() {
    let montar = |texto: &str, autor: &str| {
        let documento = format!(r#"<w:document xmlns:w="urn:w"><w:body><w:p><w:r><w:t>{texto}</w:t></w:r></w:p></w:body></w:document>"#);
        let nucleo = format!(r#"<p xmlns:dc="d"><dc:creator>{autor}</dc:creator></p>"#);
        let mut escritor = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (nome, conteudo) in [
            ("[Content_Types].xml", "<Types/>"),
            ("_rels/.rels", "<Relationships/>"),
            ("word/styles.xml", "<s/>"),
            ("word/settings.xml", "<s/>"),
            ("word/theme/theme1.xml", "<t/>"),
            ("word/document.xml", documento.as_str()),
            ("docProps/core.xml", nucleo.as_str()),
        ] {
            escritor.start_file(nome, zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut escritor, conteudo.as_bytes()).unwrap();
        }
        escritor.finish().unwrap().into_inner()
    };
    let r = comparados(
        ("a.docx", &montar("relatório de vendas do trimestre", "Ana")),
        ("b.docx", &montar("bolo de fubá com goiabada", "Bruno")),
    );
    assert_eq!((r.camada, r.relacao), (Camada::Nenhuma, Relacao::SemRelacao), "{r:?}");
    assert_eq!(r.iguais, ["partes do formato"]);
    assert!(r.diferencas.contains(&"autor: Ana em A, Bruno em B".to_owned()), "{:?}", r.diferencas);
    assert!(r.diferencas.contains(&"word/document.xml: diferente nos dois".to_owned()), "{:?}", r.diferencas);
    assert!(r.diferencas.iter().all(|d| !d.contains("ou diferente em")), "{:?}", r.diferencas);
}
