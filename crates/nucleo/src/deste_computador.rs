//! O que vem deste computador, e não do arquivo: histórico dos navegadores, atalhos,
//! Lixeira e registro de impressão. Os nomes das fontes ficam aqui porque é por elas que
//! tudo isso é tirado do laudo antes de sair do app.

use crate::{Fixo, Laudo};

/// Como começa a fonte de um dado tirado de um navegador, e o passo que sai dele.
pub(crate) const DO_HISTORICO: &str = "Histórico do ";
pub(crate) const FONTE_DA_CONSULTA: &str = "Consulta ao histórico de downloads, a pedido do usuário";

pub const FONTE_ATALHO: &str = "Atalho em Recentes deste computador";
pub const FONTE_LISTA_DE_ATALHOS: &str = "Lista de atalhos (Jump List) deste computador";
pub const FONTE_LIXEIRA: &str = "Lixeira deste computador";
pub const FONTE_IMPRESSAO: &str = "Registro de impressão do Windows";
pub const FONTE_DA_CONSULTA_DE_VESTIGIOS: &str = "Consulta a este computador, a pedido do usuário";

/// Os campos que dizem que uma consulta foi feita, e o resultado dela.
pub const CONSULTA_DE_ATALHOS: &str = "Consulta aos atalhos recentes";
pub const CONSULTA_DE_LIXEIRA: &str = "Consulta à Lixeira";
pub const CONSULTA_DE_IMPRESSAO: &str = "Consulta ao registro de impressão";
/// Aparece quando o Windows não está guardando os itens recentes.
pub const ITENS_RECENTES: &str = "Itens recentes do Windows";

/// O que a cadeia diz não saber antes de qualquer consulta.
pub(crate) const SEM_CONSULTA: &str = "Não há registro de quem abriu, imprimiu ou enviou o arquivo: o app ainda não verifica isso";
pub(crate) const SEM_ENVIO: &str = "Não há registro de envio do arquivo: o app ainda não verifica isso";
pub(crate) const SEM_ABERTURA: &str = "Nenhum atalho deste computador mostra que ele foi aberto aqui, o que não prova que não foi: \
     o histórico pode ter sido limpo, e nem todo programa registra";
pub(crate) const SEM_RASTREIO: &str = "O Windows está com os itens recentes desligados: não achar nada não diz se o arquivo foi aberto";
pub(crate) const ABERTURA_NAO_PROCURADA: &str = "Não se procurou nos atalhos deste computador se ele foi aberto aqui";
pub(crate) const SEM_IMPRESSAO: &str =
    "Não há registro de impressão dele aqui (o registro costuma vir desligado, e impressão em outro computador não aparece)";
pub(crate) const IMPRESSAO_NAO_PROCURADA: &str = "Não se procurou no registro de impressão deste computador";

/// Se a fonte é deste computador, e não do arquivo.
pub(crate) fn veio_daqui(fonte: &str) -> bool {
    fonte.starts_with(DO_HISTORICO)
        || [FONTE_DA_CONSULTA, FONTE_ATALHO, FONTE_LISTA_DE_ATALHOS, FONTE_LIXEIRA, FONTE_IMPRESSAO, FONTE_DA_CONSULTA_DE_VESTIGIOS]
            .contains(&fonte)
}

/// Tira do laudo tudo o que veio deste computador: isso nunca sai do app.
pub(crate) fn esquecer(laudo: &mut Laudo) {
    for secao in &mut laudo.secoes {
        secao.dados.retain(|d| !veio_daqui(&d.fonte));
    }
    laudo.secoes.retain(|s| !s.dados.is_empty());
    laudo.cadeia.retain(|p| !veio_daqui(&p.fonte));
    laudo.linha_do_tempo.retain(|m| !veio_daqui(&m.fonte));
    laudo.contradicoes.retain(|c| !c.evidencias.iter().any(|d| veio_daqui(&d.fonte)));
    let consulta = |nome: &str| ["navegadores", "vestígios deste computador"].contains(&nome);
    laudo.falhas.retain(|f| !consulta(&f.analisador));
    laudo.cobertura.retain(|c| !consulta(&c.analisador));
    // As lacunas diriam o que foi consultado: voltam a ser as de antes.
    let das_consultas = [SEM_ENVIO, SEM_ABERTURA, SEM_RASTREIO, ABERTURA_NAO_PROCURADA, SEM_IMPRESSAO, IMPRESSAO_NAO_PROCURADA];
    let antes = laudo.lacunas.len();
    laudo.lacunas.retain(|l| !das_consultas.iter().any(|c| **l == **c));
    if laudo.lacunas.len() != antes {
        laudo.lacunas.push(Fixo::from(SEM_CONSULTA));
    }
}
