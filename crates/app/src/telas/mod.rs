//! Uma tela ou região por arquivo. Aqui só há montagem: nada de disco, thread ou cálculo.

mod ajustes;
mod barra;
mod casos;
mod comparar;
mod conectar;
mod exportar;
mod inicio;
mod lateral;
mod laudo;
mod situacao;

use design_system::dialogos::{escolher_arquivos, escolher_pasta};
use design_system::prelude::*;

use crate::estado::{Estado, Situacao};

/// O que o usuário pediu sobre o arquivo selecionado. Aplicado depois de desenhar.
#[derive(Clone, Copy)]
enum Acao {
    Cancelar,
    AnalisarDeNovo,
    Remover,
}

pub fn principal(ui: &mut Ui, estado: &mut Estado) {
    // Fora da tela inicial não há área de soltar: a janela inteira aceita arquivos.
    if !estado.itens.is_empty() || barra::painel_aberto(estado) {
        let soltos = ui.arquivos_soltos();
        if estado.comparar.aberto && !soltos.is_empty() {
            estado.soltar_na_comparacao(soltos);
        } else {
            estado.adicionar(soltos);
        }
    }
    Caixa::coluna().preencher().mostrar(ui, |ui| {
        if estado.itens.is_empty() && !estado.varrendo() && !barra::painel_aberto(estado) {
            barra::sem_lateral(ui, estado);
            inicio::mostrar(ui, estado);
        } else {
            janela(ui, estado);
        }
        barra_estado(ui, estado);
    });
    casos::confirmar(ui, estado);
    ajustes::confirmar_historico(ui, estado);
    ajustes::confirmar_reinicio(ui, estado);
    atalhos(ui, estado);
}

/// A lateral, se houver, e ao lado dela a barra com o conteúdo.
fn janela(ui: &mut Ui, estado: &mut Estado) {
    Caixa::linha().preencher().alinhar(Alinhar::Esticar).mostrar(ui, |ui| {
        let com_lateral = estado.lateral_aberta && (!estado.itens.is_empty() || estado.varrendo());
        if com_lateral {
            // Um botão é conhecido pelo texto: sem os escopos, o "Adicionar pasta" daqui e o de
            // "Conectar IA" seriam o mesmo, e o clique num acionaria o outro.
            ui.escopo("lateral", |ui| lateral::mostrar(ui, estado));
            separador(ui);
        }
        // O conteúdo nunca pede mais que o resto da janela, ou os botões dela sairiam da tela.
        let ocupado = if com_lateral { lateral::largura(ui) + 1.0 } else { 0.0 };
        Caixa::coluna().preencher().largura_maxima(ui.area().0 - ocupado).mostrar(ui, |ui| {
            let da_barra = barra::sobre_conteudo(ui, estado);
            if estado.ajustes.aberto {
                ui.escopo("ajustes", |ui| ajustes::mostrar(ui, estado));
            } else if estado.comparar.aberto {
                ui.escopo("comparar", |ui| comparar::mostrar(ui, estado));
            } else if estado.casos.aberto {
                ui.escopo("casos", |ui| casos::mostrar(ui, estado));
            } else if estado.exportacao.aberto {
                ui.escopo("exportar", |ui| exportar::mostrar(ui, estado));
            } else if estado.ia.aberto {
                ui.escopo("conectar", |ui| conectar::mostrar(ui, &mut estado.ia));
            } else if let Some(acao) = conteudo(ui, estado).or(da_barra) {
                aplicar(estado, acao);
            }
        });
    });
}

fn conteudo(ui: &mut Ui, estado: &mut Estado) -> Option<Acao> {
    let mut aba = estado.aba;
    let mut vista = std::mem::take(&mut estado.vista);
    vista.aviso = estado.item_atual().and_then(|i| i.aviso.clone());
    let acao = estado.item_atual().and_then(|item| match &item.situacao {
        Situacao::Pronto(resultado) => {
            // A rolagem de cada arquivo é própria.
            vista.procurando = estado.procurando.contains(&item.id());
            ui.escopo(&resultado.laudo.caminho, |ui| laudo::mostrar(ui, resultado, &mut aba, &mut vista));
            None
        }
        _ => situacao::mostrar(ui, item),
    });
    estado.aba = aba;
    estado.vista = vista;
    if std::mem::take(&mut estado.vista.quer_comparar) {
        estado.abrir_comparacao();
    }
    if let Some(busca) = estado.vista.quer_procurar.take() {
        estado.pedir_historico(busca);
    }
    acao
}

/// Aplica o que foi pedido sobre o arquivo selecionado, depois de desenhar a tela.
fn aplicar(estado: &mut Estado, acao: Acao) {
    let Some(indice) = estado.selecionado else { return };
    match acao {
        Acao::Cancelar => estado.cancelar(indice),
        Acao::AnalisarDeNovo => estado.analisar_de_novo(indice),
        Acao::Remover => estado.pedir_remocao(indice),
    }
}

