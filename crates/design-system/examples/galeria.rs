//! Todos os componentes do design system numa tela.
//!
//! `cargo galeria` abre a janela; `cargo galeria <pasta>` grava claro.png e escuro.png.

use std::path::Path;

use design_system::captura::gravar_png;
use design_system::janela::Janela;
use design_system::prelude::*;

struct Estado {
    aba: usize,
    segmento: usize,
    ligado: bool,
    busca: CampoTexto,
    dialogo: bool,
    imagens: Vec<Textura>,
    divisor: f32,
    acordeao: bool,
    todos: bool,
}

impl Estado {
    fn novo() -> Self {
        Self {
            aba: 0,
            segmento: 0,
            ligado: true,
            busca: CampoTexto::novo(64),
            dialogo: false,
            imagens: Vec::new(),
            divisor: 0.5,
            acordeao: true,
            todos: false,
        }
    }
}

fn main() -> std::io::Result<()> {
    if let Some(pasta) = std::env::args().nth(1) {
        for (nome, escuro) in [("claro.png", false), ("escuro.png", true)] {
            let mut estado = Estado::novo();
            gravar_png(&Path::new(&pasta).join(nome), (1000, 2700), escuro, |ui| tela(ui, &mut estado))?;
        }
        return Ok(());
    }
    if Janela::nova("Galeria do design system").abrir(|_| Estado::novo(), tela) {
        Ok(())
    } else {
        Err(std::io::Error::other("não foi possível abrir a janela"))
    }
}

fn tela(ui: &mut Ui, e: &mut Estado) {
    Caixa::coluna().preencher().mostrar(ui, |ui| {
        BarraTitulo::principal().marca(Icone::IMPRESSAO_DIGITAL, "Galeria").mostrar(ui, |ui| {
            espacador(ui);
            Botao::so_icone(Icone::BUSCA, "Buscar componente").tamanho(Tamanho::Pequeno).mostrar(ui);
        });
        Rolagem::nova("galeria").margem(Espaco::Xl).espaco(Espaco::Xl).mostrar(ui, |ui| {
            Topo::novo("Título da tela", "O alto que não rola, com a volta e as ações.").mostrar(ui, |ui| {
                Botao::novo("Exportar em PDF").icone(Icone::EXPORTAR).mostrar(ui);
            });
            Cabecalho::novo("Galeria", "Todos os componentes com versão em Rust.").mostrar(ui, |ui| {
                Botao::novo("Exportar laudo").icone(Icone::EXPORTAR).mostrar(ui);
                Botao::primario("Adicionar arquivos").icone(Icone::ADICIONAR).mostrar(ui);
            });
            Secao::nova("Texto", Icone::DOCUMENTO).mostrar(ui, |ui| {
                Texto::rotulo("Rótulo").mostrar(ui);
                Texto::corpo("Corpo: o SHA-256 é o mesmo antes e depois da análise.").mostrar(ui);
                Texto::secundario("Secundário: texto de apoio.").mostrar(ui);
                Texto::legenda("Legenda: lido do sistema de arquivos.").mostrar(ui);
                Texto::mono("9f86d081884c7d659a2feaa0c55ad015").mostrar(ui);
            });
            Secao::nova("Ações", Icone::ADICIONAR).mostrar(ui, |ui| acoes(ui, e));
            Secao::nova("Entrada", Icone::BUSCA).mostrar(ui, |ui| entrada(ui, e));
            Secao::nova("Retorno", Icone::INDICIO).mostrar(ui, retorno);
            Secao::nova("Linha do tempo e texto longo", Icone::DATA).mostrar(ui, |ui| {
                ItemLinhaDoTempo::novo("11/03/2026 09:30:00 (UTC-03:00)")
                    .descricao("O arquivo declara quando foi criado · indício fraco")
                    .icone(Icone::DOCUMENTO)
                    .mostrar(ui);
                ItemLinhaDoTempo::novo("Data contradita").icone(Icone::ATENCAO).tom(Tom::Atencao).ultimo(true).mostrar(ui);
                TextoLongo::novo("longo", &"Um parágrafo que só aparece inteiro quando se pede. ".repeat(12)).mostrar(ui, false);
            });
            Secao::nova("Navegação e dados", Icone::BYTES).mostrar(ui, |ui| dados(ui, e));
        });
        BarraEstado::mostrar(ui, |b| {
            b.texto("3 arquivos", Icone::ARQUIVO, Tom::Neutro);
            b.espacador();
            b.texto("Seus arquivos não saem daqui", Icone::LOCAL, Tom::Sucesso);
        });
    });
}

