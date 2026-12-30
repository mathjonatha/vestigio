//! A tela "Configurações".

use atualizacao::Novidade;
use design_system::dialogos::{abrir_documento, escolher_arquivos};
use design_system::prelude::*;

use crate::estado::Estado;
use crate::painel_ajustes::TEMAS;
use crate::servicos::historico::Busca;

/// O que cada atalho faz, na ordem de quem está começando.
const ATALHOS: [(&str, &str); 8] = [
    ("Adicionar arquivos", "Ctrl O"),
    ("Exportar o laudo", "Ctrl E"),
    ("Comparar o arquivo aberto", "Ctrl D"),
    ("Arquivo anterior e seguinte na lista", "Up Down"),
    ("Passar ao próximo botão ou campo", "Tab"),
    ("Passar ao anterior", "Shift Tab"),
    ("Acionar o botão ou enviar o campo", "Enter"),
    ("Voltar aos arquivos", "Esc"),
];

pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    let voltou = Topo::novo("Configurações", "Guardadas neste computador.").mostrar(ui, |_| {});
    let mut conectar = false;
    Rolagem::nova("ajustes").margem(Espaco::L).mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Preencher).largura_maxima(LARGURA_DE_LEITURA).espaco(Espaco::Xl).mostrar(ui, |ui| {
            if let Some(erro) = &estado.ajustes.erro {
                Alerta::novo("A preferência não foi aceita ou guardada", Tom::Perigo).descricao(erro).mostrar(ui);
            }
            Secao::nova("Aparência", Icone::APARENCIA).mostrar(ui, |ui| Cartao::novo().mostrar(ui, |ui| aparencia(ui, estado)));
            Secao::nova("Análise", Icone::BUSCA).mostrar(ui, |ui| Cartao::novo().mostrar(ui, |ui| exiftool(ui, estado)));
            Secao::nova("Programas de IA", Icone::CONECTAR).mostrar(ui, |ui| {
                Cartao::novo().mostrar(ui, |ui| {
                    let apoio = "Quem pode pedir laudos, de quais pastas, e o registro das chamadas.";
                    LinhaAjuste::nova("Acesso das IAs", apoio)
                        .mostrar(ui, |ui| conectar = Botao::novo("Abrir Conectar IA").tamanho(Tamanho::Pequeno).mostrar(ui));
                });
            });
            Secao::nova("Atualização", Icone::ATUALIZAR).mostrar(ui, |ui| Cartao::novo().mostrar(ui, |ui| atualizacoes(ui, estado)));
            Secao::nova("Teclado", Icone::TECLADO).mostrar(ui, |ui| {
                Cartao::novo().espaco(Espaco::S).mostrar(ui, |ui| {
                    for (nome, atalho) in ATALHOS {
                        Caixa::linha().largura(Medida::Preencher).mostrar(ui, |ui| {
                            Texto::corpo(nome).mostrar(ui);
                            teclas(ui, atalho);
                        });
                    }
                });
            });
        });
    });
    if conectar {
        estado.abrir_ia();
    } else if voltou {
        estado.fechar_paineis();
    }
}

fn atualizacoes(ui: &mut Ui, estado: &mut Estado) {
    let painel = &estado.atualizacao;
    let pronta = painel.pronta().is_some();
    let situacao = match &painel.situacao {
        Some(Novidade::Baixando { versao, porcento }) => format!("Baixando a versão {versao}: {porcento}%."),
        _ if painel.andando => "Procurando versão nova...".to_owned(),
        Some(Novidade::EmDia) => "Você está com a versão mais nova.".to_owned(),
        Some(Novidade::Falhou(motivo)) => format!("Não deu para atualizar: {motivo}."),
        Some(Novidade::Pronta { versao, novidades }) => {
            let itens: String = novidades.iter().map(|n| format!("\n• {n}")).collect();
            format!("A versão {versao} já está instalada e vale quando você abrir o app de novo.{itens}")
        }
        None => String::new(),
    };
    let andando = painel.andando;
    LinhaAjuste::nova(&format!("{} {}", crate::NOME, atualizacao::VERSAO), &situacao).mostrar(ui, |ui| {
        if pronta {
            if Botao::primario("Reiniciar agora").icone(Icone::ATUALIZAR).tamanho(Tamanho::Pequeno).mostrar(ui) {
                estado.pedir_reinicio();
            }
        } else if Botao::novo("Procurar versão nova").tamanho(Tamanho::Pequeno).carregando(andando).mostrar(ui) {
            estado.atualizacao.procurar_agora();
        }
    });
    separador(ui);
    let mut ligada = !estado.ajustes.ajustes.nao_atualizar;
    let sobre = "É a única vez que o app usa a internet: ele pergunta ao GitHub se há versão nova. Seus arquivos e laudos não vão junto.";
    if Alternador::novo("Atualizar sozinho").descricao(sobre).mostrar(ui, &mut ligada) {
        estado.ajustes.atualizar_sozinho(ligada);
        estado.atualizacao.definir(!ligada);
    }
    separador(ui);
    LinhaAjuste::nova("Projeto no GitHub", "O código, os exemplos e as versões anteriores.").mostrar(ui, |ui| {
        if Botao::novo("Abrir a página").tamanho(Tamanho::Pequeno).mostrar(ui) {
            abrir_documento(atualizacao::PAGINA);
        }
    });
}

