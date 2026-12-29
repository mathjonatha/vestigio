use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use crate::amostra::Amostra;
use crate::analisadores::{self, Achados, Analisador};
use crate::{
    Alerta, CampoBruto, Cobertura, Dado, Erro, Falha, Fixo, Laudo, REGRAS_DE_SAIDA, Secao, Situacao, TipoSecao, VERSAO_FORMATO,
    cruzamentos, limites, prazo,
};

/// Título do alerta de quando o arquivo muda enquanto é lido.
pub const ARQUIVO_MUDOU: &str = "O arquivo mudou durante a análise";

/// Analisa um arquivo sem alterá-lo.
///
/// A falha de um analisador não derruba os outros: ela aparece em [`Laudo::falhas`].
pub fn analisar(caminho: &Path) -> Result<Laudo, Erro> {
    analisar_com(analisadores::TODOS, caminho)
}

/// Por que a leitura completa não terminou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interrupcao {
    Memoria,
    Tempo,
    Quebra,
}

/// Só o que não depende de ler o formato (tipo, tamanho, hashes, datas e origem), para
/// quando a análise completa morreu. A falha fica dita no laudo.
pub fn analisar_basico(caminho: &Path, motivo: Interrupcao) -> Result<Laudo, Erro> {
    let basicos: [&dyn Analisador; 4] =
        [&analisadores::tipo::Tipo, &analisadores::integridade::Integridade, &analisadores::sistema::Sistema, &analisadores::origem::Zona];
    let mut laudo = analisar_com(&basicos, caminho)?;
    let motivo = match motivo {
        Interrupcao::Memoria => "a leitura do conteúdo pediu memória demais e foi encerrada",
        Interrupcao::Tempo => "a leitura do conteúdo passou do tempo e foi encerrada",
        Interrupcao::Quebra => "a leitura do conteúdo parou de forma inesperada",
    };
    let aviso = Fixo::compor(&[&motivo, &": metadados e conteúdo não foram examinados. Não leia a falta de alertas como limpo"]);
    laudo.falhas.insert(0, Falha::nova("Leitura do conteúdo", aviso));
    Ok(laudo)
}

/// O arquivo ainda é o mesmo? Mudado, apagado ou bloqueado no meio, o laudo do que foi
/// lido não se perde: sai com o aviso.
fn conferir_no_fim(amostra: &Amostra, laudo: &mut Laudo) {
    let descricao = match amostra.continua_igual() {
        Ok(true) => {
            laudo.inalterado = true;
            return;
        }
        Ok(false) => Fixo::from(
            "Outro programa alterou o conteúdo: os hashes e os dados deste laudo podem não corresponder ao mesmo arquivo. \
             Analise de novo antes de usar.",
        ),
        Err(_) => Fixo::from(
            "O arquivo foi apagado, movido ou bloqueado antes do fim da análise e não pôde ser relido: os dados são do que \
             foi lido, sem a conferência de que ele continuou igual.",
        ),
    };
    // Depois dos tetos, para nunca ser cortado, e na frente dos outros.
    laudo.alertas.insert(0, Alerta::novo(ARQUIVO_MUDOU, descricao));
}

fn analisar_com(analisadores: &[&dyn Analisador], caminho: &Path) -> Result<Laudo, Erro> {
    let amostra = Amostra::abrir(caminho)?;
    // Depois dos hashes, que leem o arquivo inteiro e nunca são cortados.
    prazo::iniciar(amostra.tamanho);
    let mut laudo = Laudo {
        versao_formato: VERSAO_FORMATO,
        regras_de_saida: REGRAS_DE_SAIDA,
        nome: amostra.nome(),
        caminho: caminho.display().to_string(),
        inalterado: false,
        alertas: Vec::new(),
        secoes: Vec::new(),
        falhas: Vec::new(),
        campos_brutos: Vec::new(),
        contradicoes: Vec::new(),
        cobertura: Vec::new(),
        ausencias: Vec::new(),
        linha_do_tempo: Vec::new(),
        cadeia: Vec::new(),
        lacunas: Vec::new(),
        filhos: Vec::new(),
    };
    rodar(analisadores, &amostra, &mut laudo);
    limites::aplicar_ao_laudo(&mut laudo);
    cruzamentos::aplicar(&mut laudo);
    conferir_no_fim(&amostra, &mut laudo);
    Ok(laudo)
}