fn barra_estado(ui: &mut Ui, estado: &Estado) {
    BarraEstado::mostrar(ui, |barra| {
        let total = estado.itens.len();
        let texto = match (estado.analisando(), total - estado.cancelados()) {
            (0, _) if total == 0 => "Pronto".to_owned(),
            (0, 1) if total == 1 => "1 arquivo analisado".to_owned(),
            (0, feitos) if feitos == total => format!("{total} arquivos analisados"),
            (0, feitos) => format!("{feitos} de {total} analisados"),
            (n, _) => format!("{} de {total} analisados", total - n),
        };
        barra.texto(&texto, Icone::ARQUIVO, Tom::Neutro);
        barra.texto(&format!("Versão {}", atualizacao::VERSAO), Icone::IMPRESSAO_DIGITAL, Tom::Neutro);
        barra.espacador();
        if let Some(texto) = estado.atualizacao.resumo() {
            barra.texto(&texto, Icone::ATUALIZAR, Tom::Informacao);
        }
        if estado.casos.erro.is_some() && !estado.casos.aberto {
            let aviso = if estado.casos.disponivel() { "Caso não gravado: veja em Casos" } else { "Casos indisponíveis: veja em Casos" };
            barra.texto(aviso, Icone::ERRO, Tom::Perigo);
        }
        match nuvem_conectada(estado) {
            Some(texto) => barra.texto(&texto, Icone::ORIGEM, Tom::Atencao),
            None => barra.texto("Seus arquivos não saem daqui", Icone::LOCAL, Tom::Sucesso),
        }
    });
}

/// "Conectado a <programa>" enquanto uma IA na nuvem puder receber laudos.
fn nuvem_conectada(estado: &Estado) -> Option<String> {
    let mut nomes = estado.ia.quadro.as_ref()?.na_nuvem();
    let primeiro = nomes.next()?;
    Some(match nomes.count() {
        0 => format!("Conectado a {primeiro}"),
        outros => format!("Conectado a {primeiro} e mais {outros}"),
    })
}

fn atalhos(ui: &mut Ui, estado: &mut Estado) {
    match ui.atalho() {
        Some(Atalho::Abrir) => procurar_arquivo(ui, estado),
        Some(atalho) => aplicar_atalho(estado, atalho),
        None => {}
    }
}

/// O que cada atalho faz; o de abrir arquivo precisa da janela e fica em [`atalhos`].
fn aplicar_atalho(estado: &mut Estado, atalho: Atalho) {
    // Com uma pergunta aberta, o teclado é dela.
    if estado.casos.confirmar.is_some() || estado.historico_a_confirmar.is_some() || estado.atualizacao.confirmar {
        return;
    }
    match atalho {
        Atalho::Exportar if estado.prontos().next().is_some() => estado.abrir_exportacao(),
        Atalho::Comparar if estado.item_atual().is_some() => estado.abrir_comparacao(),
        // A primeira vez para a comparação em andamento; a segunda volta ao arquivo.
        Atalho::Voltar if estado.comparar.aberto && estado.comparar.andando => estado.parar_comparacao(),
        Atalho::Voltar => estado.fechar_paineis(),
        _ => {}
    }
}

fn procurar_pasta(ui: &mut Ui, estado: &mut Estado) {
    estado.adicionar(escolher_pasta(ui, "Escolha a pasta para analisar"));
}

fn procurar_arquivo(ui: &mut Ui, estado: &mut Estado) {
    estado.adicionar(escolher_arquivos(ui, "Escolha os arquivos para analisar"));
}

#[cfg(test)]
mod testes {
    use std::path::{Path, PathBuf};

    use design_system::captura::{Tecla, gravar_png, medir_quadros, soltar_arquivos, teclar};
    use mcp::clientes::Cliente;
    use mcp::{Entrada, Linha, Quadro, Situacao as Situacao_};

    use super::*;
    use crate::estado::Item;
    use crate::figuras::Figuras;
    use crate::painel_casos::Confirmacao;
    use crate::servicos::exportacao::Gerado;
    use crate::servicos::historico::Busca;
    use crate::servicos::ia::Aviso;
    use crate::servicos::{Analise, Resultado};

