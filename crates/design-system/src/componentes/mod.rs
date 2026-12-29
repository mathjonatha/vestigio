//! Componentes do CUI prontos para uso em Rust, um arquivo por componente.
//!
//! O catálogo completo, com os que ainda não têm versão em Rust, está em
//! `docs/design-system/catalogo.md`. Para trazer mais um, siga `novo-componente.md`.

mod abas;
mod alerta;
mod alternador;
mod area_arquivos;
mod aviso;
mod barra_estado;
mod barra_titulo;
mod botao;
mod busca;
mod cartao;
mod comparador_imagens;
mod comparador_texto;
mod copiar;
mod dialogo;
mod estado_vazio;
mod icone;
mod lateral;
mod linha_do_tempo;
mod lista_virtual;
mod progresso;
mod segmentado;
mod selo;
mod tabela;
mod texto;
mod textura;
mod visor_hex;
mod visor_json;

pub use abas::Abas;
pub use alerta::Alerta;
pub use alternador::{Alternador, CaixaMarcar};
pub use area_arquivos::{AreaArquivos, Entrega};
pub use aviso::Aviso;
pub use barra_estado::BarraEstado;
pub use barra_titulo::{BarraTitulo, IconeDoApp};
pub use botao::Botao;
pub use busca::{AreaTexto, Busca, Campo, CampoTexto};
pub use cartao::Cartao;
pub use comparador_imagens::ComparadorImagens;
pub use comparador_texto::ComparadorTexto;
pub use copiar::botao_copiar;
pub use dialogo::Dialogo;
pub use estado_vazio::EstadoVazio;
pub use icone::icone;
pub use lateral::{ItemLateral, secao_lateral};
pub use linha_do_tempo::ItemLinhaDoTempo;
pub use lista_virtual::ListaVirtual;
pub use progresso::{Progresso, giro};
pub use segmentado::Segmentado;
pub use selo::Selo;
pub use tabela::{Celulas, Coluna, Linhas, Tabela};
pub use texto::Texto;
pub use textura::Textura;
pub use visor_hex::{Marca, VisorHex};
pub use visor_json::VisorJson;
