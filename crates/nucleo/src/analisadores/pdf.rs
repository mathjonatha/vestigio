//! PDF: o que o documento declara (Info e XMP) e o que a estrutura mostra.

use std::io::{self, Read};

use lopdf::{DecompressError, Dictionary, Document, Object, Stream, decode_text_string};

use super::pdf_assinatura::{self, Conferencia, Formato};
use super::pdf_documento::{Carregado, MAX_ARQUIVO, cabecalho, do_arquivo};
use super::pdf_estrutura::{Assinatura, Estrutura, examinar};
use super::{Achados, Analisador};
use crate::amostra::{Amostra, Fonte};
use crate::{Alerta, CampoBruto, Dado, Erro, Fixo, TipoSecao, Valor, datas, xml};

pub(crate) struct Pdf;

const MAX_XMP: usize = 4 * 1024 * 1024;

const FONTE: &str = "Estrutura do PDF";
const MAX_ASSINATURAS: usize = 10;
pub(crate) const ALERTA_REGRAVADO: &str = "O PDF parece ter sido gravado mais de uma vez";
const INFO: &str = "PDF, dicionário Info";
const XMP: &str = "PDF, pacote XMP";

impl Analisador for Pdf {
    fn nome(&self) -> &'static str {
        "PDF"
    }

    fn secao(&self) -> TipoSecao {
        TipoSecao::Metadados
    }

    fn grupo(&self) -> Option<&'static str> {
        Some("PDF")
    }

    fn analisar(&self, amostra: &Amostra) -> Result<Achados, Erro> {
        let Some(versao) = cabecalho(&amostra.inicio) else { return Ok(Achados::nao_se_aplica()) };
        let carregado = do_arquivo(amostra);
        let mut achados = ler(amostra.abrir_leitura(), amostra.tamanho, &versao, carregado, MAX_ARQUIVO)?;
        // No arquivo aberto direto quem confere é o leitor de C2PA.
        if amostra.metadados.is_some() {
            achados.falhas.retain(|f| !f.to_string().contains(C2PA_SEM_CONFERIR));
        }
        Ok(achados)
    }
}

const C2PA_SEM_CONFERIR: &str = "o PDF traz credenciais C2PA, que só são conferidas se ele for aberto sozinho";

fn ler(
    fonte: io::Result<Box<dyn Fonte>>,
    tamanho: u64,
    versao: &str,
    carregado: Option<&Carregado>,
    max_arquivo: u64,
) -> Result<Achados, Erro> {
    let leitura = |e: io::Error| Erro::analise("o PDF não pôde ser lido").em(e.to_string());
    let mut achados = Achados::default();
    if !versao.is_empty() {
        // Só algarismos e pontos, conferido em `cabecalho`.
        achados.dados.push(Dado::fato("Versão do PDF", versao.to_owned(), "Cabeçalho do arquivo").liberar());
    }
    revisoes(fonte.map_err(leitura)?, &mut achados).map_err(leitura)?;

    if tamanho > max_arquivo {
        achados.falhas.push(Erro::analise(Fixo::compor(&[
            &"o arquivo passa de ",
            &max_arquivo,
            &" bytes: só o cabeçalho e as marcas de fim foram lidos",
        ])));
        return Ok(achados);
    }
    let carregado = carregado.ok_or_else(|| Erro::analise("o PDF não pôde ser lido"))?;
    match &carregado.documento {
        Ok((documento, cortado)) => {
            if *cortado {
                achados
                    .falhas
                    .push(Erro::analise("parte do PDF não foi lida: um bloco de objetos, depois de descompactado, passa do limite"));
            }
            conteudo(documento, &carregado.bytes, &mut achados);
        }
        Err(e) => {
            let motivo = Fixo::compor(&[&"a estrutura do PDF não pôde ser lida: ", &motivo(e)]);
            achados.falhas.push(Erro::analise(motivo));
        }
    }
    Ok(achados)
}

/// O que dizer ao usuário: as mensagens da biblioteca são em inglês e para quem programa.
fn motivo(erro: &lopdf::Error) -> &'static str {
    use lopdf::Error;
    match erro {
        Error::Decompress(DecompressError::MemoryLimitExceeded { .. }) => "um trecho, depois de descompactado, passa do limite de tamanho",
        Error::Decompress(_) => "os dados compactados estão corrompidos",
        Error::Unimplemented(_) => "o PDF usa um recurso que o app não lê",
        Error::Decryption(_) => "a criptografia do PDF não pôde ser aberta",
        Error::IO(_) => "houve um erro de leitura",
        _ => "o arquivo está corrompido ou incompleto",
    }
}

