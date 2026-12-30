//! Uma tela ou região por arquivo. Aqui só há montagem: nada de disco, thread ou cálculo.

mod acoes;
mod ajustes;
mod arquivo;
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

#[cfg(test)]
use crate::estado::Situacao;
use crate::estado::{Estado, Tela};

pub fn principal(ui: &mut Ui, estado: &mut Estado) {
    // Fora da tela inicial não há área de soltar: a janela inteira aceita arquivos.
    if !estado.itens.is_empty() || estado.tela() != Tela::Arquivos {
        let soltos = ui.arquivos_soltos();
        if estado.comparar.aberto && !soltos.is_empty() {
            estado.soltar_na_comparacao(soltos);
        } else {
            estado.adicionar(soltos);
        }
    }
    Caixa::coluna().preencher().mostrar(ui, |ui| {
        ui.escopo("barra", |ui| barra::mostrar(ui, estado));
        janela(ui, estado);
        barra_estado(ui, estado);
    });
    ui.escopo("gaveta", |ui| lateral::gaveta(ui, estado));
    casos::confirmar(ui, estado);
    laudo::confirmar_mapa(ui, &mut estado.vista);
    ajustes::confirmar_historico(ui, estado);
    ajustes::confirmar_reinicio(ui, estado);
    atalhos(ui, estado);
}

/// A lateral, se houver, e ao lado dela o conteúdo.
fn janela(ui: &mut Ui, estado: &mut Estado) {
    Caixa::linha().preencher().alinhar(Alinhar::Esticar).mostrar(ui, |ui| {
        let com_lateral = lateral::fixa(ui, estado);
        if com_lateral {
            // Um botão é conhecido pelo texto: sem os escopos, o "Adicionar pasta" daqui e o de
            // "Conectar IA" seriam o mesmo, e o clique num acionaria o outro.
            ui.escopo("lateral", |ui| lateral::mostrar(ui, estado));
            separador(ui);
        }
        // O conteúdo nunca pede mais que o resto da janela, ou os botões dela sairiam da tela.
        let ocupado = if com_lateral { lateral::LARGURA + 1.0 } else { 0.0 };
        Caixa::coluna().preencher().largura_maxima(ui.area().0 - ocupado).mostrar(ui, |ui| match estado.tela() {
            Tela::Ajustes => ui.escopo("ajustes", |ui| ajustes::mostrar(ui, estado)),
            Tela::Comparar => ui.escopo("comparar", |ui| comparar::mostrar(ui, estado)),
            Tela::Casos => ui.escopo("casos", |ui| casos::mostrar(ui, estado)),
            Tela::Exportar => ui.escopo("exportar", |ui| exportar::mostrar(ui, estado)),
            Tela::ConectarIa => ui.escopo("conectar", |ui| conectar::mostrar(ui, estado)),
            Tela::Arquivos if estado.itens.is_empty() => inicio::mostrar(ui, estado),
            Tela::Arquivos => arquivo::mostrar(ui, estado),
        });
    });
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
    // Com a lista escondida, as setas ainda passam de um arquivo a outro.
    if estado.tela() == Tela::Arquivos && !lateral::fixa(ui, estado) && !estado.gaveta && !estado.itens.is_empty() {
        match ui.seta_vertical() {
            0 => {}
            passo => estado.mover_selecao(passo),
        }
    }
    match ui.atalho() {
        Some(Atalho::Abrir) => procurar_arquivo(ui, estado),
        Some(atalho) => aplicar_atalho(estado, atalho),
        None => {}
    }
}

