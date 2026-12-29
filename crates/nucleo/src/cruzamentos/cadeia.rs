//! A história do arquivo em frases simples, na ordem em que as coisas acontecem a um
//! documento: feito, gravado de novo, assinado, baixado, guardado. Cada frase vem de um
//! modelo, com a fonte, o peso e o que ela não mostra; o que falta é dito. Não há veredito.

use crate::deste_computador::{
    ABERTURA_NAO_PROCURADA, CONSULTA_DE_ATALHOS, CONSULTA_DE_IMPRESSAO, FONTE_ATALHO, FONTE_IMPRESSAO, FONTE_LISTA_DE_ATALHOS,
    FONTE_LIXEIRA, IMPRESSAO_NAO_PROCURADA, ITENS_RECENTES, SEM_ABERTURA, SEM_CONSULTA, SEM_ENVIO, SEM_IMPRESSAO, SEM_RASTREIO,
};
use crate::{Dado, Data, Etapa, Fixo, Laudo, Passo, Peso, TipoSecao, Valor};

pub(super) struct Cadeia {
    pub passos: Vec<Passo>,
    pub lacunas: Vec<Fixo>,
}

pub(super) fn montar(laudo: &Laudo) -> Cadeia {
    let mut cadeia = Cadeia { passos: Vec::new(), lacunas: Vec::new() };
    feito(laudo, &mut cadeia);
    gravado_de_novo(laudo, &mut cadeia);
    revisado(laudo, &mut cadeia);
    assinado(laudo, &mut cadeia);
    entregue(laudo, &mut cadeia);
    baixado(laudo, &mut cadeia);
    guardado(laudo, &mut cadeia);
    deste_computador(laudo, &mut cadeia);
    cadeia
}

/// Os passos do que este computador guarda, e o que continua sem se saber: dizer evita que
/// o silêncio pareça resposta.
fn deste_computador(laudo: &Laudo, cadeia: &mut Cadeia) {
    let origem = |fonte: &[&str]| -> Vec<&Dado> { na_secao(laudo, TipoSecao::Origem).filter(|d| fonte.contains(&&*d.fonte)).collect() };
    let consultou = |campo: &str| na_secao(laudo, TipoSecao::Origem).any(|d| d.campo == *campo);
    let forte = |dados: &[&Dado]| dados.iter().any(|d| d.valor.to_string().starts_with("Mesmo caminho"));
    let datas = |dados: &[&Dado]| dados.iter().filter_map(|d| data_de(d)).min_by_key(|d| d.local);

    let abertos = origem(&[FONTE_ATALHO, FONTE_LISTA_DE_ATALHOS]);
    if !abertos.is_empty() {
        let (frase, peso) = if forte(&abertos) {
            ("Um atalho deste computador mostra que o arquivo, neste caminho, foi aberto aqui", Peso::IndicioForte)
        } else {
            ("Um atalho deste computador mostra um arquivo com o mesmo nome e tamanho aberto aqui", Peso::IndicioFraco)
        };
        let mut p = passo(Etapa::Aberto, frase, FONTE_ATALHO, peso, "Abrir não é copiar nem enviar, e o atalho não diz quem abriu");
        p.quando = datas(&abertos);
        cadeia.passos.push(p);
    }
    let impressos = origem(&[FONTE_IMPRESSAO]);
    if !impressos.is_empty() {
        let mut p = passo(
            Etapa::Impresso,
            "O registro de impressão mostra um documento com este nome impresso aqui",
            FONTE_IMPRESSAO,
            Peso::IndicioFraco,
            "Quem estava usando o computador, nem se o conteúdo impresso era este",
        );
        p.quando = datas(&impressos);
        cadeia.passos.push(p);
    }
    let excluidos = origem(&[FONTE_LIXEIRA]);
    if !excluidos.is_empty() {
        let (frase, peso) = if forte(&excluidos) {
            ("A Lixeira registra que o arquivo deste caminho foi apagado", Peso::IndicioForte)
        } else {
            ("A Lixeira registra um arquivo com o mesmo nome e tamanho apagado", Peso::IndicioFraco)
        };
        let mut p = passo(Etapa::Excluido, frase, FONTE_LIXEIRA, peso, "Quem apagou, nem se ele foi copiado antes");
        p.quando = datas(&excluidos);
        cadeia.passos.push(p);
    }

    let (atalhos, impressao) = (consultou(CONSULTA_DE_ATALHOS), consultou(CONSULTA_DE_IMPRESSAO));
    if !atalhos && !impressao {
        cadeia.lacunas.push(SEM_CONSULTA.into());
        return;
    }
    if abertos.is_empty() {
        let procurada = if consultou(ITENS_RECENTES) { SEM_RASTREIO } else { SEM_ABERTURA };
        cadeia.lacunas.push(if atalhos { procurada } else { ABERTURA_NAO_PROCURADA }.into());
    }
    if impressos.is_empty() {
        cadeia.lacunas.push(if impressao { SEM_IMPRESSAO } else { IMPRESSAO_NAO_PROCURADA }.into());
    }
    cadeia.lacunas.push(SEM_ENVIO.into());
}

