//! Análise de arquivos. Recebe um caminho e devolve um [`Laudo`].
//!
//! Para ler um formato novo, crie um analisador em `analisadores/` (ver `docs/arquitetura.md`).

mod amostra;
mod analisadores;
mod analise;
mod cruzamentos;
mod datas;
mod deste_computador;
mod erro;
mod formatos;
mod impressao;
mod invisivel;
mod laudo;
mod limites;
mod lista;
mod navegadores;
mod ole;
mod pacote;
mod prazo;
mod processo_externo;
mod texto;
mod valor;
mod xml;

pub use analisadores::exiftool::{LOCALIZACAO, VARIAVEL_EXIFTOOL};
pub use analisadores::figuras::{Figura, figura_do_arquivo, foto_e_miniatura};
/// Título do alerta de quando a miniatura da foto difere dela.
pub use analisadores::imagem::MINIATURA as ALERTA_MINIATURA;
pub use analise::{ARQUIVO_MUDOU, Interrupcao, analisar, analisar_basico};
pub use deste_computador::{
    CONSULTA_DE_ATALHOS, CONSULTA_DE_IMPRESSAO, CONSULTA_DE_LIXEIRA, FONTE_ATALHO, FONTE_DA_CONSULTA_DE_VESTIGIOS, FONTE_IMPRESSAO,
    FONTE_LISTA_DE_ATALHOS, FONTE_LIXEIRA, ITENS_RECENTES,
};
pub use erro::{Erro, motivo_de_leitura};
pub use impressao::{Classe, Grade, Gravacao, Impressao, Pagina, Peca, TipoImpresso, VERSAO_IMPRESSAO, extrair as extrair_impressao};
pub use invisivel::invisivel;
pub use laudo::{
    Alerta, Ausencia, CampoBruto, Certeza, Cobertura, Contradicao, Dado, Etapa, Falha, Filho, Forca, Laudo, Marco, Passo, Peso,
    REGRAS_DE_SAIDA, Secao, Situacao, TipoSecao, VERSAO_FORMATO,
};
pub use lista::analisadores;
pub use navegadores::{Consulta, PastasDeNavegadores, consultar_navegadores};
pub use texto::{Fixo, Parte};
pub use valor::{Data, Valor};