    /// Solta arquivos nas telas de verdade: na área da tela inicial, fora dela, com a lista
    /// aberta e em "Conectar IA".
    #[test]
    fn recebe_arquivos_soltos() {
        const TAMANHO: (u16, u16) = (1120, 760);
        const NA_AREA: (f32, f32) = (560.0, 425.0);
        const FORA: (f32, f32) = (80.0, 120.0);
        let soltar = |estado: &mut Estado, ponto, nomes: &[&str]| {
            soltar_arquivos(TAMANHO, ponto, nomes, |ui| principal(ui, estado)).unwrap();
        };
        let nomes = |estado: &Estado| estado.itens.iter().map(Item::nome).collect::<Vec<_>>();
        let novo = || Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise no teste".into())));

        let mut na_area = novo();
        soltar(&mut na_area, NA_AREA, &["a.pdf", "b.pdf", "c.pdf"]);
        assert_eq!(nomes(&na_area), ["a.pdf", "b.pdf", "c.pdf"], "na área da tela inicial");
        // Já com a lista aberta.
        soltar(&mut na_area, NA_AREA, &["d.pdf"]);
        assert_eq!(nomes(&na_area), ["a.pdf", "b.pdf", "c.pdf", "d.pdf"]);

        let mut fora = novo();
        soltar(&mut fora, FORA, &["a.pdf", "b.pdf"]);
        assert_eq!(nomes(&fora), ["a.pdf", "b.pdf"], "fora da área");

        let mut conectando = novo();
        conectando.ia.aberto = true;
        soltar(&mut conectando, NA_AREA, &["a.pdf"]);
        assert_eq!((nomes(&conectando), conectando.ia.aberto), (vec!["a.pdf".to_owned()], false));
    }

    /// Desenha as telas de verdade, sem janela. As imagens ficam na pasta temporária
    /// `vestigio-capturas`, para conferir o visual.
    #[test]
    fn desenha_as_telas() {
        let pasta = std::env::temp_dir().join("vestigio-capturas");
        std::fs::create_dir_all(&pasta).unwrap();
        let exemplo = pasta.join("contrato assinado.jpg");
        std::fs::write(&exemplo, b"%PDF-1.7\n1 0 obj\n<< /Type /Catalog >>\nendobj\n").unwrap();

        let mut vazio = Estado::novo(Analise::nova(|| {}));
        capturar(&pasta, "inicio", &mut vazio);

        let laudo = nucleo::analisar(&exemplo).unwrap();
        let resultado = Resultado { json: laudo.para_json().unwrap(), laudo, salvo_em: None };
        let mut cheio = Estado::novo(Analise::nova(|| {}));
        cheio.itens = vec![
            Item::novo(exemplo, Situacao::Pronto(Box::new(resultado))),
            Item::novo(PathBuf::from("gravação.mp4"), Situacao::Analisando),
            Item::novo(PathBuf::from("sumiu.pdf"), Situacao::Falhou("o arquivo não existe mais".into())),
            Item::novo(PathBuf::from("planilha de notas.xlsx"), Situacao::Cancelado),
        ];
        for (aba, nome) in ["laudo", "bytes", "json"].into_iter().enumerate() {
            cheio.selecionado = Some(0);
            cheio.aba = aba;
            capturar(&pasta, nome, &mut cheio);
        }
        for (indice, nome) in [(1, "analisando"), (2, "falha"), (3, "cancelado")] {
            cheio.selecionado = Some(indice);
            capturar(&pasta, nome, &mut cheio);
        }
        cheio.lateral_aberta = false;
        capturar(&pasta, "sem-lateral", &mut cheio);
        cheio.lateral_aberta = true;
        capturar_estreitas(&pasta, &mut cheio);
        capturar_conectar(&pasta, &mut cheio);
        capturar_exportar(&pasta, &mut cheio);
        capturar_laudo_cheio(&pasta);
        capturar_casos(&pasta);
        capturar_bytes(&pasta);
        capturar_comparar(&pasta);
        capturar_lista_grande(&pasta);
        capturar_ajustes(&pasta);
    }

    fn capturar_ajustes(pasta: &Path) {
        let mut estado = laudo_cheio(pasta);
        estado.historico_a_confirmar = Some((Busca::EsteComputador, estado.itens[0].id()));
        capturar(pasta, "vestigios-confirmar", &mut estado);
        capturar_em(pasta, "vestigios-confirmar-estreita", (480, 760), &mut estado);
        estado.historico_a_confirmar = Some((Busca::Navegadores, estado.itens[0].id()));
        capturar(pasta, "historico-confirmar", &mut estado);
        capturar_em(pasta, "historico-confirmar-estreita", (480, 760), &mut estado);
        estado.historico_a_confirmar = None;
        estado.abrir_ajustes();
        estado.ajustes.ajustes.exiftool = Some(PathBuf::from(r"C:\Users\exemplo\ferramentas\pasta_de_utilitarios_do_usuario\ExifTool.exe"));
        capturar_em(pasta, "ajustes", (1120, 900), &mut estado);
        capturar_em(pasta, "ajustes-estreita", (480, 1200), &mut estado);
    }

