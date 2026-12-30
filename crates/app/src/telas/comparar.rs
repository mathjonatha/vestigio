//! A tela "Comparar": dois arquivos, o que é igual e o que difere.

use std::path::Path;

use design_system::dialogos::escolher_pasta;
use design_system::prelude::*;

use relatorio::{frase, ressalva, separar_partes};

use crate::estado::{Estado, Item, LinhaDeMetadado};
use crate::partes::meio;
use crate::servicos::comparar::Feita;

const NOMES: [&str; 2] = ["A", "B"];
/// Altura das linhas da lista de escolha.
const LINHA: f32 = 56.0;
/// Itens de cada relação mostrados na tela; o resto é contado.
const NA_TELA: usize = 40;

enum Pedido {
    Escolher(usize),
    Escolhido(usize, std::path::PathBuf),
    Adicionar,
    Cancelar,
    DeNovo,
    Trocar,
    Exportar,
}

pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    let mut pedido = None;
    if let Some(lado) = estado.comparar.escolhendo {
        escolha(ui, estado, lado, &mut pedido);
    } else {
        let voltou = Topo::novo("Comparar arquivos", "Os dois são lidos só para leitura, num processo isolado.").mostrar(ui, |ui| {
            let pronta = !estado.comparar.andando && matches!(estado.comparar.resultado, Some(Ok(_)));
            let exportando = estado.comparar.exportando;
            if pronta && Botao::novo("Exportar em PDF").icone(Icone::EXPORTAR).carregando(exportando).mostrar(ui) {
                pedido = Some(Pedido::Exportar);
            }
        });
        if voltou {
            estado.fechar_paineis();
        }
        Rolagem::nova("comparar").margem(Espaco::L).espaco(Espaco::L).mostrar(ui, |ui| {
            exportado(ui, estado);
            lados(ui, estado, &mut pedido);
            resultado(ui, estado, &mut pedido);
        });
    }
    match pedido {
        Some(Pedido::Escolher(lado)) => {
            estado.comparar.escolhendo = Some(lado);
            estado.comparar.busca.definir("");
        }
        Some(Pedido::Escolhido(lado, caminho)) => estado.escolher_lado(lado, caminho),
        Some(Pedido::Adicionar) => {
            let caminhos = design_system::dialogos::escolher_arquivos(ui, "Arquivo para comparar");
            estado.soltar_na_comparacao(caminhos);
        }
        Some(Pedido::Cancelar) => estado.parar_comparacao(),
        Some(Pedido::DeNovo) => estado.comparar_os_dois(),
        Some(Pedido::Trocar) => {
            estado.comparar.lados.swap(0, 1);
            estado.comparar_os_dois();
        }
        Some(Pedido::Exportar) => {
            if let Some(pasta) = escolher_pasta(ui, "Onde gravar a comparação") {
                estado.exportar_comparacao(pasta);
            }
        }
        None => {}
    }
}

/// Quantas letras cabem numa linha, mais ou menos.
fn letras(ui: &Ui) -> usize {
    ((ui.area().0 - 480.0) / 8.0).clamp(28.0, 100.0) as usize
}

fn nome_de(caminho: &Path) -> String {
    caminho.file_name().unwrap_or(caminho.as_os_str()).to_string_lossy().into_owned()
}

