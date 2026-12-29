//! O que do laudo vai para a IA: sem o que é só do app e dentro de um teto que ela
//! consiga ler. Identificação, hashes e a contagem de alertas e falhas sempre vão.

use nucleo::{Laudo, TipoSecao, Valor};
use serde_json::{Value, json};

use crate::resposta;

/// Bytes em UTF-8 da resposta inteira, já escapada. Com 51,9 KB o Claude Code recusou.
pub(crate) const TETO: usize = 24_000;
/// Dados por seção, caracteres por texto e alertas (e falhas), do mais folgado ao mais curto.
const NIVEIS: [(usize, usize, usize); 6] =
    [(usize::MAX, usize::MAX, usize::MAX), (60, 400, 20), (20, 200, 10), (8, 120, 5), (3, 80, 3), (0, 80, 0)];

/// A resposta marcada como dado não confiável, com no máximo [`TETO`] bytes.
pub(crate) fn para_ia(completo: Laudo) -> Result<String, nucleo::Erro> {
    para_ia_com(completo, None)
}

/// Como [`para_ia`], com uma nota do programa dentro da resposta, sob o mesmo teto.
pub(crate) fn para_ia_com(completo: Laudo, nota: Option<&str>) -> Result<String, nucleo::Erro> {
    // Os campos brutos podem trazer trechos do documento: vai só quantos são. O resto do
    // que não pode sair o nucleo tira.
    let brutos = completo.campos_brutos.len();
    let laudo = completo.para_fora();
    let totais = Totais { alertas: laudo.alertas.len(), falhas: laudo.falhas.len(), contradicoes: laudo.contradicoes.len() };
    for (dados, letras, avisos) in NIVEIS {
        let mut enxuto = laudo.clone();
        let cortes = cortar(&mut enxuto, dados, letras, avisos);
        let mut valor: Value = serde_json::from_str(&enxuto.para_json()?)?;
        if let Some(nota) = nota {
            valor["laudo_guardado"] = json!(nota);
        }
        if brutos > 0 {
            valor["campos_brutos"] = json!(format!("{brutos} campos brutos só no app"));
        }
        if let Some(cortes) = cortes {
            valor["cortes"] = json!(cortes);
            totais.acrescentar(&mut valor);
        }
        let texto = resposta::nao_confiavel(&serde_json::to_string_pretty(&valor)?);
        if texto.len() <= TETO {
            return Ok(texto);
        }
    }
    Ok(minimo(&laudo, &totais, nota))
}

/// Quanto o laudo tinha, para quem só recebe uma parte.
struct Totais {
    alertas: usize,
    falhas: usize,
    contradicoes: usize,
}

impl Totais {
    fn acrescentar(&self, valor: &mut Value) {
        valor["alertas_no_total"] = json!(self.alertas);
        valor["falhas_no_total"] = json!(self.falhas);
        valor["contradicoes_no_total"] = json!(self.contradicoes);
    }
}

/// O que sempre cabe: quem é o arquivo e quanto há para ver no app.
fn minimo(laudo: &Laudo, totais: &Totais, nota: Option<&str>) -> String {
    let curto = |texto: &str| texto.chars().take(80).collect::<String>();
    // Os hashes primeiro: são poucos dados, mesmo num laudo com milhares de seções.
    let dados = |tipo| laudo.secoes.iter().filter(move |s| s.tipo == tipo).flat_map(|s| &s.dados).take(6);
    let essenciais: Vec<Value> = dados(TipoSecao::Integridade)
        .chain(dados(TipoSecao::Identificacao))
        .map(|d| json!({ "campo": curto(&d.campo), "valor": curto(&d.valor.to_string()), "certeza": d.certeza }))
        .collect();
    let mut valor = json!({
        "nome": curto(&laudo.nome),
        "inalterado": laudo.inalterado,
        "dados": essenciais,
        "cortes": "o laudo não coube; o resto está no app",
    });
    totais.acrescentar(&mut valor);
    if let Some(nota) = nota {
        valor["laudo_guardado"] = json!(nota);
    }
    resposta::nao_confiavel(&valor.to_string())
}

