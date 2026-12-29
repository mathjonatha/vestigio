//! Caracteres que não aparecem, ou que mudam a ordem do que aparece: num nome de arquivo
//! ou num metadado, enganam quem lê.

/// Controles, formatação (categoria Cf), separadores de linha e parágrafo e os que o
/// Unicode manda ignorar na exibição (`Default_Ignorable_Code_Point`, em
/// `DerivedCoreProperties.txt`). Quebra de linha e tabulação também são controles.
pub fn invisivel(c: char) -> bool {
    c.is_control()
        || matches!(c,
            // Ignoráveis por padrão.
            '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fff8}' | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}'
            // Os demais de formatação, e os separadores.
            | '\u{600}'..='\u{605}' | '\u{6dd}' | '\u{70f}' | '\u{890}'..='\u{891}' | '\u{8e2}' | '\u{2028}'..='\u{2029}'
            | '\u{fff9}'..='\u{fffb}' | '\u{110bd}' | '\u{110cd}' | '\u{13430}'..='\u{1343f}')
}

#[cfg(test)]
mod testes {
    use super::invisivel;

    #[test]
    fn pega_o_que_esconde_texto() {
        let escondidos = "\0\n\u{ad}\u{61c}\u{115f}\u{1160}\u{180e}\u{200b}\u{202e}\u{2066}\u{3164}\u{fe00}\u{fe0f}\u{feff}\u{ffa0}\u{e0041}\u{e0100}\u{e01ef}";
        assert!(escondidos.chars().all(invisivel));
        assert!(!"aç中é 1.\u{301}🙂".chars().any(invisivel));
    }
}