fn rodar(analisadores: &[&dyn Analisador], amostra: &Amostra, laudo: &mut Laudo) {
    for analisador in analisadores {
        let falha = |erro: Erro| {
            let nome = analisador.nome();
            match erro {
                Erro::Analise { motivo, detalhe } => Falha { analisador: nome.into(), motivo, detalhe },
                outro => Falha::nova(nome, "o arquivo não pôde ser lido").com_detalhe(outro.to_string()),
            }
        };
        // Os leitores de formato são bibliotecas sobre conteúdo hostil: um panic nelas
        // vira falha deste analisador. Nada do que ele mexia é aproveitado depois.
        match catch_unwind(AssertUnwindSafe(|| analisador.analisar(amostra))) {
            Ok(Ok(Achados { mut dados, mut alertas, mut brutos, falhas, nao_se_aplica, filhos })) => {
                let situacao = match (falhas.is_empty(), nao_se_aplica) {
                    (false, _) => Situacao::Falhou,
                    (true, true) => Situacao::NaoSeAplica,
                    (true, false) => Situacao::Verificado,
                };
                cobrir(laudo, analisador.nome(), situacao);
                limites::aplicar(analisador.nome(), &mut dados, &mut alertas, &mut brutos);
                laudo.alertas.extend(alertas);
                laudo.filhos.extend(filhos);
                laudo.campos_brutos.extend(brutos);
                laudo.falhas.extend(falhas.into_iter().map(falha));
                let grupo = analisador.grupo().map(str::to_owned);
                if grupo.as_deref() == Some("ExifTool") {
                    tirar_repetidos(&laudo.secoes, &mut dados, &mut laudo.campos_brutos);
                }
                juntar(&mut laudo.secoes, Secao { tipo: analisador.secao(), grupo, dados });
            }
            Ok(Err(e)) => {
                cobrir(laudo, analisador.nome(), Situacao::Falhou);
                laudo.falhas.push(falha(e));
            }
            Err(_) => {
                cobrir(laudo, analisador.nome(), Situacao::Falhou);
                laudo.falhas.push(falha(Erro::analise("o leitor parou de forma inesperada neste arquivo")));
            }
        }
    }
}

fn cobrir(laudo: &mut Laudo, analisador: &'static str, situacao: Situacao) {
    laudo.cobertura.push(Cobertura { analisador: analisador.into(), situacao });
}

/// O que o ExifTool repete de um leitor próprio (mesmo rótulo e mesmo valor) sai da
/// tabela e fica no JSON. Valores que divergem ficam nas duas: a diferença é informação.
fn tirar_repetidos(secoes: &[Secao], dados: &mut Vec<Dado>, brutos: &mut Vec<CampoBruto>) {
    let ja_mostrado = |dado: &Dado| {
        secoes
            .iter()
            .filter(|s| s.tipo == TipoSecao::Metadados)
            .flat_map(|s| &s.dados)
            .any(|d| d.campo == dado.campo && d.valor.equivale(&dado.valor))
    };
    dados.retain(|dado| {
        let repetido = ja_mostrado(dado);
        if repetido {
            let campo = format!("{} ({})", dado.campo, dado.fonte);
            brutos.push(CampoBruto { grupo: "ExifTool, repetido".into(), campo, valor: dado.valor.to_string() });
        }
        !repetido
    });
}