    /// Só o teclado: Esc volta, as setas andam pela lista, Tab chega a um botão e Enter o
    /// aciona. Nada aqui abre diálogo do Windows, que travaria o teste.
    #[test]
    fn o_teclado_anda_pela_lista_e_aciona() {
        const TAMANHO: (u16, u16) = (1120, 760);
        let mut estado = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise no teste".into())));
        let apertar = |estado: &mut Estado, teclas: &[Tecla]| teclar(TAMANHO, teclas, |ui| principal(ui, estado)).unwrap();

        estado.abrir_ajustes();
        apertar(&mut estado, &[Tecla::Escape]);
        assert!(!estado.ajustes.aberto, "Esc volta");

        // Sem arquivos, o primeiro controle da tela é o "Voltar" da barra.
        estado.abrir_ajustes();
        apertar(&mut estado, &[Tecla::Tab, Tecla::Enter]);
        assert!(!estado.ajustes.aberto, "Tab e Enter no Voltar");

        estado.itens = ["a.txt", "b.txt", "c.txt"].map(|n| Item::novo(n.into(), Situacao::Cancelado)).into();
        estado.selecionado = Some(0);
        apertar(&mut estado, &[Tecla::Baixo, Tecla::Baixo]);
        assert_eq!(estado.selecionado, Some(2));
        apertar(&mut estado, &[Tecla::Cima]);
        assert_eq!(estado.selecionado, Some(1));
    }

    /// Mil arquivos: a tela e o tempo de um quadro.
    fn capturar_lista_grande(pasta: &Path) {
        let exemplo = pasta.join("modelo de documento.pdf");
        std::fs::write(&exemplo, b"%PDF-1.7\n").unwrap();
        let laudo = nucleo::analisar(&exemplo).unwrap();
        let mut estado = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise no teste".into())));
        estado.itens = (0..1000)
            .map(|i| {
                let caminho = pasta.join(format!("relatorio_consolidado_do_setor_{i:04}.pdf"));
                let situacao = match i % 7 {
                    0 => Situacao::Falhou("o arquivo não existe mais".into()),
                    1 => Situacao::Analisando,
                    _ => {
                        let resultado = Resultado { json: String::new(), laudo: laudo.clone(), salvo_em: None };
                        Situacao::Pronto(Box::new(resultado))
                    }
                };
                Item::novo(caminho, situacao)
            })
            .collect();
        estado.selecionado = Some(2);
        capturar(pasta, "mil", &mut estado);
        capturar_em(pasta, "mil-estreita", (480, 760), &mut estado);
        for (ordem, filtro, busca) in [(0, 0, ""), (2, 0, ""), (1, 1, "setor_09")] {
            estado.lista.ordem = ordem;
            estado.lista.filtro = filtro;
            estado.lista.busca.definir(busca);
            let mut tempos = medir_quadros((1120, 760), 60, |ui| principal(ui, &mut estado));
            tempos.drain(..5);
            tempos.sort_unstable();
            let (mediana, pior) = (tempos[tempos.len() / 2], tempos[tempos.len() - 1]);
            println!("quadro com 1000 arquivos (ordem {ordem}, filtro {filtro}, busca {busca:?}): mediana {mediana:?}, pior {pior:?}");
            // Folga grande: aqui é o executável de teste, sem otimização completa.
            assert!(mediana.as_millis() < 100, "{mediana:?}");
        }
        capturar(pasta, "mil-busca", &mut estado);
    }