/// Reiniciar perde os laudos que não estão num caso.
pub fn confirmar_reinicio(ui: &mut Ui, estado: &mut Estado) {
    if !estado.atualizacao.confirmar {
        return;
    }
    let (mut aberto, mut confirmou) = (true, false);
    let descricao = "Os laudos da lista não estão guardados num caso e vão sumir. Para mantê-los, crie um caso antes, em \"Casos\". Se \
                     preferir, só feche o app quando terminar: a versão nova já vai estar lá.";
    Dialogo::novo("Reiniciar agora?", descricao).mostrar(ui, &mut aberto, |ui| {
        let cancelou = Botao::novo("Agora não").mostrar(ui);
        confirmou = Botao::primario("Reiniciar").mostrar(ui);
        cancelou || confirmou
    });
    if confirmou {
        estado.atualizacao.reiniciar();
    }
    estado.atualizacao.confirmar = aberto && !confirmou;
}

fn aparencia(ui: &mut Ui, estado: &mut Estado) {
    LinhaAjuste::nova("Tema", "Claro, escuro ou o mesmo do Windows.").mostrar(ui, |ui| {
        let nomes = TEMAS.map(|(nome, ..)| nome);
        let mut escolhido = estado.ajustes.tema();
        if Segmentado::novo("tema", &nomes).mostrar(ui, &mut escolhido) {
            estado.ajustes.escolher_tema(escolhido);
        }
    });
}

fn exiftool(ui: &mut Ui, estado: &mut Estado) {
    let sobre = "Lê os metadados de foto, vídeo e áudio. Já vem no app: escolha outro só se precisar de uma versão diferente.";
    LinhaAjuste::nova("ExifTool", sobre).mostrar(ui, |ui| {
        if estado.ajustes.ajustes.exiftool.is_some() && Botao::novo("Usar o do app").tamanho(Tamanho::Pequeno).mostrar(ui) {
            estado.ajustes.escolher_exiftool(None);
        }
        if Botao::novo("Escolher outro").tamanho(Tamanho::Pequeno).mostrar(ui)
            && let Some(caminho) = escolher_arquivos(ui, "Aponte o ExifTool.exe").into_iter().next()
        {
            estado.ajustes.escolher_exiftool(Some(caminho.into()));
        }
    });
    let atual = match &estado.ajustes.ajustes.exiftool {
        Some(caminho) => format!("Em uso: {}", caminho.display()),
        None => format!("Em uso: o que vem no app, versão {}", isolamento::VERSAO_DO_EXIFTOOL),
    };
    let letras = if ui.estreita() { 40 } else { 80 };
    Texto::legenda(&quebrar_palavras(&atual, letras)).selecionavel().mostrar(ui);
}

/// O aviso do que vai ser lido, antes de ler.
pub fn confirmar_historico(ui: &mut Ui, estado: &mut Estado) {
    let Some((busca, _)) = estado.historico_a_confirmar else { return };
    let (titulo, descricao, acao) = match busca {
        Busca::Navegadores => (
            "Procurar no histórico dos navegadores?",
            "O app vai ler uma cópia do histórico de downloads do Chrome, Edge, Brave, Opera e Firefox deste usuário e pôr \
             no laudo o que for sobre este arquivo. Nada sai do computador, e a IA não vê.",
            "Ler o histórico",
        ),
        Busca::EsteComputador => (
            "Procurar neste computador?",
            "O app vai ler os atalhos de \"Recentes\" e as listas de atalhos deste usuário, os registros da Lixeira dos \
             discos deste computador e o registro de impressão do Windows. No laudo entra só o que for sobre este \
             arquivo. Nada é alterado, nada sai do computador, e a IA não vê.",
            "Procurar",
        ),
    };
    let (mut aberto, mut confirmou) = (true, false);
    Dialogo::novo(titulo, descricao).mostrar(ui, &mut aberto, |ui| {
        let cancelou = Botao::novo("Cancelar").mostrar(ui);
        confirmou = Botao::primario(acao).mostrar(ui);
        cancelou || confirmou
    });
    if confirmou {
        estado.procurar_no_historico();
    } else if !aberto {
        estado.historico_a_confirmar = None;
    }
}