/// Encurta o laudo e devolve o aviso do que ficou de fora. Identificação e integridade
/// são curtas por natureza e não perdem dados. Os títulos, campos e fontes são texto do
/// programa, curtos; o que pode crescer são os valores, os nomes e a quantidade de itens.
fn cortar(laudo: &mut Laudo, dados: usize, letras: usize, avisos: usize) -> Option<String> {
    let (mut fora_dados, mut fora_textos) = (0, 0);
    let mut encurtar = |texto: &mut String| {
        if let Some((fim, _)) = texto.char_indices().nth(letras) {
            texto.truncate(fim);
            texto.push('…');
            fora_textos += 1;
        }
    };
    let fora_avisos = laudo.alertas.len().saturating_sub(avisos)
        + laudo.falhas.len().saturating_sub(avisos)
        + laudo.contradicoes.len().saturating_sub(avisos);
    laudo.alertas.truncate(avisos);
    laudo.falhas.truncate(avisos);
    laudo.contradicoes.truncate(avisos);
    // Cobertura e ausências são o primeiro a sair quando falta espaço.
    if avisos < 10 {
        fora_dados += laudo.cobertura.len() + laudo.ausencias.len();
        laudo.cobertura.clear();
        laudo.ausencias.clear();
    }
    // A linha do tempo repete datas das seções: perde as do meio, e ficam as pontas.
    let marcos = laudo.linha_do_tempo.len();
    if marcos > dados {
        laudo.linha_do_tempo.drain(dados.div_ceil(2)..marcos - dados / 2);
        fora_dados += marcos - dados;
    }
    // O nome e o caminho também são texto de fora; o hash continua inteiro.
    encurtar(&mut laudo.nome);
    encurtar(&mut laudo.caminho);
    for contradicao in &mut laudo.contradicoes {
        fora_dados += contradicao.evidencias.len().saturating_sub(dados.max(2));
        contradicao.evidencias.truncate(dados.max(2));
    }
    // Os arquivos de dentro seguem os mesmos tetos das seções.
    fora_dados += laudo.filhos.iter().skip(dados).map(|f| 1 + f.dados.len()).sum::<usize>();
    laudo.filhos.truncate(dados);
    for filho in &mut laudo.filhos {
        fora_dados += filho.dados.len().saturating_sub(dados);
        filho.dados.truncate(dados);
    }
    for secao in &mut laudo.secoes {
        if !matches!(secao.tipo, TipoSecao::Identificacao | TipoSecao::Integridade) {
            fora_dados += secao.dados.len().saturating_sub(dados);
            secao.dados.truncate(dados);
        }
        if let Some(grupo) = &mut secao.grupo {
            encurtar(grupo);
        }
    }
    let de_dentro = laudo.filhos.iter_mut().flat_map(|f| &mut f.dados);
    let valores = laudo.contradicoes.iter_mut().flat_map(|c| &mut c.evidencias).chain(de_dentro);
    for dado in laudo.secoes.iter_mut().flat_map(|s| &mut s.dados).chain(valores) {
        if let Valor::Texto(texto) = &mut dado.valor {
            encurtar(texto);
        }
    }
    laudo.secoes.retain(|s| !s.dados.is_empty());
    (fora_dados + fora_avisos + fora_textos > 0).then(|| {
        format!(
            "{fora_dados} dados, {fora_avisos} alertas, falhas ou contradições e {fora_textos} textos cortados para caber; o laudo completo está no app"
        )
    })
}

#[cfg(test)]
mod testes {
    use nucleo::{Alerta, Certeza, Contradicao, Dado, Data, Fixo, Forca, Marco, Secao};

    use super::*;

    fn dado(campo: &'static str, valor: String) -> Dado {
        Dado { campo: campo.into(), valor: Valor::Texto(valor), fonte: "teste".into(), certeza: Certeza::Indicio, liberado: true }
    }

    fn marco(segundos: i64) -> Marco {
        let fuso = jiff::tz::Offset::UTC;
        let data = Data { local: fuso.to_datetime(jiff::Timestamp::from_second(segundos).unwrap()), fuso: Some(fuso) };
        Marco {
            quando: data,
            mais_cedo: data,
            mais_tarde: data,
            o_que: "Data de criação".into(),
            fonte: "teste".into(),
            do_sistema: false,
            certeza: Certeza::Indicio,
            contradito: false,
        }
    }

    fn laudo(linhas: usize, tamanho: usize, alertas: usize) -> Laudo {
        let secao = |tipo, dados| Secao { tipo, grupo: None, dados };
        let muitas =
            |nome: &'static str| (0..linhas).map(|i| Dado { campo: Fixo::compor(&[&nome, &i]), ..dado("", "v".repeat(tamanho)) }).collect();
        Laudo {
            versao_formato: 3,
            regras_de_saida: nucleo::REGRAS_DE_SAIDA,
            nome: "a.json".into(),
            caminho: r"C:\p\a.json".into(),
            inalterado: true,
            alertas: (0..alertas)
                .map(|i| {
                    // O detalhe é o que veio do arquivo: não vai, seja do tamanho que for.
                    Alerta::novo(Fixo::compor(&[&"alerta ", &i]), "descrição do alerta").com_detalhe("d".repeat(tamanho))
                })
                .collect(),
            secoes: vec![
                secao(TipoSecao::Integridade, vec![dado("SHA-256", "a".repeat(64))]),
                secao(TipoSecao::Sistema, muitas("disco ")),
                secao(TipoSecao::Origem, muitas("origem ")),
                secao(TipoSecao::Metadados, muitas("campo ")),
            ],
            falhas: Vec::new(),
            campos_brutos: Vec::new(),
            contradicoes: Vec::new(),
            cobertura: Vec::new(),
            ausencias: Vec::new(),
            linha_do_tempo: (1..=linhas.min(200)).map(|i| marco(i64::try_from(i).unwrap())).collect(),
            cadeia: Vec::new(),
            lacunas: Vec::new(),
            filhos: Vec::new(),
        }
    }