fn escolha(ui: &mut Ui, estado: &mut Estado, lado: usize, pedido: &mut Option<Pedido>) {
    let outro = estado.comparar.lados[1 - lado].clone();
    let largura = letras(ui);
    let titulo = match &outro {
        Some(outro) => format!("Comparar {} com…", meio(&nome_de(outro), 40)),
        None => format!("Escolha o arquivo {}", NOMES[lado]),
    };
    let voltou = Topo::novo(&titulo, "Clique num arquivo da lista ou solte um aqui.").mostrar(ui, |ui| {
        if Botao::novo("Escolher no computador").icone(Icone::PASTA_ABERTA).mostrar(ui) {
            *pedido = Some(Pedido::Adicionar);
        }
    });
    if voltou {
        // Quem só ia trocar um dos lados volta à comparação que já havia.
        match estado.comparar.lados.iter().all(Option::is_some) {
            true => estado.comparar.escolhendo = None,
            false => estado.fechar_paineis(),
        }
        return;
    }
    Caixa::coluna().preencher().margem(Espaco::L).espaco(Espaco::M).mostrar(ui, |ui| {
        let busca = estado.comparar.busca.texto().to_lowercase();
        let candidatos = estado.itens.iter().filter(|i| Some(&i.caminho) != outro.as_ref()).count();
        if candidatos == 0 {
            let apoio = "Escolha o outro arquivo no computador, ou solte-o nesta janela.";
            EstadoVazio::novo(Icone::COMPARAR, "Nenhum outro arquivo na lista", apoio).mostrar(ui);
            return;
        }
        Busca::nova("busca-comparar", "Buscar pelo nome").mostrar(ui, &mut estado.comparar.busca);
        let visiveis: Vec<&Item> = estado
            .itens
            .iter()
            .filter(|i| Some(&i.caminho) != outro.as_ref() && (busca.is_empty() || i.nome().to_lowercase().contains(&busca)))
            .collect();
        if visiveis.is_empty() {
            Texto::secundario("Nenhum arquivo com esse nome.").mostrar(ui);
            return;
        }
        ListaVirtual::nova("lista-comparar", visiveis.len(), LINHA).mostrar(ui, |ui, linha| {
            let item = visiveis[linha];
            ui.escopo(&linha.to_string(), |ui| {
                let pasta = item.caminho.parent().map(|p| p.display().to_string()).unwrap_or_default();
                if ItemLista::novo(&meio(&item.nome(), largura), &fim(&pasta, largura), Icone::ARQUIVO).mostrar(ui) {
                    *pedido = Some(Pedido::Escolhido(lado, item.caminho.clone()));
                }
            });
        });
    });
}

/// Onde o PDF da comparação ficou, ou por que não foi gravado.
fn exportado(ui: &mut Ui, estado: &Estado) {
    match &estado.comparar.exportado {
        Some(Ok(caminho)) => {
            let caminho = quebrar_palavras(&caminho.display().to_string(), 30).into_owned();
            Alerta::novo("PDF gravado", Tom::Sucesso).descricao(&caminho).mostrar(ui);
        }
        Some(Err(motivo)) => Alerta::novo("O PDF não foi gravado", Tom::Perigo).descricao(motivo).mostrar(ui),
        None => {}
    }
}

fn curto(texto: &str, maximo: usize) -> String {
    match texto.char_indices().nth(maximo) {
        Some((fim, _)) => format!("{}…", &texto[..fim]),
        None => texto.to_owned(),
    }
}

/// O fim do caminho, que é o que distingue um do outro.
fn fim(texto: &str, maximo: usize) -> String {
    let letras = texto.chars().count();
    match texto.char_indices().nth(letras.saturating_sub(maximo)) {
        Some((inicio, _)) if inicio > 0 => format!("…{}", &texto[inicio..]),
        _ => texto.to_owned(),
    }
}