/// Um fluxo sem o filtro `Crypt` de identidade, que não cifra nada e a biblioteca não
/// conhece. É como um PDF cifrado deixa o XMP legível.
fn sem_filtro_nulo(fluxo: &Stream) -> Stream {
    let mut fluxo = fluxo.clone();
    let identidade = fluxo
        .dict
        .get(b"DecodeParms")
        .and_then(Object::as_dict)
        .and_then(|p| p.get(b"Name"))
        .and_then(Object::as_name)
        .map_or(true, |nome| nome == b"Identity");
    let Ok(filtros) = fluxo.filters() else { return fluxo };
    if identidade && filtros.contains(&b"Crypt".as_slice()) {
        let resto: Vec<Object> = filtros.into_iter().filter(|f| *f != b"Crypt").map(|f| Object::Name(f.to_vec())).collect();
        if resto.is_empty() {
            fluxo.dict.remove(b"Filter");
        } else {
            fluxo.dict.set("Filter", resto);
        }
    }
    fluxo
}

/// Conta as marcas `%%EOF`: cada gravação incremental deixa uma.
fn revisoes(mut arquivo: impl Read, achados: &mut Achados) -> io::Result<()> {
    const MARCA: &[u8] = b"%%EOF";
    let mut bloco = vec![0; 1024 * 1024];
    let (mut guardado, mut marcas, mut linearizado, mut primeiro) = (0, 0i64, false, true);
    loop {
        let lido = match arquivo.read(&mut bloco[guardado..]) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        let total = guardado + lido;
        if primeiro {
            linearizado = bloco[..total.min(1024)].windows(11).any(|j| j == b"/Linearized");
            primeiro = false;
        }
        marcas += bloco[..total].windows(MARCA.len()).filter(|j| *j == MARCA).count() as i64;
        // O fim do bloco volta ao início, para uma marca cortada ao meio ser achada.
        guardado = total.min(MARCA.len() - 1);
        bloco.copy_within(total - guardado..total, 0);
    }

    achados.dados.push(Dado::fato("Marcas de fim (%%EOF)", Valor::Numero { numero: marcas }, "Conteúdo do arquivo"));
    // O PDF linearizado (para a web) tem duas marcas sem ter sido regravado.
    let revisoes = marcas - i64::from(linearizado);
    if revisoes > 1 {
        achados.dados.push(Dado::indicio("Revisões", Valor::Numero { numero: revisoes }, "Contagem das marcas de fim"));
        let descricao = Fixo::compor(&[
            &"Há indício de ",
            &revisoes,
            &" revisões: o arquivo tem gravações acrescentadas ao original. Assinar ou preencher um formulário também \
              faz isso.",
        ]);
        achados.alertas.push(Alerta::novo(ALERTA_REGRAVADO, descricao));
    }
    Ok(())
}

fn conteudo(documento: &Document, arquivo: &[u8], achados: &mut Achados) {
    let cifrado = documento.trailer.has(b"Encrypt") || documento.was_encrypted();
    let exige_senha = cifrado && !documento.was_encrypted();
    let texto = match (cifrado, exige_senha) {
        (_, true) => "Sim, e exige senha para abrir",
        (true, false) => "Sim, abre sem senha",
        (false, _) => "Não",
    };
    achados.dados.push(Dado::fato("Criptografado", texto, FONTE));
    if exige_senha {
        achados.falhas.push(Erro::analise("o PDF exige senha: páginas, metadados e anexos não foram lidos"));
        return;
    }

    let paginas = documento.page_iter().count();
    if paginas == 0 {
        achados.falhas.push(Erro::analise("nenhuma página foi encontrada: a estrutura do PDF está incompleta"));
    } else {
        achados.dados.push(Dado::fato("Páginas", Valor::Numero { numero: paginas as i64 }, FONTE));
    }
    info(documento, achados);
    if let Err(e) = xmp(documento, achados) {
        achados.falhas.push(Erro::analise("o pacote XMP não pôde ser lido").em(e.to_string()));
    }
    estrutura(&examinar(documento), arquivo, documento.was_encrypted(), achados);
}

/// Segue uma referência; um objeto ausente é um campo ausente.
fn resolver<'a>(documento: &'a Document, objeto: &'a Object) -> Option<&'a Object> {
    documento.dereference(objeto).ok().map(|(_, o)| o)
}