fn metadados(laudo: &Laudo) -> impl Iterator<Item = &Dado> {
    laudo.secoes.iter().filter(|s| s.tipo == TipoSecao::Metadados).flat_map(|s| &s.dados)
}

fn na_secao(laudo: &Laudo, tipo: TipoSecao) -> impl Iterator<Item = &Dado> {
    laudo.secoes.iter().filter(move |s| s.tipo == tipo).flat_map(|s| &s.dados)
}

fn data_de(dado: &Dado) -> Option<Data> {
    match dado.valor {
        Valor::Data { data } => Some(data),
        _ => None,
    }
}

/// O primeiro dado com um destes nomes, como "campo: valor".
fn declarado(laudo: &Laudo, campos: &[&str]) -> Vec<String> {
    campos.iter().filter_map(|campo| metadados(laudo).find(|d| d.campo == *campo)).map(|d| format!("{}: {}", d.campo, d.valor)).collect()
}

fn passo(etapa: Etapa, frase: impl Into<Fixo>, fonte: impl Into<Fixo>, peso: Peso, nao_mostra: &'static str) -> Passo {
    Passo { etapa, frase: frase.into(), detalhe: None, quando: None, fonte: fonte.into(), peso, nao_mostra: nao_mostra.into() }
}

fn feito(laudo: &Laudo, cadeia: &mut Cadeia) {
    let criacao = metadados(laudo)
        .filter(|d| matches!(&*d.campo, "Data de criação" | "Capturado em" | "Data declarada pelo remetente"))
        .filter_map(|d| Some((d, data_de(d)?)))
        .min_by_key(|(_, data)| data.local);
    let quem = declarado(laudo, &["Autor", "Programa de origem", "Programa", "Produtor", "Fabricante da câmera", "Câmera"]);
    let (frase, fonte, quando) = match criacao {
        Some((dado, data)) if dado.campo == "Data declarada pelo remetente" => {
            ("O e-mail declara quando foi escrito", dado.fonte.clone(), Some(data))
        }
        Some((dado, data)) if dado.campo == "Capturado em" => ("A imagem declara quando foi capturada", dado.fonte.clone(), Some(data)),
        Some((dado, data)) => ("O arquivo declara quando foi criado", dado.fonte.clone(), Some(data)),
        None if !quem.is_empty() => ("O arquivo declara quem ou o que o fez, sem dizer quando", "Metadados do arquivo".into(), None),
        None => {
            cadeia.lacunas.push("Não há registro de quando nem com o que o arquivo foi feito".into());
            return;
        }
    };
    let mut novo = passo(
        Etapa::Feito,
        frase,
        fonte,
        Peso::IndicioFraco,
        "Quem fez de fato: esses campos são preenchidos pelo programa e qualquer pessoa pode mudá-los",
    );
    novo.quando = quando;
    novo.detalhe = (!quem.is_empty()).then(|| quem.join("; "));
    cadeia.passos.push(novo);
}