/// A e B lado a lado, com "Inverter" entre eles; na janela estreita, um sobre o outro.
fn lados(ui: &mut Ui, estado: &Estado, pedido: &mut Option<Pedido>) {
    let estreita = ui.estreita();
    // A lateral, as margens e o botão do meio; o resto se divide pelos dois quadros.
    let colunas = if estreita {
        ((ui.area().0 - 120.0) / 9.0).clamp(18.0, 60.0) as usize
    } else {
        ((ui.area().0 - 560.0) / 15.0).clamp(20.0, 70.0) as usize
    };
    let linha = if estreita { Caixa::coluna() } else { Caixa::linha() };
    linha.largura(Medida::Preencher).espaco(Espaco::S).alinhar(Alinhar::Centro).mostrar(ui, |ui| {
        for lado in 0..2 {
            if lado == 1 && estado.comparar.lados.iter().all(Option::is_some) {
                Caixa::linha().mostrar(ui, |ui| {
                    if Botao::novo("Inverter").icone(Icone::TROCAR).dica("Trocar A por B").tamanho(Tamanho::Pequeno).mostrar(ui) {
                        *pedido = Some(Pedido::Trocar);
                    }
                });
            }
            ui.escopo(NOMES[lado], |ui| {
                Caixa::coluna().largura(Medida::Preencher).mostrar(ui, |ui| {
                    Cartao::novo().espaco(Espaco::Xxs).mostrar(ui, |ui| {
                        Texto::legenda(&format!("Arquivo {}", NOMES[lado])).mostrar(ui);
                        match &estado.comparar.lados[lado] {
                            Some(caminho) => {
                                Texto::rotulo(&meio(&nome_de(caminho), colunas)).uma_linha().mostrar(ui);
                                let pasta = caminho.parent().map(|p| p.display().to_string()).unwrap_or_default();
                                Texto::legenda(&fim(&pasta, colunas)).uma_linha().mostrar(ui);
                            }
                            None => Texto::secundario("Não escolhido").mostrar(ui),
                        }
                        Caixa::linha().mostrar(ui, |ui| {
                            if Botao::novo("Escolher outro").tamanho(Tamanho::Pequeno).mostrar(ui) {
                                *pedido = Some(Pedido::Escolher(lado));
                            }
                        });
                    });
                });
            });
        }
    });
}

fn resultado(ui: &mut Ui, estado: &mut Estado, pedido: &mut Option<Pedido>) {
    if estado.comparar.andando {
        Caixa::linha().espaco(Espaco::S).quebrar().mostrar(ui, |ui| {
            giro(ui);
            Texto::secundario("Lendo os dois arquivos...").uma_linha().mostrar(ui);
            if Botao::novo("Cancelar").tamanho(Tamanho::Pequeno).mostrar(ui) {
                *pedido = Some(Pedido::Cancelar);
            }
        });
        return;
    }
    let linhas = estado.linhas_de_metadados();
    let mudaram = estado.mudaram_desde_o_laudo();
    let painel = &mut estado.comparar;
    match &painel.resultado {
        None => {
            let prontos = painel.lados.iter().all(Option::is_some);
            if prontos && Botao::primario("Comparar").mostrar(ui) {
                *pedido = Some(Pedido::DeNovo);
            }
        }
        Some(Err(motivo)) => {
            let motivo = quebrar_palavras(motivo, 30).into_owned();
            Alerta::novo("Não foi possível comparar", Tom::Perigo).descricao(&motivo).mostrar(ui);
            if Botao::novo("Tentar de novo").tamanho(Tamanho::Pequeno).mostrar(ui) {
                *pedido = Some(Pedido::DeNovo);
            }
        }
        Some(Ok(feita)) => {
            let c = &feita.comparacao;
            let (diferencas, partes_diferentes) = separar_partes(&c.diferencas);
            let (iguais, partes_iguais) = separar_partes(&c.iguais);
            if !mudaram.is_empty() {
                let descricao = format!(
                    "Arquivo {}: o conteúdo mudou depois do laudo. A comparação é do que está no disco agora; os \
                     metadados são do laudo anterior. Use \"Analisar de novo\" no arquivo.",
                    mudaram.join(" e ")
                );
                Alerta::novo("Um arquivo mudou desde a análise", Tom::Atencao).descricao(&descricao).mostrar(ui);
            }
            resposta(ui, feita);
            // O que se lê vem antes dos nomes de dentro do arquivo.
            let sem_paginas = if partes_diferentes.is_empty() { "Nada a listar." } else { "Ver em \"Partes do arquivo\"." };
            lista(ui, "O que difere", Icone::ATENCAO, &diferencas, sem_paginas);
            textos(ui, feita, &painel.lados);
            imagens(ui, feita, &mut painel.texturas, &mut painel.divisor);
            metadados(ui, linhas, &mut painel.todos_os_metadados);
            lista(ui, "O que é igual", Icone::FATO, &iguais, "Nenhuma página igual.");
            if !c.incompleto.is_empty() {
                lista(ui, "O que não foi lido", Icone::ERRO, &c.incompleto, "");
            }
            partes(ui, &partes_diferentes, &partes_iguais, &mut painel.ver_partes);
        }
    }
}