    /// Casos num banco que só existe no teste.
    fn capturar_casos(pasta: &Path) {
        let banco = pasta.join(format!("banco-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&banco);
        let mut vazio = Estado::novo(Analise::nova(|| {}));
        vazio.abrir_banco(&banco);
        vazio.abrir_painel_casos();
        capturar(pasta, "casos-vazio", &mut vazio);

        let mut estado = laudo_cheio(pasta);
        estado.abrir_banco(&banco);
        estado.criar_caso("Vazamento da ata");
        estado.criar_caso(&format!("Investigação {}", "sobre_o_documento_".repeat(4)));
        estado.casos.anotacoes.definir("Falar com quem recebeu a primeira cópia.\nConferir o horário do envio.");
        estado.anotar();
        estado.abrir_painel_casos();
        capturar_em(pasta, "casos", (1120, 1100), &mut estado);
        capturar_em(pasta, "casos-estreita", (480, 1300), &mut estado);
        estado.casos.confirmar = Some(Confirmacao::Excluir(estado.casos.lista[0].id));
        capturar(pasta, "casos-confirmar", &mut estado);
        estado.casos.confirmar = None;
        let id = estado.casos.lista[0].id;
        estado.abrir_caso(id);
        capturar(pasta, "caso-laudo-guardado", &mut estado);
        capturar_em(pasta, "caso-laudo-guardado-estreita", (480, 760), &mut estado);

        let ruim = pasta.join(format!("banco-ruim-{}", std::process::id()));
        std::fs::create_dir_all(&ruim).unwrap();
        std::fs::write(ruim.join(::casos::NOME_DO_BANCO), b"nao e um banco ".repeat(100)).unwrap();
        let mut quebrado = Estado::novo(Analise::nova(|| {}));
        quebrado.abrir_banco(&ruim);
        quebrado.abrir_painel_casos();
        capturar(pasta, "casos-corrompido", &mut quebrado);
    }

    /// Um laudo com tudo: história, datas, contradição, texto enorme e nome comprido.
    fn laudo_cheio(pasta: &Path) -> Estado {
        let exemplo = pasta.join(format!("{}.jpg", "ata_da_reuniao_extraordinaria_".repeat(2)));
        let pdf = "%PDF-1.7\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
            2 0 obj\n<< /Type /Pages /Kids [] /Count 0 >>\nendobj\n\
            3 0 obj\n<< /Author (Maria de Souza) /Producer (Editor de Exemplo 3.1) \
            /CreationDate (D:20260311093000-03'00') /ModDate (D:20260402181500) >>\nendobj\n\
            trailer\n<< /Root 1 0 R /Info 3 0 R >>\n%%EOF\n%%EOF\n";
        std::fs::write(&exemplo, pdf).unwrap();
        let mut laudo = nucleo::analisar(&exemplo).unwrap();
        let longo = "Cláusula retirada: o pagamento será feito em parcela única, sem reajuste. ".repeat(30);
        let endereco = format!("https://exemplo.invalid/anexos/{}", "a1b2c3d4".repeat(20));
        let dado = |campo: &'static str, valor: String| nucleo::Dado {
            campo: campo.into(),
            valor: nucleo::Valor::Texto(valor),
            fonte: "Exemplo do teste".into(),
            certeza: nucleo::Certeza::Indicio,
            liberado: false,
        };
        if let Some(secao) = laudo.secoes.last_mut() {
            secao.dados.push(dado("Texto de versão anterior", longo));
            secao.dados.push(dado("Endereço", endereco));
        }
        if let Some(secao) = laudo.secoes.last_mut() {
            secao.dados.push(dado("Texto coberto", "1 trecho, página 1".into()));
            secao.dados.push(dado("Texto coberto: o que diz", "Valor combinado: 42 mil\nPagamento: parcela única".into()));
        }
        laudo.alertas.push(nucleo::Alerta::novo("Há conteúdo no PDF que não aparece na página", "Encontrado: texto coberto."));
        let evidencias: Vec<_> =
            laudo.secoes.iter().flat_map(|s| &s.dados).filter(|d| d.campo.starts_with("Data de ")).take(2).cloned().collect();
        laudo.contradicoes.push(nucleo::Contradicao {
            regra: "exemplo".into(),
            titulo: "A modificação é anterior à assinatura declarada".into(),
            evidencias,
            explicacao: "Relógio do computador errado".into(),
            forca: nucleo::Forca::Media,
        });
        let figura = |i: usize, dentro_de, dados: Vec<nucleo::Dado>| nucleo::Filho {
            dentro_de,
            papel: if i == 0 { "anexo".into() } else { "figura".into() },
            nome: Some(format!("figura_recortada_da_sala_de_reuniao_numero_{i}.jpg")),
            tipo: "JPEG".into(),
            tamanho: 1024 * (i as u64 + 1),
            sha256: "9cd7cf199d804501d42bdac4121fab7239452011cc3d994be69cf5078218cad1".into(),
            dados,
            incompleto: Vec::new(),
        };
        laudo.filhos = vec![figura(0, None, Vec::new()), figura(1, Some(0), vec![dado("Câmera", "Canon EOS".into())])];
        laudo.filhos.extend((2..8).map(|i| figura(i, None, Vec::new())));
        laudo.alertas.push(nucleo::Alerta::novo(nucleo::ALERTA_MINIATURA, "Compare as duas."));
        for marco in laudo.linha_do_tempo.iter_mut().take(1) {
            marco.contradito = true;
        }
        let resultado = Resultado { json: laudo.para_json().unwrap(), laudo, salvo_em: None };
        let mut estado = Estado::novo(Analise::nova(|| {}));
        estado.itens = vec![Item::novo(exemplo.clone(), Situacao::Pronto(Box::new(resultado)))];
        estado.selecionado = Some(0);
        estado.vista.figuras = Figuras::com(exemplo, [pontos(300, 200, 40), pontos(160, 120, 200)]);
        estado
    }

    /// Um degradê, para a captura ter o que mostrar.
    fn pontos(largura: u16, altura: u16, azul: u8) -> isolamento::Figura {
        let ponto = |i: u32| [(i % u32::from(largura) % 256) as u8, (i / u32::from(largura) % 256) as u8, azul, 255];
        isolamento::Figura { largura, altura, rgba: (0..u32::from(largura) * u32::from(altura)).flat_map(ponto).collect() }
    }

    fn capturar_laudo_cheio(pasta: &Path) {
        let mut estado = laudo_cheio(pasta);
        capturar_em(pasta, "cheio", (1120, 4200), &mut estado);
        // Cada captura é outra janela: as figuras da anterior não servem nela.
        let caminho = estado.itens[0].caminho.clone();
        estado.vista.figuras = Figuras::com(caminho, [pontos(300, 200, 40), pontos(160, 120, 200)]);
        capturar_em(pasta, "cheio-estreito", (480, 5600), &mut estado);
        // Os arquivos de dentro, sem o resto na frente.
        let mut de_dentro = laudo_cheio(pasta);
        if let Situacao::Pronto(r) = &mut de_dentro.itens[0].situacao {
            let l = &mut r.laudo;
            (l.alertas, l.falhas, l.contradicoes) = Default::default();
            (l.secoes, l.cadeia, l.lacunas, l.linha_do_tempo) = Default::default();
            l.cobertura.clear();
        }
        capturar_em(pasta, "dentro", (1120, 1900), &mut de_dentro);
        capturar_em(pasta, "dentro-estreita", (480, 2600), &mut de_dentro);
        // "Ver no laudo": a rolagem vai até o dado pedido.
        let prefixo = estado.itens[0].caminho.display().to_string();
        estado.vista.revelar.pedir(format!("{prefixo}#contradicoes"));
        capturar(pasta, "revelado", &mut estado);
    }

    /// A escolha, a comparação de textos e de imagens, com nomes longos.
    fn capturar_comparar(pasta: &Path) {
        let dir = tempfile::tempdir().unwrap();
        let longo = "relatorio_financeiro_consolidado_do_setor_de_planejamento_versao_final";
        let png = |cor: u8| {
            let mut bytes = Vec::new();
            let mut codificador = png::Encoder::new(&mut bytes, 64, 40);
            codificador.set_color(png::ColorType::Rgb);
            let mut escritor = codificador.write_header().unwrap();
            let pontos: Vec<u8> = (0..64 * 40).flat_map(|i| [(i % 64 * 4) as u8, if i % 64 < 20 { cor } else { 90 }, 160]).collect();
            escritor.write_image_data(&pontos).unwrap();
            drop(escritor);
            bytes
        };
        let arquivos = [
            (format!("{longo}.txt"), "Contrato de exemplo\nValor: 40 mil\nPrazo: 30 dias\nAssinado em março".as_bytes().to_vec()),
            (format!("{longo}_2.txt"), "Contrato de exemplo\nValor: 42 mil\nPrazo: 30 dias\nAssinado em abril".as_bytes().to_vec()),
            (format!("{longo}.png"), png(20)),
            (format!("{longo}_2.png"), png(220)),
        ];
        let mut estado = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise".into())));
        estado.ligar_comparacao(std::sync::Arc::new(|c: &Path, _: &isolamento::Cancelamento| {
            let ficha = nucleo::extrair_impressao(c).map_err(|e| e.to_string())?;
            Ok((ficha, nucleo::figura_do_arquivo(c, 360).ok()))
        }));
        for (nome, bytes) in &arquivos {
            let caminho = dir.path().join(nome);
            std::fs::write(&caminho, bytes).unwrap();
            let laudo = nucleo::analisar(&caminho).unwrap();
            let resultado = Resultado { json: String::new(), laudo, salvo_em: None };
            estado.itens.push(Item::novo(caminho, Situacao::Pronto(Box::new(resultado))));
        }
        estado.selecionado = Some(0);
        capturar(pasta, "comparar-botao", &mut estado);
        estado.abrir_comparacao();
        capturar(pasta, "comparar-escolha", &mut estado);
        capturar_em(pasta, "comparar-escolha-estreita", (480, 760), &mut estado);
        let comparar = |estado: &mut Estado, a: usize, b: usize| {
            estado.comparar.lados = [Some(estado.itens[a].caminho.clone()), None];
            let outro = estado.itens[b].caminho.clone();
            estado.escolher_lado(1, outro);
            let inicio = std::time::Instant::now();
            while estado.comparar.andando && inicio.elapsed().as_secs() < 60 {
                std::thread::sleep(std::time::Duration::from_millis(10));
                estado.receber();
            }
            assert!(matches!(estado.comparar.resultado, Some(Ok(_))));
        };
        comparar(&mut estado, 0, 1);
        capturar_em(pasta, "comparar-texto", (1120, 1900), &mut estado);
        capturar_em(pasta, "comparar-texto-estreita", (480, 2800), &mut estado);
        // Uma versão anterior, com partes internas: recolhidas e abertas.
        if let Some(Ok(feita)) = &mut estado.comparar.resultado {
            feita.comparacao.relacao = relatorio::RELACOES[1];
            feita.comparacao.diferencas.push("word/document.xml: só em A, ou diferente em B".into());
            feita.comparacao.iguais.push("word/styles.xml".into());
        }
        capturar_em(pasta, "comparar-versao", (1120, 760), &mut estado);
        estado.comparar.ver_partes = true;
        capturar_em(pasta, "comparar-partes", (1120, 2200), &mut estado);
        estado.comparar.ver_partes = false;
        comparar(&mut estado, 2, 3);
        if let Some(Ok(feita)) = &mut estado.comparar.resultado {
            feita.comparacao.area = Some([0.0, 0.2, 0.35, 0.5]);
        }
        // Cada tema é outra janela: as texturas de uma não servem na outra.
        for (nome, tamanho) in [("comparar-imagem", (1120, 1900)), ("comparar-imagem-estreita", (480, 2800))] {
            for (sufixo, escuro) in [("claro", false), ("escuro", true)] {
                estado.comparar.texturas.clear();
                gravar_png(&pasta.join(format!("{nome}-{sufixo}.png")), tamanho, escuro, |ui| principal(ui, &mut estado)).unwrap();
            }
        }
        estado.comparar.andando = true;
        capturar(pasta, "comparar-andando", &mut estado);
        estado.comparar.andando = false;
    }

    fn capturar_bytes(pasta: &Path) {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join(format!("{}.pdf", "relatorio_financeiro_consolidado_".repeat(3)));
        let mut bytes = b"%PDF-1.7\n".to_vec();
        bytes.resize(300_000, b'.');
        bytes[200_000..200_006].copy_from_slice(b"agulha");
        std::fs::write(&caminho, &bytes).unwrap();
        let laudo = nucleo::analisar(&caminho).unwrap();
        let resultado = Resultado { json: String::new(), laudo, salvo_em: None };
        let mut estado = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise".into())));
        estado.itens = vec![Item::novo(caminho.clone(), Situacao::Pronto(Box::new(resultado)))];
        estado.selecionado = Some(0);
        estado.aba = 1;
        capturar_em(pasta, "bytes", (1120, 900), &mut estado);
        capturar_em(pasta, "bytes-estreita", (480, 1000), &mut estado);
        estado.vista.bytes.procura.definir("agulha");
        let avisar = estado.vista.avisar.clone();
        estado.vista.bytes.procurar(&avisar);
        let inicio = std::time::Instant::now();
        while estado.vista.bytes.andamento().is_some() && inicio.elapsed().as_secs() < 30 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            estado.vista.bytes.receber(&avisar);
        }
        assert_eq!(estado.vista.bytes.achado, Some((200_000, 6)));
        estado.vista.bytes.rolar = Some((200_000 - estado.vista.bytes.inicio) as usize);
        capturar_em(pasta, "bytes-achado", (1120, 900), &mut estado);
    }