/// O que cada atalho faz; o de abrir arquivo precisa da janela e fica em [`atalhos`].
fn aplicar_atalho(estado: &mut Estado, atalho: Atalho) {
    // Com uma pergunta aberta, o teclado é dela.
    if estado.casos.confirmar.is_some()
        || estado.historico_a_confirmar.is_some()
        || estado.atualizacao.confirmar
        || estado.vista.mapa_na_internet.is_some()
    {
        return;
    }
    // Na gaveta, Esc fecha só ela.
    if estado.gaveta && atalho == Atalho::Voltar {
        estado.gaveta = false;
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

    use design_system::captura::{Tecla, clicar_e_gravar, gravar_png, medir_quadros, soltar_arquivos, teclar};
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
        let pasta = pasta_de_capturas();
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
        capturar_em(&pasta, "baixa", (1120, 480), &mut cheio);
        cheio.gaveta = true;
        capturar_em(&pasta, "gaveta", (480, 760), &mut cheio);
        cheio.gaveta = false;
        capturar_estreitas(&pasta, &mut cheio);
        capturar_conectar(&pasta, &mut cheio);
        capturar_exportar(&pasta, &mut cheio);
    }

    // Um teste por grupo de telas: rodam ao mesmo tempo.

    #[test]
    fn desenha_laudo_cheio() {
        capturar_laudo_cheio(&pasta_de_capturas());
    }

    #[test]
    fn desenha_camera() {
        capturar_camera(&pasta_de_capturas());
    }

    #[test]
    fn desenha_casos() {
        capturar_casos(&pasta_de_capturas());
    }

    #[test]
    fn desenha_bytes() {
        capturar_bytes(&pasta_de_capturas());
    }

    #[test]
    fn desenha_comparar() {
        capturar_comparar(&pasta_de_capturas());
    }

    #[test]
    fn desenha_lista_grande() {
        capturar_lista_grande(&pasta_de_capturas());
    }

    #[test]
    fn desenha_ajustes() {
        capturar_ajustes(&pasta_de_capturas());
    }

    fn pasta_de_capturas() -> PathBuf {
        let pasta = std::env::temp_dir().join("vestigio-capturas");
        std::fs::create_dir_all(&pasta).unwrap();
        pasta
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

    /// Uma foto com ajustes e GPS, nas três aproximações do mapa, e a pergunta antes do site.
    fn capturar_camera(pasta: &Path) {
        let exemplo = pasta.join("foto da fachada.jpg");
        std::fs::write(&exemplo, b"\xFF\xD8\xFF\xD9").unwrap();
        let mut laudo = nucleo::analisar(&exemplo).unwrap();
        (laudo.falhas, laudo.alertas) = Default::default();
        let dado = |(campo, valor): (&'static str, &str)| nucleo::Dado {
            campo: campo.into(),
            valor: nucleo::Valor::Texto(valor.into()),
            fonte: "Exemplo do teste".into(),
            certeza: nucleo::Certeza::Indicio,
            liberado: false,
        };
        let campos = [
            ("Fabricante da câmera", "Fabricante Exemplo"),
            ("Câmera", "Modelo X100"),
            ("Lente", "Modelo X100 back triple camera 6.86mm f/1.78"),
            ("Abertura", "f/1.8"),
            ("Tempo de exposição", "1/120 s"),
            ("ISO", "100"),
            ("Distância focal", "6,9 mm"),
            ("Flash", "não disparou, no automático"),
            (nucleo::LOCALIZACAO, "-22.970700, -43.182300"),
            ("Altitude (GPS)", "12 m acima do nível do mar"),
            ("Direção da câmera", "245° (sudoeste)"),
        ];
        let grupo = Some("ExifTool".to_owned());
        laudo.secoes.retain(|s| s.tipo != nucleo::TipoSecao::Metadados);
        laudo.secoes.push(nucleo::Secao { tipo: nucleo::TipoSecao::Metadados, grupo, dados: campos.map(dado).into() });
        let resultado = Resultado { json: String::new(), laudo, salvo_em: None };
        let mut estado = Estado::novo(Analise::nova(|| {}));
        let prefixo = exemplo.display().to_string();
        estado.itens = vec![Item::novo(exemplo, Situacao::Pronto(Box::new(resultado)))];
        estado.selecionado = Some(0);
        for (nivel, nome) in ["arredores", "regiao", "mundo"].into_iter().enumerate() {
            estado.vista.mapa.nivel = nivel;
            estado.vista.revelar.pedir(format!("{prefixo}#camera"));
            capturar_em(pasta, &format!("camera-{nome}"), (1280, 820), &mut estado);
            capturar_em(pasta, &format!("camera-{nome}-estreita"), (480, 1500), &mut estado);
        }
        estado.vista.mapa_na_internet = lugares::Posicao::nova(-22.9707, -43.1823);
        capturar(pasta, "camera-confirmar", &mut estado);
        capturar_em(pasta, "camera-confirmar-estreita", (480, 760), &mut estado);
        // Esc desiste, e nada é aberto.
        teclar((1120, 760), &[Tecla::Escape], |ui| principal(ui, &mut estado)).unwrap();
        assert_eq!(estado.vista.mapa_na_internet, None);
    }

    /// O botão da navegação não sai da ponta: o mesmo clique esconde e mostra.
    #[test]
    fn o_botao_da_navegacao_fica_no_lugar() {
        let mut estado = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise no teste".into())));
        let destino = pasta_de_capturas().join("clique-navegacao.png");
        for aberta in [false, true, false] {
            clicar_e_gravar(&destino, (1280, 820), false, &[(23.0, 20.0)], |ui| principal(ui, &mut estado)).unwrap();
            assert_eq!(estado.lateral_aberta, aberta);
        }
    }

    /// As imagens do README, com os arquivos de `exemplos/` copiados para a pasta pública:
    /// `cargo test -p app imagens_do_readme -- --ignored`. Saem em `vestigio-capturas`.
    #[test]
    #[ignore = "só para refazer as imagens do README"]
    fn imagens_do_readme() {
        const NOMES: [&str; 9] = [
            "proposta-com-tarja.pdf",
            "contrato-alterado.pdf",
            "foto-com-tarja.jpg",
            "foto-original.jpg",
            "foto-com-local.jpg",
            "email-com-anexo.eml",
            "ata-com-texto-apagado.docx",
            "relatorio-original.docx",
            "relatorio-modificado.docx",
        ];
        let (pasta, exemplos) = (pasta_de_capturas(), Path::new(r"C:\Users\Public\Documents\Exemplos"));
        let mut estado = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise".into())));
        estado.ligar_comparacao(std::sync::Arc::new(|c: &Path, _: &isolamento::Cancelamento| {
            let ficha = nucleo::extrair_impressao(c).map_err(|e| e.to_string())?;
            Ok((ficha, nucleo::figura_do_arquivo(c, 360).ok()))
        }));
        for nome in NOMES {
            let caminho = exemplos.join(nome);
            let laudo = nucleo::analisar(&caminho).unwrap();
            assert!(laudo.falhas.is_empty(), "{nome}: {:?}", laudo.falhas);
            let resultado = Resultado { json: String::new(), laudo, salvo_em: None };
            estado.itens.push(Item::novo(caminho, Situacao::Pronto(Box::new(resultado))));
        }
        let gravar = |estado: &mut Estado, nome: &str| {
            // Mais alta, para o mapa caber.
            let altura = if nome == "local" { 1010 } else { 800 };
            gravar_png(&pasta.join(format!("readme-{nome}.png")), (1200, altura), false, |ui| principal(ui, estado)).unwrap();
        };
        for (indice, nome, ancora) in [(0, "laudo", ""), (2, "foto", ""), (4, "local", "#camera"), (5, "email", "")] {
            estado.selecionado = Some(indice);
            let caminho = estado.itens[indice].caminho.clone();
            if nome == "foto" {
                let (foto, miniatura) = nucleo::foto_e_miniatura(&caminho, 480).unwrap();
                estado.vista.figuras = Figuras::com(caminho.clone(), [foto, miniatura]);
            }
            if !ancora.is_empty() {
                estado.vista.revelar.pedir(format!("{}{ancora}", caminho.display()));
            }
            gravar(&mut estado, nome);
        }
        estado.abrir_comparacao();
        estado.comparar.lados = [Some(estado.itens[7].caminho.clone()), None];
        let outro = estado.itens[8].caminho.clone();
        estado.escolher_lado(1, outro);
        while estado.comparar.andando {
            std::thread::sleep(std::time::Duration::from_millis(10));
            estado.receber();
        }
        gravar(&mut estado, "comparar");
    }

    /// O caminho de quem usa o mouse: sumário, menus, um destino da lateral e "Voltar".
    #[test]
    fn os_cliques_levam_aonde_dizem() {
        const TAMANHO: (u16, u16) = (1280, 820);
        let pasta = pasta_de_capturas();
        let mut estado = laudo_cheio(&pasta);
        let clicar = |estado: &mut Estado, nome: &str, pontos: &[(f32, f32)]| {
            let destino = pasta.join(format!("clique-{nome}.png"));
            clicar_e_gravar(&destino, TAMANHO, false, pontos, |ui| principal(ui, estado)).unwrap();
        };
        clicar(&mut estado, "sumario", &[(1135.0, 397.0)]);
        clicar(&mut estado, "mais", &[(1238.0, 73.0)]);
        clicar(&mut estado, "filtrar", &[(230.0, 335.0)]);
        clicar(&mut estado, "adicionar", &[(185.0, 70.0)]);
        clicar(&mut estado, "exportar", &[(74.0, 212.0)]);
        assert_eq!(estado.tela(), Tela::Exportar);
        clicar(&mut estado, "voltar", &[(322.0, 71.0)]);
        assert_eq!(estado.tela(), Tela::Arquivos);
        clicar(&mut estado, "ajustes", &[(1118.0, 20.0)]);
        assert_eq!(estado.tela(), Tela::Ajustes);
    }

    /// Na gaveta, Esc fecha só ela; escolher um destino também a fecha.
    #[test]
    fn a_gaveta_fecha_antes_da_tela() {
        let mut estado = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise no teste".into())));
        for tela in [Tela::Comparar, Tela::Casos, Tela::Exportar, Tela::ConectarIa, Tela::Ajustes, Tela::Arquivos] {
            estado.gaveta = true;
            estado.ir_para(tela);
            assert_eq!((estado.tela(), estado.gaveta), (tela, false));
        }
        estado.abrir_ajustes();
        estado.gaveta = true;
        teclar((480, 760), &[Tecla::Escape], |ui| principal(ui, &mut estado)).unwrap();
        assert_eq!((estado.tela(), estado.gaveta), (Tela::Ajustes, false));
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

        // Com a navegação escondida: o botão dela, as configurações e, já no conteúdo, "Voltar".
        estado.lateral_aberta = false;
        estado.abrir_ajustes();
        apertar(&mut estado, &[Tecla::Tab, Tecla::Tab, Tecla::Tab, Tecla::Enter]);
        assert!(!estado.ajustes.aberto && !estado.lateral_aberta, "Tab e Enter no Voltar");
        estado.lateral_aberta = true;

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
        // Outro teste pode estar lendo o mesmo arquivo.
        static GRAVADO: std::sync::Once = std::sync::Once::new();
        GRAVADO.call_once(|| std::fs::write(&exemplo, pdf).unwrap());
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
        estado.vista.figuras = Figuras::com(estado.itens[0].caminho.clone(), [pontos(300, 200, 40), pontos(160, 120, 200)]);
        capturar_em(pasta, "com-sumario", (1280, 820), &mut estado);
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