/// Dois analisadores podem contribuir para a mesma seção.
pub(crate) fn juntar(secoes: &mut Vec<Secao>, nova: Secao) {
    if nova.dados.is_empty() {
        return;
    }
    match secoes.iter_mut().find(|s| s.tipo == nova.tipo && s.grupo == nova.grupo) {
        Some(secao) => secao.dados.extend(nova.dados),
        None => secoes.push(nova),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::Fixo;

    struct Quebrado;
    struct Falador;

    impl Analisador for Quebrado {
        fn nome(&self) -> &'static str {
            "quebrado"
        }
        fn secao(&self) -> TipoSecao {
            TipoSecao::Metadados
        }
        fn analisar(&self, _: &Amostra) -> Result<Achados, Erro> {
            panic!("de propósito")
        }
    }

    impl Analisador for Falador {
        fn nome(&self) -> &'static str {
            "falador"
        }
        fn secao(&self) -> TipoSecao {
            TipoSecao::Metadados
        }
        fn grupo(&self) -> Option<&'static str> {
            Some("Teste")
        }
        fn analisar(&self, _: &Amostra) -> Result<Achados, Erro> {
            let campo = |i| Fixo::compor(&[&"c", &i]);
            let dados = (0..limites::MAX_DADOS + 7).map(|i| Dado::indicio(campo(i), "v", "f")).collect();
            Ok(Achados { dados, falhas: vec![Erro::analise("faltou um pedaço")], ..Default::default() })
        }
    }

    #[test]
    fn panic_vira_falha_e_excesso_vira_aviso() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("a.txt");
        std::fs::write(&caminho, "abc").unwrap();
        let amostra = Amostra::abrir(&caminho).unwrap();
        let mut laudo = analisar(&caminho).unwrap();
        laudo.secoes.clear();
        laudo.alertas.clear();
        laudo.falhas.clear();

        rodar(&[&Quebrado, &Falador], &amostra, &mut laudo);

        let falhas: Vec<_> = laudo.falhas.iter().map(|f| (&*f.analisador, &*f.motivo)).collect();
        assert_eq!(falhas, [("quebrado", "o leitor parou de forma inesperada neste arquivo"), ("falador", "faltou um pedaço")]);
        assert_eq!(laudo.secoes.len(), 1);
        assert_eq!(laudo.secoes[0].grupo.as_deref(), Some("Teste"));
        assert_eq!(laudo.secoes[0].dados.len(), limites::MAX_DADOS);
        assert_eq!(laudo.alertas.len(), 1);
        assert!(laudo.alertas[0].descricao.contains("507"), "{}", laudo.alertas[0].descricao);
    }

    struct Exagerado;

    impl Analisador for Exagerado {
        fn nome(&self) -> &'static str {
            "exagerado"
        }
        fn secao(&self) -> TipoSecao {
            TipoSecao::Metadados
        }
        fn analisar(&self, _: &Amostra) -> Result<Achados, Erro> {
            // Quatro bytes por caractere, o pior caso em UTF-8.
            let texto = "𝄞".repeat(5000);
            Ok(Achados {
                dados: (0..600).map(|_| Dado::indicio("campo", texto.clone(), "fonte")).collect(),
                alertas: (0..60).map(|_| crate::Alerta::novo("título", "descrição").com_detalhe(texto.clone())).collect(),
                brutos: (0..1200).map(|_| CampoBruto { grupo: texto.clone(), campo: texto.clone(), valor: texto.clone() }).collect(),
                falhas: (0..300).map(|_| Erro::analise("motivo").em(texto.clone())).collect(),
                nao_se_aplica: false,
                filhos: (0..20)
                    .map(|_| crate::Filho {
                        dentro_de: None,
                        papel: "figura".into(),
                        nome: Some(texto.clone()),
                        tipo: "tipo".into(),
                        tamanho: 1,
                        sha256: "0".repeat(64),
                        dados: (0..70).map(|_| Dado::indicio("campo", texto.clone(), "fonte")).collect(),
                        incompleto: Vec::new(),
                    })
                    .collect(),
            })
        }
    }

    #[test]
    fn pior_caso_cabe_no_que_o_isolamento_aceita() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("a.txt");
        std::fs::write(&caminho, "abc").unwrap();
        let amostra = Amostra::abrir(&caminho).unwrap();
        let mut laudo = analisar(&caminho).unwrap();

        rodar(&[&Exagerado as &dyn Analisador; 12], &amostra, &mut laudo);
        limites::aplicar_ao_laudo(&mut laudo);

        let tamanho = laudo.para_json().unwrap().len();
        assert!(tamanho < 60 * 1024 * 1024, "{tamanho} bytes");
    }

    /// Faz o papel de outro programa gravando no arquivo no meio da análise.
    struct Intruso;

    impl Analisador for Intruso {
        fn nome(&self) -> &'static str {
            "intruso"
        }
        fn secao(&self) -> TipoSecao {
            TipoSecao::Metadados
        }
        fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
            std::fs::write(&amostra.caminho, "outro conteúdo").unwrap();
            Ok(Achados::default())
        }
    }

    #[test]
    fn arquivo_alterado_durante_a_analise_gera_alerta() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("a.txt");
        std::fs::write(&caminho, "abc").unwrap();
        let laudo = analisar_com(&[&Intruso], &caminho).unwrap();
        assert!(!laudo.inalterado);
        let titulos: Vec<_> = laudo.alertas.iter().map(|a| &*a.titulo).collect();
        assert_eq!(titulos, [ARQUIVO_MUDOU]);
    }

    struct Apagador;

    impl Analisador for Apagador {
        fn nome(&self) -> &'static str {
            "apagador"
        }

        fn secao(&self) -> TipoSecao {
            TipoSecao::Identificacao
        }

        fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
            std::fs::remove_file(&amostra.caminho).unwrap();
            Ok(Achados::default())
        }
    }

    /// Apagado no meio da análise: o que foi lido continua no laudo, com o aviso.
    #[test]
    fn arquivo_apagado_no_meio_nao_perde_o_laudo() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("some.txt");
        std::fs::write(&caminho, "x").unwrap();
        let laudo = analisar_com(&[&analisadores::integridade::Integridade, &Apagador], &caminho).unwrap();
        assert!(!laudo.inalterado);
        assert_eq!(laudo.alertas[0].titulo, ARQUIVO_MUDOU);
        assert!(laudo.alertas[0].descricao.to_string().contains("apagado, movido ou bloqueado"));
        assert!(laudo.secoes.iter().flat_map(|s| &s.dados).any(|d| d.campo == "SHA-256"));
    }
}
