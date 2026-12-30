//! A janela que instala e a que desinstala: o ícone, uma frase e um botão.
//!
//! O trabalho roda em outra thread. Fechar a janela no meio não o interrompe: o processo só
//! termina depois dele.

use std::process::ExitCode;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use design_system::janela::{Janela, pedir_fim, pedir_tema};
use design_system::prelude::*;
use instalacao::{Falha, Lugares, Papel};
use mcp::{Central, Situacao};

use crate::NOME;
use crate::painel_ajustes::TEMAS;

/// Feita por `ferramentas/gerar_icone.py`.
static MARCA: &[u8] = include_bytes!("../recursos/marca-224.rgba");
const LADO_DA_MARCA: u16 = 224;
const TAMANHO: (u16, u16) = (440, 560);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Fase {
    Inicio,
    Andando,
    Pronto,
    /// Nada foi removido: o app está aberto.
    Aberto,
    Erro(String),
}

/// O que a thread do trabalho conta à janela.
#[derive(Default)]
struct Andamento {
    porcento: AtomicU8,
    fim: Mutex<Option<Fase>>,
}

struct Estado {
    papel: Papel,
    lugares: Lugares,
    /// A versão que já está no computador.
    instalada: Option<String>,
    fase: Fase,
    /// Instalando: atalho na área de trabalho. Desinstalando: apagar casos e preferências.
    opcao: bool,
    andamento: Arc<Andamento>,
    trabalho: Option<JoinHandle<()>>,
    acordar: Arc<dyn Fn() + Send + Sync>,
    marca: Option<Textura>,
}

impl Estado {
    fn novo(papel: Papel, lugares: Lugares, acordar: Arc<dyn Fn() + Send + Sync>) -> Self {
        let instalada = lugares.versao();
        Self {
            papel,
            instalada,
            lugares,
            fase: Fase::Inicio,
            opcao: papel == Papel::Instalar,
            andamento: Arc::default(),
            trabalho: None,
            acordar,
            marca: None,
        }
    }

    /// Há no computador uma versão mais nova que esta.
    fn ja_ha_mais_nova(&self) -> bool {
        self.papel == Papel::Instalar && self.instalada.as_ref().is_some_and(|v| atualizacao::maior(v, atualizacao::VERSAO))
    }

    fn comecar(&mut self) {
        self.fase = Fase::Andando;
        self.andamento = Arc::default();
        let (papel, lugares, opcao) = (self.papel, self.lugares.clone(), self.opcao);
        let (andamento, acordar) = (Arc::clone(&self.andamento), Arc::clone(&self.acordar));
        self.trabalho = Some(std::thread::spawn(move || {
            let avisar = |n: u8| {
                andamento.porcento.store(n, Ordering::Relaxed);
                acordar();
            };
            let fim = trabalhar(papel, &lugares, opcao, &avisar);
            *andamento.fim.lock().unwrap_or_else(PoisonError::into_inner) = Some(fim);
            acordar();
        }));
    }

    fn receber(&mut self) {
        if let Some(fim) = self.andamento.fim.lock().unwrap_or_else(PoisonError::into_inner).take() {
            self.fase = fim;
        }
    }
}

fn trabalhar(papel: Papel, lugares: &Lugares, opcao: bool, avisar: &dyn Fn(u8)) -> Fase {
    if papel == Papel::Instalar {
        let feito = std::env::current_exe().and_then(|exe| instalacao::instalar(lugares, &exe, opcao, avisar));
        return feito.map_or_else(|e| Fase::Erro(format!("Não foi possível instalar: {}", motivo(&e))), |()| Fase::Pronto);
    }
    if instalacao::aberto(lugares) {
        return Fase::Aberto;
    }
    // Antes: depois, os programas de IA apontariam para um arquivo que não existe.
    desligar_das_ias(lugares);
    match instalacao::desinstalar(lugares, opcao, avisar) {
        Ok(()) => Fase::Pronto,
        Err(Falha::Aberto) => Fase::Aberto,
        Err(Falha::Erro(e)) => Fase::Erro(format!("Não foi possível desinstalar: {}", motivo(&e))),
    }
}

/// O que o Windows disse, sem o número do erro.
fn motivo(erro: &std::io::Error) -> String {
    let texto = erro.to_string();
    texto.split(" (os error").next().unwrap_or(&texto).to_owned()
}

/// Tira a entrada do app dos programas de IA que apontam para o programa instalado.
fn desligar_das_ias(lugares: &Lugares) {
    let (Ok(armazem), Ok(pastas)) = (mcp::Armazem::do_sistema(), mcp::clientes::Pastas::do_sistema()) else { return };
    let central = Central::nova(armazem, pastas, lugares.programa());
    for linha in central.quadro().clientes.iter().filter(|l| l.situacao == Situacao::Conectado) {
        // Se uma ficar, o programa de IA só mostra que não achou o servidor.
        let _ = central.desconectar(linha.cliente);
    }
}

