//! App de desktop. Com `--analisar-isolado <arquivo>`, o mesmo executável vira o
//! processo separado que lê o arquivo (ver o crate `isolamento`). Com `--mcp`, vira o
//! servidor MCP, sem janela (ver o crate `mcp`). Com `--atualizar`, procura a versão nova
//! (ver o crate `atualizacao`). Com o nome `Vestigio-instalador.exe`, ou com
//! `--desinstalar`, é o instalador (ver `instalador.rs` e o crate `instalacao`).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod estado;
mod figuras;
mod instalador;
mod mapa;
mod painel_ajustes;
mod painel_atualizacao;
mod painel_casos;
mod painel_comparar;
mod painel_exportacao;
mod painel_ia;
mod partes;
mod servicos;
mod telas;
mod visor_bytes;
mod vista_laudo;

use std::process::ExitCode;

use design_system::janela::Janela;
use mcp::Central;

use crate::estado::Estado;
use crate::painel_exportacao::PainelExportacao;
use crate::painel_ia::PainelIa;
use crate::servicos::Analise;
use crate::servicos::exportacao::Exportacao;
use crate::servicos::historico::Historico;
use crate::servicos::ia::Ia;

/// No processo filho, memória negada encerra sem chamar o relatório do Windows.
#[global_allocator]
static ALOCADOR: isolamento::Alocador = isolamento::Alocador;

pub const NOME: &str = "Vestígio";

fn main() -> ExitCode {
    if let Some(codigo) = isolamento::atender().or_else(mcp::atender).or_else(atualizacao::atender).or_else(instalador::atender) {
        return codigo;
    }
    isolamento::preparar_exiftool();
    std::thread::spawn(instalacao::conferir_registro);
    let abriu = Janela::nova(NOME).abrir(
        |despertador| {
            let (outro, terceiro, quarto) = (despertador.clone(), despertador.clone(), despertador.clone());
            let quinto = despertador.clone();
            let mut estado = Estado::novo(Analise::nova(move || despertador.acordar()));
            estado.avisar = std::sync::Arc::new(move || quarto.acordar());
            estado.vista.avisar = std::sync::Arc::clone(&estado.avisar);
            estado.ligar_comparacao(servicos::comparar::isolada());
            // Os casos ficam na mesma pasta da configuração.
            match mcp::Armazem::do_sistema() {
                Ok(armazem) => {
                    estado.abrir_banco(armazem.pasta());
                    estado.ajustes.abrir_de(armazem);
                }
                Err(e) => estado.casos.erro = Some(format!("Os casos não podem ser guardados: {e}")),
            }
            estado.historico = Historico::do_usuario();
            // Sem as pastas do Windows não há o que configurar; o resto do app funciona.
            if let Ok(central) = Central::do_sistema() {
                estado.ia = PainelIa::com(Ia::nova(central, move || outro.acordar()));
            }
            estado.atualizacao.ligar(estado.ajustes.ajustes.nao_atualizar, move || quinto.acordar());
            estado.exportacao = PainelExportacao::com(Exportacao::nova(move || terceiro.acordar()));
            estado
        },
        |ui, estado| {
            estado.receber();
            telas::principal(ui, estado);
        },
    );
    if abriu { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
