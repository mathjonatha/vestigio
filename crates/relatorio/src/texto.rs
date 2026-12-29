//! Texto vindo de arquivo, preparado para aparecer num documento.

use nucleo::invisivel;

/// Troca controles, invisíveis e o que `existe` recusar pelo código, como `[U+4E2D]`:
/// nada some sem deixar rastro. Quebra de linha e tabulação ficam.
pub(crate) fn visivel(texto: &str, existe: impl Fn(char) -> bool) -> (String, bool) {
    let mut saida = String::with_capacity(texto.len());
    let mut trocou = false;
    for c in texto.replace("\r\n", "\n").chars() {
        let normal = c == '\n' || c == '\t' || (!invisivel(c) && existe(c));
        if normal {
            saida.push(c);
        } else {
            saida.push_str(&format!("[U+{:04X}]", u32::from(c)));
            trocou = true;
        }
    }
    (saida, trocou)
}

/// Dá ao PDF onde quebrar um trecho sem espaços: um espaço de largura zero depois de
/// separadores ou, sem eles, a cada `maximo` caracteres.
pub(crate) fn com_quebras(texto: &str, maximo: usize) -> String {
    let mut saida = String::with_capacity(texto.len());
    for palavra in texto.split_inclusive(char::is_whitespace) {
        if palavra.trim_end().chars().count() <= maximo {
            saida.push_str(palavra);
            continue;
        }
        let mut desde = 0;
        for c in palavra.chars() {
            saida.push(c);
            desde += 1;
            if desde >= maximo || (desde >= maximo / 2 && matches!(c, '\\' | '/' | '_' | '-' | '.' | ',' | ';')) {
                saida.push('\u{200b}');
                desde = 0;
            }
        }
    }
    saida
}

/// Um trecho usável em nome de arquivo do Windows.
pub(crate) fn para_nome(texto: &str) -> String {
    let limpo: String = texto
        .chars()
        .filter(|&c| !invisivel(c))
        .map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') { '-' } else { c })
        .take(80)
        .collect();
    let limpo = limpo.trim_matches([' ', '.']);
    if limpo.is_empty() { "arquivo".to_owned() } else { limpo.to_owned() }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mostra_o_que_sumiria() {
        let (texto, trocou) = visivel("a\u{202e}b\0\nc中", |c| c.is_ascii());
        assert_eq!((texto.as_str(), trocou), ("a[U+202E]b[U+0000]\nc[U+4E2D]", true));
        assert_eq!(visivel("ação\r\nfim", |_| true), ("ação\nfim".to_owned(), false));
    }

    #[test]
    fn quebra_so_o_que_e_comprido() {
        assert_eq!(com_quebras("curto e bom", 8), "curto e bom");
        assert_eq!(com_quebras("abcdefghij k", 4), "abcd\u{200b}efgh\u{200b}ij k");
        assert_eq!(com_quebras("C:\\pasta\\nome", 10), "C:\\pasta\\\u{200b}nome");
    }

    #[test]
    fn nome_de_arquivo_nao_escapa_da_pasta() {
        assert_eq!(para_nome("..\\..\\a:b*?\u{202e}"), "-..-a-b--");
        assert_eq!(para_nome(" . . "), "arquivo");
        assert_eq!(para_nome(&"x".repeat(300)).len(), 80);
    }
}