fn acoes(ui: &mut Ui, e: &mut Estado) {
    Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
        if Botao::perigo("Remover arquivo").icone(Icone::REMOVER).mostrar(ui) {
            e.dialogo = true;
        }
        Botao::discreto("Cancelar").mostrar(ui);
        Botao::novo("Pequeno").tamanho(Tamanho::Pequeno).mostrar(ui);
        Botao::novo("Analisando").carregando(true).mostrar(ui);
        Botao::novo("Indisponível").desabilitado(true).mostrar(ui);
        Botao::so_icone(Icone::ATUALIZAR, "Analisar de novo").mostrar(ui);
        botao_copiar(ui, "copiar", "texto copiado");
        if Botao::novo("Enviar aviso").mostrar(ui) {
            Aviso::novo("Análise concluída", Tom::Sucesso).descricao("contrato.pdf").enviar(ui);
        }
    });
    Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
        BotaoDividido::novo("Adicionar arquivo", Icone::ADICIONAR, &[("Adicionar pasta", Icone::PASTA)]).mostrar(ui);
        ui.escopo("secundario", |ui| {
            BotaoDividido::novo("Adicionar arquivo", Icone::ADICIONAR, &[("Adicionar pasta", Icone::PASTA)]).secundario(true).mostrar(ui)
        });
        Menu::novo("Ir para").icone(Icone::IR).mostrar(ui, |m| {
            m.item("Resumo", Icone::DOCUMENTO);
        });
        Menu::so_icone(Icone::MAIS, "Mais ações").mostrar(ui, |m| {
            m.item("Analisar de novo", Icone::ATUALIZAR);
            m.separador();
            m.perigo("Remover da lista", Icone::REMOVER);
        });
        Botao::ligacao("Mostrar tudo").mostrar(ui);
        teclas(ui, "Ctrl O");
    });
    Dialogo::novo("Remover arquivo da lista?", "O arquivo no disco não é apagado.").mostrar(ui, &mut e.dialogo, |ui| {
        let cancelar = Botao::novo("Cancelar").mostrar(ui);
        Botao::perigo("Remover da lista").mostrar(ui) || cancelar
    });
}

fn entrada(ui: &mut Ui, e: &mut Estado) {
    AreaArquivos::nova("area", "Solte arquivos aqui", "ou clique para escolher").mostrar(ui);
    Busca::nova("busca", "Buscar por nome ou hash").mostrar(ui, &mut e.busca);
    Caixa::linha().espaco(Espaco::L).mostrar(ui, |ui| {
        Segmentado::novo("segmento", &["Todos", "Fatos", "Indícios"]).mostrar(ui, &mut e.segmento);
        Alternador::novo("Mostrar indícios").mostrar(ui, &mut e.ligado);
        CaixaMarcar::nova("Todos os 3").parcial(true).mostrar(ui, &mut e.todos);
    });
    Cartao::novo().mostrar(ui, |ui| {
        LinhaAjuste::nova("Tema", "Claro, escuro ou o mesmo do Windows.").mostrar(ui, |ui| {
            Botao::novo("Trocar tema").tamanho(Tamanho::Pequeno).mostrar(ui);
        });
    });
}

