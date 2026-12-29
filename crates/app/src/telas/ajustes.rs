//! A tela "Configurações".

use atualizacao::Novidade;
use design_system::dialogos::{abrir_documento, escolher_arquivos};
use design_system::prelude::*;

use crate::estado::Estado;
use crate::painel_ajustes::TEMAS;
use crate::servicos::historico::Busca;

pub fn mostrar(ui: &mut Ui, estado: &mut Estado) {
    let mut conectar = false;
    Rolagem::nova("ajustes").margem(Espaco::L).espaco(Espaco::L).mostrar(ui, |ui| {
        Cabecalho::novo("Configurações", "Guardadas neste computador.").sem_acoes(ui);
        if let Some(erro) = &estado.ajustes.erro {
            Alerta::novo("A preferência não foi aceita ou guardada", Tom::Perigo).descricao(erro).mostrar(ui);
        }
        atualizacoes(ui, estado);
        aparencia(ui, estado);
        exiftool(ui, estado);
        Secao::nova("Programas de IA", Icone::CONECTAR).mostrar(ui, |ui| {
            Texto::secundario("Quem pode pedir laudos, de quais pastas, e o registro das chamadas.").mostrar(ui);
            Caixa::linha().mostrar(ui, |ui| conectar = Botao::novo("Conectar IA").mostrar(ui));
        });
        Secao::nova("Teclado", Icone::CODIGO).mostrar(ui, |ui| {
            Texto::secundario(
                "Tab e Shift+Tab andam pelos botões e abas; Enter aciona. Setas para cima e para baixo trocam o arquivo da \
                 lista. Ctrl+O adiciona arquivos, Ctrl+E exporta, Ctrl+D compara o arquivo aberto, Enter nos campos de \"Bytes\" vai ou procura, Esc volta.",
            )
            .mostrar(ui);
        });
    });
    if conectar {
        estado.abrir_ia();
    }
}

fn atualizacoes(ui: &mut Ui, estado: &mut Estado) {
    Secao::nova("Versão", Icone::ATUALIZAR).mostrar(ui, |ui| {
        Texto::corpo(&format!("{} {}", crate::NOME, atualizacao::VERSAO)).selecionavel().mostrar(ui);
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
        if !situacao.is_empty() {
            Texto::secundario(&situacao).mostrar(ui);
        }
        let livre = !painel.andando;
        Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
            if pronta {
                if Botao::primario("Reiniciar agora").icone(Icone::ATUALIZAR).tamanho(Tamanho::Pequeno).mostrar(ui) {
                    estado.pedir_reinicio();
                }
            } else if Botao::novo("Procurar versão nova").tamanho(Tamanho::Pequeno).desabilitado(!livre).mostrar(ui) {
                estado.atualizacao.procurar_agora();
            }
            if Botao::discreto("Ver o projeto no GitHub").tamanho(Tamanho::Pequeno).mostrar(ui) {
                abrir_documento(atualizacao::PAGINA);
            }
        });
        let mut ligada = !estado.ajustes.ajustes.nao_atualizar;
        let sobre =
            "É a única vez que o app usa a internet: ele pergunta ao GitHub se há versão nova. Seus arquivos e laudos não vão junto.";
        if Alternador::novo("Atualizar sozinho").descricao(sobre).mostrar(ui, &mut ligada) {
            estado.ajustes.atualizar_sozinho(ligada);
            estado.atualizacao.definir(!ligada);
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
        let cancelou = Botao::discreto("Agora não").mostrar(ui);
        confirmou = Botao::primario("Reiniciar").mostrar(ui);
        cancelou || confirmou
    });
    if confirmou {
        estado.atualizacao.reiniciar();
    }
    estado.atualizacao.confirmar = aberto && !confirmou;
}

fn aparencia(ui: &mut Ui, estado: &mut Estado) {
    Secao::nova("Tema", Icone::IMAGEM).mostrar(ui, |ui| {
        let nomes = TEMAS.map(|(nome, ..)| nome);
        let mut escolhido = estado.ajustes.tema();
        if Segmentado::novo("tema", &nomes).mostrar(ui, &mut escolhido) {
            estado.ajustes.escolher_tema(escolhido);
        }
    });
}

fn exiftool(ui: &mut Ui, estado: &mut Estado) {
    Secao::nova("ExifTool", Icone::BUSCA).mostrar(ui, |ui| {
        Texto::secundario(
            "Lê os metadados de foto, vídeo e áudio. Sem nada escolhido, o app procura na pasta dele e em \
                           %LOCALAPPDATA%\\Programs\\ExifTool.",
        )
        .mostrar(ui);
        let atual = match &estado.ajustes.ajustes.exiftool {
            Some(caminho) => caminho.display().to_string(),
            None => "Automático".to_owned(),
        };
        let letras = if ui.estreita() { 22 } else { 40 };
        Texto::corpo(&quebrar_palavras(&atual, letras)).selecionavel().mostrar(ui);
        Caixa::linha().espaco(Espaco::Xs).quebrar().mostrar(ui, |ui| {
            if Botao::novo("Escolher ExifTool.exe").tamanho(Tamanho::Pequeno).mostrar(ui)
                && let Some(caminho) = escolher_arquivos(ui, "Aponte o ExifTool.exe").into_iter().next()
            {
                estado.ajustes.escolher_exiftool(Some(caminho.into()));
            }
            if estado.ajustes.ajustes.exiftool.is_some() && Botao::discreto("Usar o automático").tamanho(Tamanho::Pequeno).mostrar(ui) {
                estado.ajustes.escolher_exiftool(None);
            }
        });
    });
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
        let cancelou = Botao::discreto("Cancelar").mostrar(ui);
        confirmou = Botao::primario(acao).mostrar(ui);
        cancelou || confirmou
    });
    if confirmou {
        estado.procurar_no_historico();
    } else if !aberto {
        estado.historico_a_confirmar = None;
    }
}
