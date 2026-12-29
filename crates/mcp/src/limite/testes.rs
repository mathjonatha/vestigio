use std::fs;

use super::*;

fn chamada(arquivo: &str, conta: Conta) -> Chamada {
    Chamada { ferramenta: "analisar_arquivo".into(), arquivo: arquivo.into(), resultado: "recusado: fora".into(), conta }
}

fn todas(feitos: Vec<io::Result<Registro>>) -> Vec<Registro> {
    feitos.into_iter().map(Result::unwrap).collect()
}

fn escrivao(pasta: &Path) -> Escrivao {
    Escrivao::novo(pasta.to_owned(), "codex".into())
}

fn recusar(e: &mut Escrivao, arquivo: &str) -> io::Result<Registro> {
    e.gravar(&[chamada(arquivo, Conta::Recusa)]).remove(0)
}

#[test]
fn bloqueia_guarda_cada_sondagem_e_so_o_usuario_libera() {
    let pasta = tempfile::tempdir().unwrap();
    let mut e = escrivao(pasta.path());
    for i in 0..RECUSAS {
        assert_eq!(recusar(&mut e, &format!("C:\\sonda{i}")).unwrap(), Registro::Feito);
    }
    assert!(bloqueio(pasta.path(), "codex").unwrap().starts_with("60 pedidos recusados"));
    assert!(bloqueio(pasta.path(), "cursor").is_none());
    for i in 0..300 {
        assert_eq!(recusar(&mut e, &format!("C:\\depois{i}")).unwrap(), Registro::Bloqueado);
    }
    let linhas = registro::ler(pasta.path(), usize::MAX);
    // Cada sondagem por extenso, o aviso do bloqueio e uma linha para todo o resto.
    assert_eq!(linhas.len(), RECUSAS + 2);
    assert_eq!(linhas[0].arquivo, "C:\\sonda0");
    assert_eq!(linhas.last().unwrap().vezes, 300);
    assert!(!linhas.iter().any(|e| e.arquivo.contains("depois")));

    liberar(pasta.path(), "codex").unwrap();
    assert!(bloqueio(pasta.path(), "codex").is_none());
    assert_eq!(recusar(&mut e, "C:\\de-novo").unwrap(), Registro::Feito);
}

#[test]
fn um_lote_grande_bloqueia_no_mesmo_ponto() {
    let pasta = tempfile::tempdir().unwrap();
    let lote: Vec<Chamada> = (0..100).map(|i| chamada(&i.to_string(), Conta::Recusa)).collect();
    let feitos = todas(escrivao(pasta.path()).gravar(&lote));
    assert_eq!(feitos.iter().filter(|r| **r == Registro::Feito).count(), RECUSAS);
}

#[test]
fn fila_cheia_nao_bloqueia_e_o_teto_de_laudos_nao_bloqueia() {
    let pasta = tempfile::tempdir().unwrap();
    let mut e = escrivao(pasta.path());
    let lote: Vec<Chamada> = (0..500).map(|_| chamada("a", Conta::Nada)).collect();
    assert!(todas(e.gravar(&lote)).iter().all(|r| *r == Registro::Feito));
    let lote: Vec<Chamada> = (0..60).map(|_| chamada("a", Conta::Laudos(3))).collect();
    let feitos = todas(e.gravar(&lote));
    assert_eq!(feitos.iter().filter(|r| **r == Registro::Feito).count(), LAUDOS / 3);
    assert!(feitos.contains(&Registro::Teto));
    assert!(bloqueio(pasta.path(), "codex").is_none());
}

/// Com o estado ou o registro presos, nada é respondido, a tela sabe qual arquivo é e a
/// contagem continua: solto o arquivo, o bloqueio vale.
#[test]
fn arquivo_preso_falha_fechado_e_nao_zera_a_contagem() {
    for preso_no_estado in [true, false] {
        let pasta = tempfile::tempdir().unwrap();
        let mut e = escrivao(pasta.path());
        recusar(&mut e, "primeiro").unwrap();
        assert_eq!(preso(pasta.path()), None);
        let alvo = if preso_no_estado { caminho(pasta.path()) } else { registro::atual(pasta.path()).unwrap() };
        let permissoes = fs::metadata(&alvo).unwrap().permissions();
        let mut leitura = permissoes.clone();
        leitura.set_readonly(true);
        fs::set_permissions(&alvo, leitura).unwrap();
        assert_eq!(preso(pasta.path()), Some(alvo.clone()));
        for i in 0..RECUSAS - 1 {
            assert!(recusar(&mut e, &i.to_string()).is_err(), "{preso_no_estado}");
        }
        // Daí em diante o bloqueio, só na memória ou já no disco, vale para tudo.
        recusar(&mut e, "a sexagésima").ok();
        assert_eq!(e.gravar(&[chamada("permitido", Conta::Nada)]).remove(0).unwrap(), Registro::Bloqueado);
        fs::set_permissions(&alvo, permissoes).unwrap();
        assert_eq!(recusar(&mut e, "depois").unwrap(), Registro::Bloqueado, "{preso_no_estado}");
    }
    // Aberto por outro programa sem deixar apagar (1 | 2 = ler e escrever).
    let pasta = tempfile::tempdir().unwrap();
    let mut e = escrivao(pasta.path());
    recusar(&mut e, "primeiro").unwrap();
    let segurado = OpenOptions::new().read(true).share_mode(3).open(caminho(pasta.path())).unwrap();
    assert!(recusar(&mut e, "segundo").is_err());
    assert_eq!(preso(pasta.path()), Some(caminho(pasta.path())));
    drop(segurado);
    assert_eq!(recusar(&mut e, "terceiro").unwrap(), Registro::Feito);
}

#[test]
fn estado_ilegivel_bloqueia() {
    let pasta = tempfile::tempdir().unwrap();
    fs::write(caminho(pasta.path()), "{ quebrado").unwrap();
    assert!(bloqueio(pasta.path(), "codex").is_some());
    assert!(recusar(&mut escrivao(pasta.path()), "a").is_err());
    liberar(pasta.path(), "codex").unwrap();
    assert!(bloqueio(pasta.path(), "codex").is_none());
}

#[test]
fn as_comparacoes_tem_teto_proprio_que_nao_bloqueia() {
    let pasta = tempfile::tempdir().unwrap();
    let mut e = escrivao(pasta.path());
    let lote: Vec<Chamada> = (0..COMPARACOES + 5).map(|_| chamada("a", Conta::Comparacao)).collect();
    let feitos = todas(e.gravar(&lote));
    assert_eq!(feitos.iter().filter(|r| **r == Registro::Feito).count(), COMPARACOES);
    assert!(feitos[COMPARACOES..].iter().all(|r| *r == Registro::Teto));
    // O teto vale depois de reabrir o servidor, e não bloqueia o resto.
    let mut outro = escrivao(pasta.path());
    assert_eq!(todas(outro.gravar(&[chamada("a", Conta::Comparacao)])), [Registro::Teto]);
    assert_eq!(todas(outro.gravar(&[chamada("a", Conta::Nada)])), [Registro::Feito]);
    assert!(bloqueio(pasta.path(), "codex").is_none());
}