pub(super) fn info(documento: &Document, achados: &mut Achados) {
    let dicionario = documento.trailer.get(b"Info").ok().and_then(|o| resolver(documento, o)?.as_dict().ok());
    let Some(info) = dicionario else { return };
    const CAMPOS: &[(&[u8], &str)] = &[
        (b"Title", "Título"),
        (b"Author", "Autor"),
        (b"Subject", "Assunto"),
        (b"Keywords", "Palavras-chave"),
        (b"Creator", "Programa de origem"),
        (b"Producer", "Produtor"),
        (b"CreationDate", "Data de criação"),
        (b"ModDate", "Data de modificação"),
    ];
    for &(chave, rotulo) in CAMPOS {
        let Some(texto) = texto(documento, info, chave) else { continue };
        let valor = if chave.ends_with(b"Date") { datas::ou_texto(&texto, datas::pdf) } else { texto.into() };
        let dado = Dado::indicio(rotulo, valor, INFO);
        // Só o que é metadado declarado sai. Palavras-chave são texto livre, e uma data
        // que não se entende continua sendo o texto que estava lá.
        let declarado = matches!(chave, b"Author" | b"Creator" | b"Producer");
        achados.dados.push(if declarado { dado.liberar() } else { dado });
    }
    for (chave, _) in info.iter().filter(|(chave, _)| !CAMPOS.iter().any(|(c, _)| c == chave)) {
        if let Some(valor) = texto(documento, info, chave) {
            let campo = String::from_utf8_lossy(chave).into_owned();
            achados.brutos.push(CampoBruto { grupo: "PDF Info".into(), campo, valor });
        }
    }
}

pub(super) fn texto(documento: &Document, dicionario: &Dictionary, chave: &[u8]) -> Option<String> {
    let objeto = resolver(documento, dicionario.get(chave).ok()?)?;
    let texto = match objeto {
        Object::Name(nome) => String::from_utf8_lossy(nome).into_owned(),
        outro => decode_text_string(outro).ok()?,
    };
    Some(texto.trim_end_matches('\0').trim().to_owned()).filter(|t| !t.is_empty())
}

fn xmp(documento: &Document, achados: &mut Achados) -> Result<(), Erro> {
    let fluxo = documento.catalog().ok().and_then(|c| resolver(documento, c.get(b"Metadata").ok()?)?.as_stream().ok());
    let Some(fluxo) = fluxo else { return Ok(()) };
    let bytes = sem_filtro_nulo(fluxo).get_plain_content_with_limit(MAX_XMP).map_err(|e| Erro::analise(motivo(&e)))?;
    const CAMPOS: &[(&str, &str)] = &[
        ("title", "Título"),
        ("creator", "Autor"),
        ("description", "Descrição"),
        ("CreatorTool", "Programa de origem"),
        ("Producer", "Produtor"),
        ("CreateDate", "Data de criação"),
        ("ModifyDate", "Data de modificação"),
        ("DocumentID", "ID do documento"),
        ("InstanceID", "ID da instância"),
    ];
    let elementos = xml::ler(&bytes)?;
    for &(nome, rotulo) in CAMPOS {
        // Uma propriedade pode ser elemento (com o valor dentro de listas) ou atributo.
        let em_elementos = elementos.iter().filter(|e| !e.texto.is_empty() && e.caminho.iter().any(|p| p == nome));
        let valores = em_elementos.map(|e| e.texto.as_str()).chain(elementos.iter().filter_map(|e| e.atributo(nome)));
        for texto in valores {
            let valor = if nome.ends_with("Date") { datas::ou_texto(texto, datas::iso8601) } else { texto.into() };
            // O mesmo valor no Info e no XMP não precisa aparecer duas vezes.
            if !achados.dados.iter().any(|d| d.campo == rotulo && d.valor.equivale(&valor)) {
                let dado = Dado::indicio(rotulo, valor, XMP);
                let declarado = matches!(nome, "creator" | "CreatorTool" | "Producer");
                achados.dados.push(if declarado { dado.liberar() } else { dado });
            }
        }
    }
    Ok(())
}

