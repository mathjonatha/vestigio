/// Corta no meio: nomes de versões diferem no fim, e é o fim que precisa aparecer.
pub fn meio(texto: &str, maximo: usize) -> String {
    let letras: Vec<char> = texto.chars().collect();
    if letras.len() <= maximo {
        return texto.to_owned();
    }
    let depois = maximo / 2;
    let antes = maximo.saturating_sub(depois + 1);
    letras[..antes].iter().chain([&'…']).chain(&letras[letras.len() - depois..]).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_corte_no_meio_guarda_o_fim() {
        assert_eq!(meio("curto.txt", 20), "curto.txt");
        let cortado = meio("relatório_financeiro_versão_2.pdf", 16);
        assert_eq!(cortado.chars().count(), 16);
        assert!(cortado.starts_with("relató") && cortado.ends_with("ão_2.pdf"), "{cortado}");
    }
}