fn retorno(ui: &mut Ui) {
    esqueleto(ui, |ui| {
        linha_do_esqueleto(ui, 0.3);
        linha_do_esqueleto(ui, 0.8);
    });
    Alerta::novo("A extensão não combina com o conteúdo", Tom::Atencao).descricao("O arquivo é um PDF com extensão .jpg.").mostrar(ui);
    Caixa::linha().espaco(Espaco::Xs).mostrar(ui, |ui| {
        Selo::novo("Fato", Tom::Sucesso).icone(Icone::FATO).mostrar(ui);
        Selo::novo("Indício", Tom::Atencao).icone(Icone::INDICIO).mostrar(ui);
        Selo::novo("Erro", Tom::Perigo).mostrar(ui);
        Selo::novo("Neutro", Tom::Neutro).mostrar(ui);
        giro(ui);
    });
    SeloAnimado::novo(None, 0.6).mostrar(ui, 280.0);
    Texto::secundario("Texto no meio, sozinho na tela.").centrado().mostrar(ui);
    Progresso::novo(0.6).rotulo("Calculando hashes").mostrar(ui);
    EstadoVazio::novo(Icone::PASTA_ABERTA, "Nenhum arquivo ainda", "Os laudos aparecem aqui.").acao("Adicionar arquivos").mostrar(ui);
}

fn dados(ui: &mut Ui, e: &mut Estado) {
    Abas::novas("abas", &["Laudo", "Bytes", "JSON"]).mostrar(ui, &mut e.aba);
    ItemLista::novo("Vazamento da ata", "3 arquivos · criado em 29/12/2026", Icone::CASO).fim(Some("aberto")).selecionado(true).mostrar(ui);
    Acordeao::novo("Partes do arquivo").mostrar(ui, &mut e.acordeao, |ui| Texto::corpo("word/styles.xml").mostrar(ui));
    let partes = [("Navegação e dados".to_owned(), "dados".to_owned()), ("Fim".to_owned(), "fim".to_owned())];
    marco_do_sumario(ui, "dados");
    Sumario::novo("galeria", &partes).mostrar(ui);
    Tabela::nova("tabela", &[Coluna::nova("Campo", Medida::Pontos(180.0)), Coluna::nova("Valor", Medida::Preencher)]).mostrar(ui, |t| {
        t.linha(|l| {
            l.texto("Tipo real");
            l.texto("application/pdf");
        });
        t.linha(|l| {
            l.texto("Certeza");
            l.celula(|ui| Selo::novo("Fato", Tom::Sucesso).mostrar(ui));
        });
    });
    VisorJson::novo("json", r#"{"arquivo":"contrato.pdf","bytes":1024}"#).mostrar(ui);
    VisorHex::novo("hex", b"%PDF-1.7 arquivo de exemplo para a galeria", 110.0).mostrar(ui);
    ComparadorTexto::novo("diff", ("Antes", "uma linha\nvalor: 40\nfim\n"), ("Depois", "uma linha\nvalor: 42\nfim\n")).mostrar(ui);
    let pontos: Vec<_> = (0..60)
        .map(|i| {
            let (x, y) = ((i * 37 % 100) as f32 - 50.0, (i * 23 % 40) as f32 - 20.0);
            PontoDoMapa { x, y, raio: 1.5 + (i % 4) as f32, nome: (i % 9 == 0).then_some("Cidade") }
        })
        .collect();
    Mapa::novo("mapa", &pontos, (100.0, 40.0)).marca(3.0, 2.0).escala(20.0, "20 km").mostrar(ui, 220.0);
    if e.imagens.first().is_none_or(|t| !t.serve(ui)) {
        e.imagens = [40u8, 220]
            .iter()
            .filter_map(|&cor| {
                let pontos: Vec<u8> = (0..160u32 * 90).flat_map(|i| [(i % 160) as u8, cor, 160, 255]).collect();
                Textura::criar(ui, 160, 90, &pontos)
            })
            .collect();
    }
    if let [a, b] = e.imagens.as_slice() {
        ComparadorImagens::novo("imagens", (a, "Antes"), (b, "Depois")).mostrar(ui, 320.0, &mut e.divisor);
    }
    Caixa::linha().espaco(Espaco::M).alinhar(Alinhar::Inicio).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Pontos(240.0)).mostrar(ui, |ui| {
            secao_lateral(ui, "Arquivos");
            ItemLateral::novo("contrato.pdf", Icone::DOCUMENTO).selecionado(true).mostrar(ui);
            ItemLateral::novo("foto.jpg", Icone::IMAGEM).marca(Some("2")).mostrar(ui);
        });
        Cartao::novo().mostrar(ui, |ui| Texto::corpo("Cartão: um grupo que precisa de limite real.").mostrar(ui));
    });
}
