//! As cores do documento: os valores dos tokens no tema claro (laudo.md). É o único lugar
//! com cor em hexadecimal, e um teste confere cada uma contra o token.

pub const TEXTO: u32 = 0x0B0B0B;
pub const SECUNDARIO: u32 = 0x585858;
pub const APAGADO: u32 = 0x767676;
pub const SUAVE: u32 = 0xF8F8F8;
pub const BORDA: u32 = 0xE3E3E3;
pub const DESTAQUE: u32 = 0x0562EF;
pub const SUCESSO: u32 = 0x00774D;
pub const ATENCAO: u32 = 0x9F6202;
pub const PERIGO: u32 = 0xC9302D;

/// Nome usado no modelo do PDF e a cor.
pub const TODAS: [(&str, u32); 9] = [
    ("texto", TEXTO),
    ("secundario", SECUNDARIO),
    ("apagado", APAGADO),
    ("suave", SUAVE),
    ("borda", BORDA),
    ("destaque", DESTAQUE),
    ("sucesso", SUCESSO),
    ("atencao", ATENCAO),
    ("perigo", PERIGO),
];