    fn json_de(texto: &str) -> Value {
        serde_json::from_str(texto.split_once("\">\n").unwrap().1.rsplit_once("\n</").unwrap().0).unwrap()
    }

    #[test]
    fn muitos_arquivos_de_dentro_sao_cortados_sem_perder_o_resto() {
        let mut l = laudo(2, 10, 1);
        let filho = nucleo::Filho {
            dentro_de: None,
            papel: "Anexo".into(),
            nome: None,
            tipo: "PDF".into(),
            tamanho: 1,
            sha256: "f".repeat(64),
            dados: (0..10).map(|_| dado("Programa", "v".repeat(100))).collect(),
            incompleto: Vec::new(),
        };
        l.filhos = vec![filho; 200];
        let texto = para_ia(l).unwrap();
        let valor = json_de(&texto);
        assert!(texto.len() <= TETO && valor["secoes"].as_array().is_some_and(|s| !s.is_empty()), "{texto}");
        let filhos = valor["filhos"].as_array().unwrap().len();
        assert!(filhos > 0 && filhos < 200, "{filhos}");
    }

    #[test]
    fn a_linha_do_tempo_perde_o_meio_e_mantem_as_pontas() {
        let mut l = laudo(0, 0, 0);
        l.linha_do_tempo = (1..=200).map(marco).collect();
        assert!(cortar(&mut l, 60, 400, 20).unwrap().starts_with("140 dados"));
        let quando: Vec<_> = l.linha_do_tempo.iter().map(|m| m.quando).collect();
        assert_eq!((quando.len(), quando[0], quando[59]), (60, marco(1).quando, marco(200).quando));
    }

    #[test]
    fn cabe_no_teto_em_bytes_e_mantem_o_essencial() {
        for (linhas, tamanho, alertas) in [(600, 10, 0), (5_000, 1_000, 0), (3, 500_000, 0), (10_000, 10, 5_000), (0, 100_000, 30)] {
            let mut l = laudo(linhas, tamanho, alertas);
            // Cada invisível ocupa 12 bytes depois de escapado.
            l.nome = "\u{e0041}".repeat(5_000);
            let texto = para_ia(l).unwrap();
            assert!(texto.len() <= TETO, "{linhas} {tamanho} {alertas}: {}", texto.len());
            let valor = json_de(&texto);
            assert!(texto.contains(&"a".repeat(64)), "sem o hash");
            assert!(!texto.contains(&"d".repeat(100)), "o detalhe saiu");
            assert!(valor["cortes"].is_string());
            assert_eq!(valor["alertas_no_total"], alertas);
        }
    }

    #[test]
    fn muitas_contradicoes_tambem_cabem() {
        let mut l = laudo(1, 10, 0);
        let contradicao = Contradicao {
            regra: "r".into(),
            titulo: "t".into(),
            evidencias: (0..50).map(|_| dado("campo", "v".repeat(300))).collect(),
            explicacao: "e".into(),
            forca: Forca::Media,
        };
        l.contradicoes = vec![contradicao; 400];
        let texto = para_ia(l).unwrap();
        assert!(texto.len() <= TETO && texto.contains(&"a".repeat(64)));
        assert_eq!(json_de(&texto)["contradicoes_no_total"], 400);
    }

    #[test]
    fn laudo_que_nem_cortado_cabe_ainda_tem_hash() {
        let mut l = laudo(0, 10, 0);
        l.secoes.extend((0..2_000).map(|_| Secao { tipo: TipoSecao::Identificacao, grupo: None, dados: vec![dado("t", "x".into())] }));
        let texto = para_ia(l).unwrap();
        assert!(texto.len() <= TETO && texto.contains(&"a".repeat(64)), "{}", texto.len());
    }

    #[test]
    fn laudo_pequeno_vai_inteiro() {
        let valor = json_de(&para_ia(laudo(3, 10, 1)).unwrap());
        assert!(valor.get("cortes").is_none() && valor["secoes"][3]["dados"].as_array().unwrap().len() == 3);
    }

    #[test]
    fn o_que_nao_foi_liberado_fica_no_app() {
        let mut l = laudo(2, 10, 0);
        l.secoes[3].dados[1] = Dado { liberado: false, ..dado("campo 1", "https://exemplo/?token=segredo".into()) };
        let texto = para_ia(l).unwrap();
        assert!(!texto.contains("segredo"));
        let dados = &json_de(&texto)["secoes"][3]["dados"];
        assert_eq!((&dados[0]["valor"], &dados[1]["valor"]), (&json!("v".repeat(10)), &json!("omitido: só no app")));
    }
}