fn estrutura(e: &Estrutura, arquivo: &[u8], cifrado: bool, achados: &mut Achados) {
    let tamanho = arquivo.len() as u64;
    if e.c2pa {
        achados.dados.push(Dado::fato("Credenciais de conteúdo (C2PA)", "Presentes", FONTE));
        achados.falhas.push(Erro::analise(C2PA_SEM_CONFERIR));
    }
    let numero = |n: usize| Valor::Numero { numero: n as i64 };
    let carimbos = e.assinaturas.iter().filter(|a| a.carimbo).count();
    achados.dados.push(Dado::fato("Assinaturas digitais", numero(e.assinaturas.len() - carimbos), FONTE));
    if carimbos > 0 {
        achados.dados.push(Dado::fato("Carimbos do tempo", numero(carimbos), FONTE));
    }
    for (assinatura, rotulo_dela) in e.assinaturas.iter().zip(rotulos(&e.assinaturas)) {
        for (rotulo, valor) in &assinatura.declarado {
            let campo = Fixo::compor(&[&rotulo_dela, &": ", rotulo]);
            achados.dados.push(Dado::indicio(campo, valor.clone(), FONTE));
        }
    }
    conferir_assinaturas(&e.assinaturas, arquivo, cifrado, achados);
    let fim_assinado = e.assinaturas.iter().filter_map(|a| a.faixa).filter_map(|f| f[2].checked_add(f[3])).max();
    // Até dois bytes são a quebra de linha depois da marca de fim.
    if let Some(fim) = fim_assinado.filter(|fim| tamanho > fim.saturating_add(2)) {
        achados.dados.push(Dado::fato("Bytes depois do trecho assinado", Valor::Bytes { bytes: tamanho - fim }, FONTE));
        let descricao = "A assinatura mais recente não cobre o fim do arquivo: há indício de alteração depois de assinado. \
                         Dados de validação acrescentados pelo assinador também ficam ali.";
        achados.alertas.push(Alerta::novo("Há conteúdo depois da última assinatura", descricao));
    }

    achados.dados.push(Dado::fato("Anexos", numero(e.anexos.len()), FONTE));
    for nome in &e.anexos {
        achados.dados.push(Dado::indicio("Nome do anexo", nome.clone(), FONTE));
    }
    if !e.anexos.is_empty() {
        let descricao = Fixo::compor(&[&"Há ", &e.anexos.len(), &" anexo(s) dentro do documento. Eles não foram abertos nem analisados."]);
        achados.alertas.push(Alerta::novo("O PDF traz arquivos anexados", descricao));
    }

    let javascript = if e.javascript { "Presente" } else { "Não encontrado" };
    achados.dados.push(Dado::fato("JavaScript", javascript, FONTE));
    if e.javascript {
        let descricao = "Há código que um leitor de PDF pode executar. É um indício que merece atenção, não prova de má \
                         intenção: formulários também usam. O app não executa nada.";
        achados.alertas.push(Alerta::novo("O PDF contém JavaScript", descricao));
    }
}

/// "Assinatura 1", "Carimbo do tempo 1"...: cada tipo com a sua contagem.
fn rotulos(assinaturas: &[Assinatura]) -> Vec<Fixo> {
    let (mut assinadas, mut carimbadas) = (0usize, 0usize);
    assinaturas
        .iter()
        .map(|a| {
            let (nome, n) = if a.carimbo {
                carimbadas += 1;
                ("Carimbo do tempo ", carimbadas)
            } else {
                assinadas += 1;
                ("Assinatura ", assinadas)
            };
            Fixo::compor(&[&nome, &n])
        })
        .collect()
}

/// Uma assinatura que não chega ao fim do arquivo é o normal quando o que veio depois está
/// coberto por outra, posterior, que confere.
fn reconhecer_posteriores(conferidas: &mut [(usize, u64, Conferencia)]) {
    // Da que cobre mais para a que cobre menos: a cobertura se encadeia.
    let mut ordem: Vec<usize> = (0..conferidas.len()).collect();
    ordem.sort_by_key(|&i| std::cmp::Reverse(conferidas[i].1));
    let mut protegido_ate = 0;
    for i in ordem {
        let (_, fim, c) = &mut conferidas[i];
        if c.cobertura == pdf_assinatura::PARCIAL && *fim < protegido_ate {
            c.cobertura = pdf_assinatura::ANTES_DA_SEGUINTE;
        }
        let vale = c.assinatura == pdf_assinatura::CONFERE && !c.falhou;
        if vale && c.cobertura != pdf_assinatura::PARCIAL {
            protegido_ate = protegido_ate.max(*fim);
        }
    }
}