/// A frase e os motivos.
fn resposta(ui: &mut Ui, feita: &Feita) {
    let c = &feita.comparacao;
    let mut descricao = c.motivos.join("\n");
    if let Some(ressalva) = ressalva(c.camada, c.relacao) {
        if !descricao.is_empty() {
            descricao.push('\n');
        }
        descricao.push_str(ressalva);
    }
    // Passando disto numa palavra, o quadro poria o texto fora dele.
    let descricao = quebrar_palavras(&descricao, 30).into_owned();
    Alerta::novo(frase(c.camada, c.relacao, !c.incompleto.is_empty()), Tom::Informacao).descricao(&descricao).mostrar(ui);
}

fn lista(ui: &mut Ui, titulo: &str, icone: Icone, itens: &[String], vazio: &str) {
    let largura = letras(ui);
    Secao::nova(titulo, icone).mostrar(ui, |ui| {
        if itens.is_empty() {
            Texto::secundario(vazio).mostrar(ui);
            return;
        }
        Texto::corpo(&quebrar_palavras(&marcadores(itens), largura)).selecionavel().mostrar(ui);
    });
}

fn marcadores(itens: &[String]) -> String {
    let mut texto: Vec<String> = itens.iter().take(NA_TELA).map(|i| format!("• {i}")).collect();
    if itens.len() > NA_TELA {
        texto.push(format!("... e mais {}.", itens.len() - NA_TELA));
    }
    texto.join("\n")
}

/// Os nomes de dentro do arquivo, recolhidos até o usuário pedir.
fn partes(ui: &mut Ui, diferentes: &[String], iguais: &[String], abertas: &mut bool) {
    if diferentes.is_empty() && iguais.is_empty() {
        return;
    }
    let largura = letras(ui);
    let titulo = format!("Partes do arquivo: {} diferentes, {} iguais", diferentes.len(), iguais.len());
    // O texto do título muda com a comparação; o id, não.
    Acordeao::novo(&format!("{titulo}##partes")).mostrar(ui, abertas, |ui| {
        Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::S).mostrar(ui, |ui| {
            for (titulo, itens) in [("Diferentes", diferentes), ("Iguais", iguais)] {
                if !itens.is_empty() {
                    Texto::rotulo(titulo).mostrar(ui);
                    Texto::corpo(&quebrar_palavras(&marcadores(itens), largura)).selecionavel().mostrar(ui);
                }
            }
        });
    });
}

fn imagens(ui: &mut Ui, feita: &Feita, texturas: &mut Vec<Textura>, divisor: &mut f32) {
    let [Some(a), Some(b)] = &feita.figuras else { return };
    if texturas.len() != 2 || !texturas.iter().all(|t| t.serve(ui)) {
        *texturas = [a, b]
            .iter()
            .filter_map(|f| match feita.comparacao.area {
                Some(area) => Textura::criar_com_contorno(ui, f.largura, f.altura, &f.rgba, area),
                None => Textura::criar(ui, f.largura, f.altura, &f.rgba),
            })
            .collect();
    }
    let [a, b] = texturas.as_slice() else { return };
    let cabe = (ui.area().0 - 60.0).clamp(160.0, 360.0);
    Secao::nova("As imagens", Icone::IMAGEM).mostrar(ui, |ui| {
        if feita.comparacao.area.is_some() {
            Texto::secundario("O contorno marca, nas duas, a área que difere.").mostrar(ui);
        }
        Caixa::linha().espaco(Espaco::M).quebrar().mostrar(ui, |ui| {
            for (textura, rotulo) in [(a, "A"), (b, "B")] {
                Caixa::coluna().espaco(Espaco::Xxs).mostrar(ui, |ui| {
                    Texto::rotulo(rotulo).mostrar(ui);
                    textura.mostrar(ui, cabe);
                });
            }
        });
        // O divisor corta a imagem para encher o quadro: só com a mesma proporção.
        if (a.proporcao() - b.proporcao()).abs() < 0.01 {
            Texto::legenda("Arraste o divisor para ver uma sobre a outra.").mostrar(ui);
            ComparadorImagens::novo("divisor", (a, "A"), (b, "B")).mostrar(ui, cabe, divisor);
        } else {
            Texto::legenda("As proporções são diferentes, por isso não são sobrepostas.").mostrar(ui);
        }
    });
}