    #[test]
    fn os_atalhos_de_comparar_e_voltar() {
        let mut estado = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise".into())));
        aplicar_atalho(&mut estado, Atalho::Comparar);
        assert!(!estado.comparar.aberto, "sem arquivo não há o que comparar");
        estado.itens = vec![Item::novo("a.txt".into(), Situacao::Cancelado)];
        estado.selecionado = Some(0);
        aplicar_atalho(&mut estado, Atalho::Comparar);
        assert!(estado.comparar.aberto);
        estado.comparar.andando = true;
        aplicar_atalho(&mut estado, Atalho::Voltar);
        assert!(estado.comparar.aberto && !estado.comparar.andando);
        aplicar_atalho(&mut estado, Atalho::Voltar);
        assert!(!estado.comparar.aberto);
    }

    fn capturar_exportar(pasta: &Path, cheio: &mut Estado) {
        cheio.ia.aberto = false;
        cheio.selecionado = Some(0);
        cheio.abrir_exportacao();
        capturar(pasta, "exportar", cheio);
        cheio.exportacao.formato = 2;
        cheio.exportacao.manifesto = true;
        cheio.exportacao.pasta = Some(PathBuf::from(r"C:\Users\exemplo\Documents\laudos"));
        cheio.exportacao.resultado = Some(Ok(vec![Gerado {
            caminho: PathBuf::from(r"C:\Users\exemplo\Documents\laudos\laudo-contrato assinado-2026-12-29.pdf"),
            sha256: "9cd7cf199d804501d42bdac4121fab7239452011cc3d994be69cf5078218cad1".into(),
        }]));
        capturar_em(pasta, "exportado", (1120, 1100), cheio);
        capturar_em(pasta, "exportado-estreita", (480, 1300), cheio);
        cheio.exportacao.resultado = Some(Err("laudo.pdf não pôde ser gravado: acesso negado".into()));
        capturar(pasta, "exportar-falhou", cheio);
        cheio.fechar_paineis();
    }