/// `None` quando este processo é o app normal.
pub fn atender() -> Option<ExitCode> {
    let (papel, silencioso) = instalacao::papel()?;
    let codigo = |certo: bool| if certo { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    let Ok(lugares) = Lugares::do_sistema() else { return Some(ExitCode::FAILURE) };
    if papel == Papel::Desinstalar && instalacao::passar_para_a_copia(&lugares).unwrap_or(false) {
        return Some(ExitCode::SUCCESS);
    }
    let certo = if silencioso {
        // Sem ninguém para perguntar, os casos ficam e a área de trabalho não muda.
        trabalhar(papel, &lugares, false, &|_| {}) == Fase::Pronto
    } else {
        abrir(papel, lugares)
    };
    if papel == Papel::Desinstalar {
        instalacao::apagar_a_copia();
    }
    Some(codigo(certo))
}

fn abrir(papel: Papel, lugares: Lugares) -> bool {
    let titulo = if papel == Papel::Instalar { "Instalar o Vestígio" } else { "Desinstalar o Vestígio" };
    let trabalho: Arc<Mutex<Option<JoinHandle<()>>>> = Arc::default();
    let guardado = Arc::clone(&trabalho);
    let abriu = Janela::de_tamanho_fixo(titulo, TAMANHO.0, TAMANHO.1).abrir(
        |despertador| {
            // O tema de quem já usava o app.
            if let Ok(armazem) = mcp::Armazem::do_sistema() {
                let tema = armazem.ajustes().tema;
                pedir_tema(TEMAS.iter().find(|t| t.2 == tema).unwrap_or(&TEMAS[0]).1);
            }
            Estado::novo(papel, lugares, Arc::new(move || despertador.acordar()))
        },
        |ui, estado| {
            estado.receber();
            tela(ui, estado);
            if let Some(novo) = estado.trabalho.take() {
                *guardado.lock().unwrap_or_else(PoisonError::into_inner) = Some(novo);
            }
        },
    );
    let andando = trabalho.lock().unwrap_or_else(PoisonError::into_inner).take();
    abriu && andando.is_none_or(|t| t.join().is_ok())
}

fn frase(e: &Estado) -> String {
    let versao = atualizacao::VERSAO;
    match (&e.fase, e.papel) {
        (Fase::Inicio, Papel::Instalar) if e.ja_ha_mais_nova() => {
            format!("Você já tem a versão {}, mais nova que esta.", e.instalada.as_deref().unwrap_or_default())
        }
        (Fase::Inicio, Papel::Instalar) => format!("Versão {versao}"),
        (Fase::Inicio, Papel::Desinstalar) => "Os arquivos que você analisou não são tocados.".to_owned(),
        (Fase::Andando, Papel::Instalar) => "Instalando…".to_owned(),
        (Fase::Andando, Papel::Desinstalar) => "Desinstalando…".to_owned(),
        (Fase::Pronto, Papel::Instalar) => "Tudo pronto".to_owned(),
        (Fase::Pronto, Papel::Desinstalar) => "Desinstalado. Até a próxima!".to_owned(),
        (Fase::Aberto, _) => {
            "O Vestígio está aberto, ou um programa de IA o está usando. Feche-os e tente de novo. Nada foi apagado.".to_owned()
        }
        (Fase::Erro(motivo), _) => motivo.clone(),
    }
}

fn tela(ui: &mut Ui, e: &mut Estado) {
    if e.marca.as_ref().is_none_or(|m| !m.serve(ui)) {
        e.marca = Textura::criar(ui, LADO_DA_MARCA, LADO_DA_MARCA, MARCA);
    }
    let porcento = f32::from(e.andamento.porcento.load(Ordering::Relaxed)) / 100.0;
    let andamento = match e.fase {
        // Desinstalando, as linhas se apagam.
        Fase::Inicio | Fase::Aberto | Fase::Erro(_) => f32::from(u8::from(e.papel == Papel::Desinstalar)),
        Fase::Andando if e.papel == Papel::Desinstalar => 1.0 - porcento,
        Fase::Andando => porcento,
        Fase::Pronto => f32::from(u8::from(e.papel == Papel::Instalar)),
    };
    Caixa::coluna().preencher().mostrar(ui, |ui| {
        BarraTitulo::principal().sem_linha().mostrar(ui, espacador);
        SeloAnimado::novo(e.marca.as_ref(), andamento).girando(e.fase == Fase::Andando).mostrar(ui, 280.0);
        let coluna = Caixa::coluna().preencher().margem(Espaco::Xl).margem_vertical(Espaco::L).espaco(Espaco::Xs);
        coluna.mostrar(ui, |ui| {
            Caixa::linha().largura(Medida::Preencher).distribuir(Distribuir::Centro).mostrar(ui, |ui| Texto::titulo(NOME).mostrar(ui));
            Texto::secundario(&frase(e)).centrado().mostrar(ui);
            espacador(ui);
            pe(ui, e);
        });
    });
}

/// A opção, se couber uma, e o botão; durante o trabalho, a barra no lugar dele.
fn pe(ui: &mut Ui, e: &mut Estado) {
    let ha_opcao = matches!(e.fase, Fase::Inicio | Fase::Aberto | Fase::Erro(_)) && !e.ja_ha_mais_nova();
    if ha_opcao {
        let rotulo = match e.papel {
            Papel::Instalar => "Atalho na área de trabalho",
            Papel::Desinstalar => "Apagar também os casos e as preferências",
        };
        let linha = Caixa::linha().largura(Medida::Preencher).distribuir(Distribuir::Centro).margem_vertical(Espaco::Xs);
        linha.mostrar(ui, |ui| {
            CaixaMarcar::nova(rotulo).mostrar(ui, &mut e.opcao);
        });
    }
    let no_meio = Caixa::linha().largura(Medida::Preencher).altura(Medida::Pontos(44.0)).distribuir(Distribuir::Centro);
    no_meio.mostrar(ui, |ui| {
        Caixa::coluna().largura(Medida::Pontos(240.0)).mostrar(ui, |ui| {
            if e.fase == Fase::Andando {
                Progresso::novo(f32::from(e.andamento.porcento.load(Ordering::Relaxed)) / 100.0).so_a_barra().mostrar(ui);
                return;
            }
            let rotulo = match (&e.fase, e.papel) {
                (Fase::Aberto | Fase::Erro(_), _) => "Tentar de novo",
                (Fase::Pronto, Papel::Desinstalar) => "Fechar",
                (Fase::Pronto, Papel::Instalar) => "Abrir o Vestígio",
                (Fase::Inicio, Papel::Instalar) if e.ja_ha_mais_nova() => "Abrir o Vestígio",
                (Fase::Inicio, Papel::Instalar) if e.instalada.is_some() => "Atualizar",
                (_, Papel::Instalar) => "Instalar",
                (_, Papel::Desinstalar) => "Desinstalar",
            };
            let botao = match (e.papel, &e.fase) {
                (Papel::Desinstalar, Fase::Inicio | Fase::Aberto | Fase::Erro(_)) => Botao::perigo(rotulo),
                _ => Botao::primario(rotulo),
            };
            if botao.tamanho(Tamanho::Grande).largura_total().mostrar(ui) {
                acionar(e);
            }
        });
    });
}

fn acionar(e: &mut Estado) {
    let abrir_o_app = e.papel == Papel::Instalar && (e.fase == Fase::Pronto || e.ja_ha_mais_nova());
    if abrir_o_app {
        // Sem a pasta do instalador como a corrente, para ele poder ser apagado.
        let programa = e.lugares.programa();
        let pasta = programa.parent().map(ToOwned::to_owned).unwrap_or_default();
        let _ = std::process::Command::new(programa).current_dir(pasta).spawn();
        pedir_fim();
    } else if e.fase == Fase::Pronto {
        pedir_fim();
    } else {
        e.comecar();
    }
}

#[cfg(test)]
mod testes {
    use design_system::captura::gravar_png;

    use super::*;

    #[test]
    fn desenha_o_instalador() {
        let pasta = std::env::temp_dir().join("vestigio-capturas");
        std::fs::create_dir_all(&pasta).unwrap();
        for (nome, papel) in [("instalar", Papel::Instalar), ("desinstalar", Papel::Desinstalar)] {
            let erro = Fase::Erro("Não foi possível instalar: espaço insuficiente no disco.".into());
            for (fase, qual) in
                [(Fase::Inicio, "inicio"), (Fase::Andando, "andando"), (Fase::Pronto, "pronto"), (Fase::Aberto, "aberto"), (erro, "erro")]
            {
                let mut estado = Estado::novo(papel, Lugares::do_sistema().unwrap(), Arc::new(|| {}));
                estado.instalada = None;
                estado.fase = fase;
                estado.andamento.porcento.store(55, Ordering::Relaxed);
                for (sufixo, escuro) in [("claro", false), ("escuro", true)] {
                    // Cada captura é outra janela: o desenho da anterior não serve nela.
                    estado.marca = None;
                    let destino = pasta.join(format!("{nome}-{qual}-{sufixo}.png"));
                    gravar_png(&destino, TAMANHO, escuro, |ui| tela(ui, &mut estado)).unwrap();
                }
            }
        }
    }

    #[test]
    fn uma_versao_mais_nova_nao_e_trocada_pela_velha() {
        let mut estado = Estado::novo(Papel::Instalar, Lugares::do_sistema().unwrap(), Arc::new(|| {}));
        estado.instalada = Some("999.0.0".into());
        assert!(estado.ja_ha_mais_nova() && frase(&estado).contains("999.0.0"));
        estado.instalada = Some(atualizacao::VERSAO.into());
        assert!(!estado.ja_ha_mais_nova());
    }
}