fn textos(ui: &mut Ui, feita: &Feita, lados: &[Option<std::path::PathBuf>; 2]) {
    let [a, b] = &feita.textos;
    if a.trim().is_empty() && b.trim().is_empty() {
        return;
    }
    let titulo = |i: usize| format!("{} · {}", NOMES[i], lados[i].as_deref().map(nome_de).map(|n| meio(&n, 40)).unwrap_or_default());
    Secao::nova("O texto lido", Icone::DOCUMENTO).mostrar(ui, |ui| {
        if feita.texto_cortado {
            Texto::legenda("Texto longo: só o começo é comparado aqui na tela.").mostrar(ui);
        }
        ComparadorTexto::novo("textos", (&titulo(0), a), (&titulo(1), b)).mostrar(ui);
    });
}

fn metadados(ui: &mut Ui, linhas: Option<Vec<LinhaDeMetadado>>, todos: &mut bool) {
    Secao::nova("Metadados lado a lado", Icone::CODIGO).mostrar(ui, |ui| {
        let Some(linhas) = linhas else {
            Texto::secundario("Aparecem quando a análise dos dois terminar.").mostrar(ui);
            return;
        };
        let diferentes = linhas.iter().filter(|l| l.difere()).count();
        let visiveis: Vec<&LinhaDeMetadado> = linhas.iter().filter(|l| *todos || l.difere()).collect();
        if visiveis.is_empty() {
            Texto::secundario("Nenhum campo difere.").mostrar(ui);
        }
        let estreita = ui.estreita();
        // Um hash não tem espaços: a quebra tem de caber na coluna.
        let letras_do_valor = if estreita { 24 } else { ((ui.area().0 - 560.0) / 16.0).clamp(20.0, 60.0) as usize };
        let valor = |v: &str| curto(&quebrar_palavras(v, letras_do_valor), 600);
        if estreita {
            for (i, l) in visiveis.iter().enumerate() {
                ui.escopo(&i.to_string(), |ui| {
                    Caixa::coluna().largura(Medida::Preencher).espaco(Espaco::Xxs).mostrar(ui, |ui| {
                        Texto::rotulo(&quebrar_palavras(&l.campo, 30)).mostrar(ui);
                        Texto::corpo(&format!("A: {}", valor(&l.a))).selecionavel().mostrar(ui);
                        Texto::corpo(&format!("B: {}", valor(&l.b))).selecionavel().mostrar(ui);
                        separador(ui);
                    });
                });
            }
        } else if !visiveis.is_empty() {
            let colunas =
                [Coluna::nova("Campo", Medida::Pontos(180.0)), Coluna::nova("A", Medida::Preencher), Coluna::nova("B", Medida::Preencher)];
            Tabela::nova("metadados", &colunas).mostrar(ui, |t| {
                for l in &visiveis {
                    t.linha(|c| {
                        for texto in [quebrar_palavras(&l.campo, 22).into_owned(), valor(&l.a), valor(&l.b)] {
                            c.celula(|ui| Texto::corpo(&texto).mostrar(ui));
                        }
                    });
                }
            });
        }
        let rotulo = if *todos { format!("Ver só os {diferentes} que diferem") } else { format!("Ver todos os {}", linhas.len()) };
        Caixa::linha().mostrar(ui, |ui| {
            if Botao::ligacao(&rotulo).tamanho(Tamanho::Pequeno).mostrar(ui) {
                *todos = !*todos;
            }
        });
    });
}