    /// Todos os estados de "Conectar IA". As janelas altas mostram a rolagem inteira.
    fn capturar_conectar(pasta: &Path, cheio: &mut Estado) {
        let mut vazio = Estado::novo(Analise::nova(|| {}));
        vazio.ia.aberto = true;
        capturar(pasta, "conectar-carregando", &mut vazio);
        vazio.ia.quadro = Some(Quadro {
            clientes: vec![linha(Cliente::Codex, Situacao_::Disponivel, false), linha(Cliente::Cursor, Situacao_::NaoInstalado, false)],
            config_ilegivel: true,
            ..Quadro::default()
        });
        capturar(pasta, "conectar-vazio", &mut vazio);

        cheio.ia.aberto = true;
        cheio.ia.quadro = Some(quadro_cheio());
        cheio.ia.aviso = Some(Aviso {
            tom: Tom::Atencao,
            titulo: "Falta colar o trecho".into(),
            descricao: "O arquivo não foi alterado porque não é um JSON válido. Cole o trecho abaixo nele e reinicie o VS Code.".into(),
            trecho: Some(
                "{\n  \"servers\": {\n    \"vestigio\": {\n      \"command\": \"C:\\\\Apps\\\\vestigio.exe\"\n    }\n  }\n}".into(),
            ),
        });
        for (nome, largura, altura) in [("conectar", 1120, 1320), ("conectar-estreita", 480, 1900)] {
            capturar_em(pasta, nome, (largura, altura), cheio);
        }
        cheio.ia.aberto = false;
        capturar(pasta, "conectado-na-nuvem", cheio);
    }