fn gravado_de_novo(laudo: &Laudo, cadeia: &mut Cadeia) {
    let versoes = metadados(laudo).find(|d| d.campo == "Versões recuperadas").map(|d| d.valor.clone());
    let modificacao = metadados(laudo)
        .filter(|d| d.campo == "Data de modificação")
        .filter_map(|d| Some((d, data_de(d)?)))
        .max_by_key(|(_, data)| data.local);
    let criacao = cadeia.passos.first().and_then(|p| p.quando);
    let mut novo = match (versoes, modificacao) {
        (Some(Valor::Numero { numero }), _) => passo(
            Etapa::GravadoDeNovo,
            Fixo::compor(&[&"O arquivo foi gravado mais de uma vez: há ", &numero, &" versões dentro dele"]),
            "Gravações acrescentadas ao PDF",
            Peso::Fato,
            "Quem gravou, nem por quê: assinar ou preencher um formulário também grava de novo",
        ),
        (_, Some((dado, data))) if criacao.is_some_and(|c| data.local > c.local) => passo(
            Etapa::GravadoDeNovo,
            "O arquivo declara ter sido modificado depois de criado",
            dado.fonte.clone(),
            Peso::IndicioFraco,
            "O que mudou, nem se a data está certa",
        ),
        _ => return,
    };
    novo.quando = modificacao.map(|(_, data)| data);
    cadeia.passos.push(novo);
}

/// Revisões e comentários que um documento do Office guarda.
fn revisado(laudo: &Laudo, cadeia: &mut Cadeia) {
    const DATAS: &[&str] = &["Primeira alteração controlada", "Última alteração controlada", "Primeiro comentário", "Último comentário"];
    let ultima =
        metadados(laudo).filter(|d| DATAS.contains(&&*d.campo)).filter_map(|d| Some((d, data_de(d)?))).max_by_key(|(_, data)| data.local);
    let Some((dado, data)) = ultima else { return };
    let mut novo = passo(
        Etapa::GravadoDeNovo,
        "O documento guarda o registro de revisões ou comentários",
        dado.fonte.clone(),
        Peso::IndicioFraco,
        "Quem revisou de fato, nem se a data está certa: o nome e o relógio são os do programa de quem editou",
    );
    novo.quando = Some(data);
    cadeia.passos.push(novo);
}

/// A chegada do e-mail, pelo registro do último servidor ou do Outlook.
fn entregue(laudo: &Laudo, cadeia: &mut Cadeia) {
    const ENTREGA: &[&str] = &["Entrega registrada pelo servidor", "Entrega registrada pelo Outlook"];
    let Some((dado, data)) = metadados(laudo).filter(|d| ENTREGA.contains(&&*d.campo)).find_map(|d| Some((d, data_de(d)?))) else {
        return;
    };
    let mut novo = passo(
        Etapa::Entregue,
        "O registro diz quando a mensagem foi entregue ao destinatário",
        dado.fonte.clone(),
        Peso::IndicioForte,
        "Que o destinatário a abriu, nem que este arquivo não foi editado depois de salvo",
    );
    novo.quando = Some(data);
    cadeia.passos.push(novo);
}