/// Três respostas separadas para cada assinatura, e o que não se verifica.
fn conferir_assinaturas(assinaturas: &[Assinatura], arquivo: &[u8], cifrado: bool, achados: &mut Achados) {
    const CONFERENCIA: &str = "Conferência da assinatura digital";
    let mut conferidas: Vec<(usize, u64, Conferencia)> = assinaturas
        .iter()
        .take(MAX_ASSINATURAS)
        .enumerate()
        .filter_map(|(i, a)| {
            let faixa = a.faixa?;
            let formato = Formato::de(&a.subfiltro);
            let c = pdf_assinatura::conferir(arquivo, faixa, &a.conteudo, formato, cifrado);
            Some((i, faixa[2].saturating_add(faixa[3]), c))
        })
        .collect();
    reconhecer_posteriores(&mut conferidas);

    let rotulos = rotulos(assinaturas);
    let mut falhas = 0;
    for (i, _, c) in conferidas {
        let carimbo = assinaturas[i].carimbo;
        let campo = |nome: &'static str| Fixo::compor(&[&rotulos[i], &": ", &nome]);
        falhas += usize::from(c.falhou);
        let nomes = if carimbo {
            ["o que ele cobre", "bytes carimbados", "conferência"]
        } else {
            ["o que ela cobre", "bytes assinados", "conferência"]
        };
        for (nome, resposta) in nomes.into_iter().zip([c.cobertura, c.bytes, c.assinatura]) {
            achados.dados.push(Dado::fato(campo(nome), resposta, CONFERENCIA));
        }
        if let Some(data) = c.quando {
            let nome = if carimbo { "hora do carimbo" } else { "hora declarada pelo assinador" };
            achados.dados.push(Dado::indicio(campo(nome), data, CONFERENCIA));
        }
        if let Some(certificado) = c.certificado {
            // As três datas vêm em hora universal.
            let fora = c.quando.is_some_and(|hora| {
                certificado.valido_de.is_some_and(|de| hora.local < de.local)
                    || certificado.valido_ate.is_some_and(|ate| hora.local > ate.local)
            });
            if fora {
                let aviso = "Na hora registrada, o certificado estava fora do prazo de validade";
                achados.dados.push(Dado::indicio(campo("prazo do certificado"), aviso, CONFERENCIA));
            }
            // Nomes de pessoas e organizações: ficam no app.
            achados.dados.push(Dado::indicio(campo("titular do certificado"), certificado.titular, CONFERENCIA));
            achados.dados.push(Dado::indicio(campo("emissor do certificado"), certificado.emissor, CONFERENCIA));
            for (nome, data) in [("certificado válido de", certificado.valido_de), ("certificado válido até", certificado.valido_ate)] {
                if let Some(data) = data {
                    achados.dados.push(Dado::indicio(campo(nome), data, CONFERENCIA));
                }
            }
        }
    }
    if !assinaturas.is_empty() {
        let limite = "Não verificadas: a cadeia do certificado até uma autoridade e a revogação (o app não consulta a internet para isso). \
                      Uma assinatura que confere não diz quem assinou de fato nem que o conteúdo é verdadeiro";
        achados.dados.push(Dado::fato("Cadeia e revogação", limite, "Limite desta análise"));
    }
    if falhas > 0 {
        let descricao = Fixo::compor(&[
            &Fixo::contar(falhas, "assinatura ou carimbo não confere", "assinaturas ou carimbos não conferem"),
            &" com o arquivo: há indício de que os bytes mudaram depois de assinados, ou de que a assinatura foi \
              copiada de outro documento.",
        ]);
        achados.alertas.push(Alerta::novo("A assinatura digital não confere", descricao));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acima_do_teto_so_le_o_cabecalho_e_as_marcas() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("grande.pdf");
        std::fs::write(&caminho, b"%PDF-1.7\n%%EOF\n").unwrap();
        let achados =
            ler(std::fs::File::open(&caminho).map(|f| Box::new(f) as Box<dyn crate::amostra::Fonte>), 15, "1.7", None, 10).unwrap();
        let campos: Vec<_> = achados.dados.iter().map(|d| &*d.campo).collect();
        assert_eq!(campos, ["Versão do PDF", "Marcas de fim (%%EOF)"]);
        let falhas: Vec<String> = achados.falhas.iter().map(ToString::to_string).collect();
        assert_eq!(falhas, ["o arquivo passa de 10 bytes: só o cabeçalho e as marcas de fim foram lidos"]);
    }
}