    fn linha(cliente: Cliente, situacao: Situacao_, autorizado: bool) -> Linha {
        let arquivo = PathBuf::from(format!(r"C:\Users\exemplo\.{}\mcp.json", cliente.id()));
        Linha { cliente, situacao, arquivo, autorizado, pode_desconectar: autorizado, bloqueio: None }
    }

    fn quadro_cheio() -> Quadro {
        let erro = Situacao_::ComErro("A entrada aponta para outro executável. Conecte de novo.".into());
        let chamada = |arquivo: &str, resultado: &str| Entrada {
            hora: "2026-12-28 14:03:05".into(),
            cliente: "claude-code".into(),
            ferramenta: "analisar_arquivo".into(),
            arquivo: arquivo.into(),
            resultado: resultado.into(),
            caminho_sha256: None,
            vezes: 1,
        };
        Quadro {
            clientes: vec![
                linha(Cliente::ClaudeCode, Situacao_::Conectado, true),
                linha(Cliente::ClaudeDesktop, erro, true),
                linha(Cliente::Codex, Situacao_::Disponivel, false),
                Linha {
                    bloqueio: Some("60 pedidos recusados em 10 minutos (29/12/2026 10:20)".into()),
                    ..linha(Cliente::Cursor, Situacao_::Conectado, true)
                },
                linha(Cliente::GeminiCli, Situacao_::NaoInstalado, false),
                linha(Cliente::LmStudio, Situacao_::Conectado, true),
            ],
            pastas: vec![PathBuf::from(r"C:\Users\exemplo\Documents\provas_2026_segundo_semestre_versoes_entregues")],
            pasta_de_laudos: Some(PathBuf::from(r"C:\Users\exemplo\Documents\laudos")),
            registro: vec![
                chamada(r"C:\Users\exemplo\Documents\contratos\minuta.pdf", "permitido"),
                chamada(r"C:\Windows\win.ini", "recusado: o caminho não está em uma pasta permitida"),
            ],
            config_ilegivel: false,
            arquivo_preso: Some(PathBuf::from(r"C:\Users\exemplo\AppData\Roaming\Vestígio\bloqueios.json")),
        }
    }

    /// O pior caso de largura: nome e caminho longos sem espaços, e uma falha que os repete.
    fn capturar_estreitas(pasta: &Path, estado: &mut Estado) {
        let longo = format!("{}.pdf", "relatorio_financeiro_consolidado_".repeat(3));
        let exemplo = pasta.join(&longo);
        std::fs::write(&exemplo, b"%PDF-1.7\n").unwrap();
        let mut laudo = nucleo::analisar(&exemplo).unwrap();
        let motivo = format!("não foi possível ler {}", exemplo.display());
        laudo.falhas.push(nucleo::Falha::nova("Sistema", "não foi possível ler o arquivo").com_detalhe(motivo.clone()));
        let resultado = Resultado { json: laudo.para_json().unwrap(), laudo, salvo_em: None };
        estado.itens.push(Item::novo(exemplo.clone(), Situacao::Pronto(Box::new(resultado))));
        estado.itens.push(Item::novo(exemplo, Situacao::Falhou(motivo)));
        estado.aba = 0;
        for largura in [480, 600] {
            estado.selecionado = Some(estado.itens.len() - 2);
            capturar_em(pasta, &format!("laudo-{largura}"), (largura, 760), estado);
            estado.selecionado = Some(estado.itens.len() - 1);
            capturar_em(pasta, &format!("falha-{largura}"), (largura, 760), estado);
        }
    }

    fn capturar(pasta: &Path, nome: &str, estado: &mut Estado) {
        capturar_em(pasta, nome, (1120, 760), estado);
    }

    fn capturar_em(pasta: &Path, nome: &str, tamanho: (u16, u16), estado: &mut Estado) {
        for (sufixo, escuro) in [("claro", false), ("escuro", true)] {
            let destino = pasta.join(format!("{nome}-{sufixo}.png"));
            gravar_png(&destino, tamanho, escuro, |ui| principal(ui, estado)).unwrap();
            assert!(destino.metadata().unwrap().len() > 5_000, "{nome} saiu em branco");
        }
    }
}