fn assinado(laudo: &Laudo, cadeia: &mut Cadeia) {
    let conferencias: Vec<&Dado> =
        metadados(laudo).filter(|d| d.campo.starts_with("Assinatura ") && d.campo.ends_with(": conferência")).collect();
    if conferencias.is_empty() {
        return;
    }
    let falhou = metadados(laudo).any(|d| {
        d.campo.starts_with("Assinatura ")
            && (d.valor.to_string().starts_with("NÃO confere") || d.valor.to_string().starts_with("ALTERADOS"))
    });
    let todas = conferencias.iter().all(|d| d.valor.to_string().starts_with("Confere"));
    let frase = if falhou {
        "O arquivo tem uma assinatura digital que não confere com ele"
    } else if todas {
        "O arquivo tem assinatura digital que confere com o certificado que veio nele"
    } else {
        "O arquivo tem assinatura digital que o app não conseguiu conferir"
    };
    let mut novo = passo(
        Etapa::Assinado,
        frase,
        "Conferência da assinatura digital",
        if todas || falhou { Peso::Fato } else { Peso::IndicioFraco },
        "Quem assinou de fato: a cadeia do certificado e a revogação não são verificadas",
    );
    novo.quando = metadados(laudo)
        .find(|d| d.campo.starts_with("Assinatura ") && d.campo.ends_with(": hora declarada pelo assinador"))
        .and_then(data_de);
    let titulares: Vec<String> = metadados(laudo)
        .filter(|d| d.campo.starts_with("Assinatura ") && d.campo.ends_with(": titular do certificado"))
        .map(|d| d.valor.to_string())
        .collect();
    novo.detalhe = (!titulares.is_empty()).then(|| titulares.join("; "));
    cadeia.passos.push(novo);
}

fn baixado(laudo: &Laudo, cadeia: &mut Cadeia) {
    let origem: Vec<&Dado> = na_secao(laudo, TipoSecao::Origem).collect();
    let correspondencia = origem
        .iter()
        .find(|d| d.campo.starts_with("Download ") && d.campo.ends_with(": correspondência"))
        .and_then(|d| Some((d.campo.split_once(':')?.0, d.valor.to_string().contains("forte"))));
    let do_navegador = |numero: &str, campo: &str| origem.iter().find(|d| *d.campo == format!("{numero}: {campo}")).copied();
    let marca = origem.iter().find(|d| d.campo == "Endereço de onde veio").copied();
    let zona_externa = origem.iter().any(|d| d.campo == "Zona de origem" && d.valor.to_string().starts_with('3'));

    let mut novo = if let Some((numero, forte)) = correspondencia {
        let mut p = passo(
            Etapa::Baixado,
            if forte {
                "O histórico de um navegador registra o download deste arquivo, neste caminho"
            } else {
                "O histórico de um navegador registra o download de um arquivo com o mesmo nome e tamanho"
            },
            "Histórico do navegador",
            if forte { Peso::IndicioForte } else { Peso::IndicioFraco },
            "Que o conteúdo não mudou depois, nem quem estava usando o computador",
        );
        p.quando = do_navegador(numero, "início").and_then(data_de);
        p.detalhe = do_navegador(numero, "baixado de").map(|d| d.valor.to_string());
        p
    } else if marca.is_some() || zona_externa {
        let mut p = passo(
            Etapa::Baixado,
            "A marca do Windows diz que o arquivo veio da internet",
            "Fluxo Zone.Identifier do NTFS",
            Peso::IndicioFraco,
            "De onde veio de verdade: qualquer programa pode escrever essa marca",
        );
        p.detalhe = marca.map(|d| d.valor.to_string());
        p
    } else {
        cadeia.lacunas.push("Não há registro de onde o arquivo veio".into());
        return;
    };
    if novo.detalhe.as_deref() == Some("") {
        novo.detalhe = None;
    }
    cadeia.passos.push(novo);
}

fn guardado(laudo: &Laudo, cadeia: &mut Cadeia) {
    let Some(criado) = na_secao(laudo, TipoSecao::Sistema).find(|d| d.campo == "Criado em") else { return };
    let mut novo = passo(
        Etapa::Guardado,
        "Esta cópia existe neste disco desde",
        "Sistema de arquivos, sobre esta cópia",
        Peso::IndicioFraco,
        "Quando o conteúdo foi feito: copiar, extrair ou restaurar um arquivo muda essa data",
    );
    novo.quando = data_de(criado);
    cadeia.passos.push(novo);
}

#[cfg(test)]
mod testes;
