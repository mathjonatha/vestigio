//! Confere uma assinatura de PDF em Rust puro, respondendo três perguntas separadas: os
//! bytes assinados continuam os mesmos, a assinatura é do certificado que veio junto, e a
//! quem esse certificado leva. A terceira (a cadeia até uma autoridade) e a revogação não
//! são verificadas. Nada disso diz que o conteúdo é verdadeiro.
//!
//! Regra para não acusar à toa: "alterados" e "não confere" só quando o formato é um dos
//! conhecidos e a conta foi feita pelo método certo. Na dúvida, "não conferida".

use cms::cert::CertificateChoices;
use cms::content_info::ContentInfo;
use cms::signed_data::{SignedData, SignerIdentifier, SignerInfo};
use der::asn1::{Any, GeneralizedTime, OctetStringRef, UtcTime};
use der::oid::ObjectIdentifier;
use der::{Decode, Encode, Header, Reader, SliceReader};
use jiff::Timestamp;
use jiff::tz::Offset;
use rsa::pkcs1::{DecodeRsaPublicKey, RsaPssParams};
use rsa::{Pkcs1v15Sign, Pss, RsaPublicKey};
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha384, Sha512};
use x509_cert::Certificate;
use x509_cert::spki::AlgorithmIdentifierOwned;

use crate::Data;

const OID_DADOS_DO_RESUMO: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.4");
const OID_HORA: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.5");
const OID_TST_INFO: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.9.16.1.4");
const OID_CHAVE_DO_ASSINANTE: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.29.14");
const OID_RSA: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.1");
const OID_PSS: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.10");
const OID_MGF1: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.8");
const OID_CHAVE_EC: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.2.1");
const OID_P256: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.3.1.7");
const OID_P384: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.132.0.34");
const OID_SHA1: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.14.3.2.26");

pub(super) const CONFERE: &str = "Confere com o certificado que veio no arquivo";
pub(super) const INTEIRO: &str = "O arquivo inteiro";
pub(super) const PARCIAL: &str = "Só até certo ponto: há conteúdo acrescentado depois";
/// O normal numa primeira assinatura de duas.
pub(super) const ANTES_DA_SEGUINTE: &str =
    "O documento como estava quando foi feita; o que veio depois está coberto por uma assinatura posterior que confere";
const NAO_CONFERIDA: &str = "Não conferida: o app não entende o formato desta assinatura";
const NAO_CONFERIDOS: &str = "Não conferidos";

/// O que a conferência concluiu; os textos são do programa.
pub(super) struct Conferencia {
    pub cobertura: &'static str,
    pub bytes: &'static str,
    pub assinatura: &'static str,
    /// Os bytes mudaram, a assinatura não bate ou a faixa é anormal.
    pub falhou: bool,
    pub certificado: Option<Certificado>,
    /// A hora que o programa do assinador declarou, ou a do carimbo do tempo.
    pub quando: Option<Data>,
}

pub(super) struct Certificado {
    pub titular: String,
    pub emissor: String,
    pub valido_de: Option<Data>,
    pub valido_ate: Option<Data>,
}

/// O que o dicionário da assinatura diz sobre o formato do envelope.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Formato {
    /// Assinatura destacada sobre os bytes (`adbe.pkcs7.detached`, `ETSI.CAdES.detached`).
    Destacada,
    /// `adbe.pkcs7.sha1`: o envelope leva o SHA-1 dos bytes, e é ele que se assina.
    Sha1,
    /// `ETSI.RFC3161`: carimbo do tempo.
    Carimbo,
    Outro,
}

impl Formato {
    pub fn de(subfiltro: &[u8]) -> Self {
        match subfiltro {
            b"adbe.pkcs7.detached" | b"ETSI.CAdES.detached" => Self::Destacada,
            b"adbe.pkcs7.sha1" => Self::Sha1,
            b"ETSI.RFC3161" => Self::Carimbo,
            _ => Self::Outro,
        }
    }
}

impl Conferencia {
    fn sem_conferir(cobertura: &'static str) -> Self {
        Self { cobertura, bytes: NAO_CONFERIDOS, assinatura: NAO_CONFERIDA, falhou: false, certificado: None, quando: None }
    }
}

/// `faixa` é o `ByteRange`; `conteudo`, o `Contents` do dicionário. Num documento cifrado
/// a biblioteca decifra essa cadeia, que não é cifrada: aí vale o que está no arquivo.
pub(super) fn conferir(arquivo: &[u8], faixa: [u64; 4], conteudo: &[u8], formato: Formato, cifrado: bool) -> Conferencia {
    let [inicio, antes, retomada, depois] = faixa.map(|n| usize::try_from(n).unwrap_or(usize::MAX));
    let fim = retomada.saturating_add(depois);
    // O buraco tem de ser exatamente a assinatura em hexadecimal: qualquer outra coisa ali
    // fica fora dos bytes assinados.
    let buraco = arquivo.get(antes..retomada).and_then(decodificar_buraco).filter(|b| cifrado || b == conteudo);
    let Some(envelope) = buraco.filter(|_| inicio == 0 && fim <= arquivo.len()) else {
        let mut c = Conferencia::sem_conferir("A faixa assinada não é a que uma assinatura normal usa");
        c.falhou = true;
        return c;
    };
    // Até dois bytes são a quebra de linha depois da marca de fim.
    let cobertura = if arquivo.len() - fim <= 2 { INTEIRO } else { PARCIAL };
    let partes = [&arquivo[..antes], &arquivo[retomada..fim]];
    interpretar(&envelope, &partes, formato, cobertura).unwrap_or_else(|| Conferencia::sem_conferir(cobertura))
}

/// `<` só hexadecimal e espaço `>`, decodificado.
fn decodificar_buraco(buraco: &[u8]) -> Option<Vec<u8>> {
    let miolo = buraco.strip_prefix(b"<")?.strip_suffix(b">")?;
    let mut algarismos = Vec::with_capacity(miolo.len());
    for &b in miolo {
        match char::from(b).to_digit(16) {
            Some(d) => algarismos.push(d as u8),
            None if b.is_ascii_whitespace() || b == 0 => {}
            None => return None,
        }
    }
    // Um algarismo solto no fim vale como se viesse um zero.
    Some(algarismos.chunks(2).map(|p| p[0] << 4 | p.get(1).copied().unwrap_or(0)).collect())
}

struct ValorDer<'a> {
    etiqueta: u8,
    /// Etiqueta, tamanho e conteúdo.
    inteiro: &'a [u8],
    conteudo: &'a [u8],
}

/// Os valores DER em sequência.
fn valores(mut bytes: &[u8]) -> Option<Vec<ValorDer<'_>>> {
    let mut lista = Vec::new();
    while !bytes.is_empty() && lista.len() < 64 {
        let mut leitor = SliceReader::new(bytes).ok()?;
        let cabecalho = Header::decode(&mut leitor).ok()?;
        let antes = usize::try_from(cabecalho.encoded_len().ok()?).ok()?;
        let total = antes.checked_add(usize::try_from(cabecalho.length).ok()?)?;
        lista.push(ValorDer { etiqueta: *bytes.first()?, inteiro: bytes.get(..total)?, conteudo: bytes.get(antes..total)? });
        bytes = &bytes[total..];
    }
    Some(lista)
}

/// Só o primeiro valor DER: o resto do `Contents` é enchimento.
fn recortar(conteudo: &[u8]) -> Option<&[u8]> {
    let mut leitor = SliceReader::new(conteudo).ok()?;
    let cabecalho = Header::decode(&mut leitor).ok()?;
    let total = usize::try_from((cabecalho.encoded_len().ok()? + cabecalho.length).ok()?).ok()?;
    conteudo.get(..total)
}

/// Os atributos assinados como estão no arquivo, com a etiqueta trocada para conjunto: é
/// sobre esses bytes que o assinador fez a conta, na ordem em que os escreveu.
fn atributos_originais(envelope: &[u8]) -> Option<Vec<u8>> {
    let dentro = |bytes, i: usize| valores(bytes)?.into_iter().nth(i).map(|v| v.conteudo);
    // ContentInfo, o [0] explícito, SignedData, o conjunto de assinantes (por último) e o
    // primeiro deles.
    let explicito = dentro(dentro(envelope, 0)?, 1)?;
    let assinantes = valores(dentro(explicito, 0)?)?.pop()?.conteudo;
    let primeiro = dentro(assinantes, 0)?;
    let inteiro = valores(primeiro)?.into_iter().find(|v| v.etiqueta == 0xA0)?.inteiro;
    let mut bytes = inteiro.to_vec();
    *bytes.first_mut()? = 0x31;
    Some(bytes)
}

fn resumo(algoritmo: ObjectIdentifier, partes: &[&[u8]]) -> Option<Vec<u8>> {
    fn com<D: Digest>(partes: &[&[u8]]) -> Vec<u8> {
        partes.iter().fold(D::new(), |d, p| d.chain_update(p)).finalize().to_vec()
    }
    match algoritmo.to_string().as_str() {
        "1.3.14.3.2.26" => Some(com::<Sha1>(partes)),
        "2.16.840.1.101.3.4.2.1" => Some(com::<Sha256>(partes)),
        "2.16.840.1.101.3.4.2.2" => Some(com::<Sha384>(partes)),
        "2.16.840.1.101.3.4.2.3" => Some(com::<Sha512>(partes)),
        _ => None,
    }
}

/// De um `TSTInfo`: o resumo dos bytes carimbados confere com os do arquivo, e a hora.
fn carimbo(tst_info: &[u8], partes: &[&[u8]]) -> Option<(bool, Option<Data>)> {
    let sequencia = Any::from_der(tst_info).ok()?;
    let mut leitor = SliceReader::new(sequencia.value()).ok()?;
    let _versao = u8::decode(&mut leitor).ok()?;
    let _politica = ObjectIdentifier::decode(&mut leitor).ok()?;
    let impressao = Any::decode(&mut leitor).ok()?;
    let _serie = Any::decode(&mut leitor).ok()?;
    let hora = GeneralizedTime::decode(&mut leitor).ok().and_then(|h| data(h.to_unix_duration().as_secs()));

    let mut leitor = SliceReader::new(impressao.value()).ok()?;
    let algoritmo = AlgorithmIdentifierOwned::decode(&mut leitor).ok()?;
    let declarado = OctetStringRef::decode(&mut leitor).ok()?;
    leitor.finish(()).ok()?;
    Some((resumo(algoritmo.oid, partes)? == declarado.as_bytes(), hora))
}

fn interpretar(conteudo: &[u8], partes: &[&[u8]], formato: Formato, cobertura: &'static str) -> Option<Conferencia> {
    let original = recortar(conteudo)?;
    let envelope = ContentInfo::from_der(original).ok()?;
    let dados = SignedData::from_der(&envelope.content.to_der().ok()?).ok()?;
    let assinante = dados.signer_infos.0.iter().next()?;
    let certificado = achar_certificado(&dados, assinante)?;
    let algoritmo = assinante.digest_alg.oid;

    let embutido = dados.encap_content_info.econtent.as_ref();
    let embutido = match embutido {
        Some(a) => Some(a.decode_as::<OctetStringRef>().ok()?.as_bytes().to_vec()),
        None => None,
    };
    let e_carimbo = dados.encap_content_info.econtent_type == OID_TST_INFO;
    let mut quando = None;
    // `iguais` responde pelos bytes do arquivo; `assinado_direto`, pelo que se assina.
    let (iguais, assinado_direto) = match (formato, &embutido) {
        (Formato::Sha1, Some(sha1)) if !e_carimbo => (Some(resumo(OID_SHA1, partes)? == *sha1), vec![&sha1[..]]),
        (Formato::Carimbo, Some(tst_info)) if e_carimbo => {
            let (iguais, hora) = carimbo(tst_info, partes)?;
            quando = hora;
            (Some(iguais), vec![&tst_info[..]])
        }
        // Destacada: assinam-se os próprios bytes, e quem os conta é o resumo declarado.
        (Formato::Destacada | Formato::Outro, None) => (None, partes.to_vec()),
        _ => return None,
    };
    let esperado = resumo(algoritmo, &assinado_direto)?;

    let (iguais, resumos, declarado_bate) = match &assinante.signed_attrs {
        Some(atributos) => {
            let valor = |oid| atributos.iter().find(|a| a.oid == oid).and_then(|a| a.values.iter().next());
            let declarado = valor(OID_DADOS_DO_RESUMO)?.decode_as::<OctetStringRef>().ok()?;
            let bate = declarado.as_bytes() == esperado;
            if quando.is_none() {
                let hora = valor(OID_HORA).and_then(|h| h.decode_as::<UtcTime>().ok());
                quando = hora.and_then(|t| data(t.to_unix_duration().as_secs()));
            }
            // Primeiro os bytes originais; a codificação em ordem cobre quem assina em DER
            // e grava de outro jeito.
            let resumos: Vec<Vec<u8>> = [atributos_originais(original), atributos.to_der().ok()]
                .into_iter()
                .flatten()
                .filter_map(|bytes| resumo(algoritmo, &[&bytes]))
                .collect();
            match iguais {
                // O resumo declarado é o dos bytes do arquivo.
                None => (Some(bate), resumos, true),
                // O resumo declarado é o do que está dentro do envelope.
                Some(iguais) => (Some(iguais), resumos, bate),
            }
        }
        // Sem atributos, a assinatura é direta: se não bater, não se sabe se foram os bytes.
        None => (iguais, vec![esperado], true),
    };
    let mut confere = None;
    for resumo_assinado in &resumos {
        match verificar(&certificado, assinante, resumo_assinado) {
            Some(true) => confere = Some(true),
            Some(false) => confere = confere.or(Some(false)),
            None => {}
        }
    }
    if !declarado_bate && confere.is_some() {
        confere = Some(false);
    }
    // Só o formato conhecido permite acusar.
    let conhecido = formato != Formato::Outro;
    if !conhecido && (confere != Some(true) || iguais == Some(false)) {
        return None;
    }

    let assinatura = match confere {
        Some(true) => CONFERE,
        Some(false) => "NÃO confere com o certificado que veio no arquivo",
        None => NAO_CONFERIDA,
    };
    let iguais = iguais.or(confere.filter(|&c| c));
    let bytes = match (iguais, e_carimbo) {
        (Some(true), false) => "Íntegros: são os que foram assinados",
        (Some(true), true) => "Íntegros: são os que foram carimbados",
        (Some(false), false) => "ALTERADOS depois de assinados",
        (Some(false), true) => "ALTERADOS depois de carimbados",
        (None, _) => NAO_CONFERIDOS,
    };
    let tbs = &certificado.tbs_certificate;
    Some(Conferencia {
        cobertura,
        bytes,
        assinatura,
        falhou: iguais == Some(false) || confere == Some(false),
        certificado: Some(Certificado {
            titular: tbs.subject.to_string(),
            emissor: tbs.issuer.to_string(),
            valido_de: data(tbs.validity.not_before.to_unix_duration().as_secs()),
            valido_ate: data(tbs.validity.not_after.to_unix_duration().as_secs()),
        }),
        quando,
    })
}

fn data(segundos: u64) -> Option<Data> {
    let instante = Timestamp::from_second(i64::try_from(segundos).ok()?).ok()?;
    Some(Data { local: Offset::UTC.to_datetime(instante), fuso: Some(Offset::UTC) })
}

/// O identificador de chave que o certificado declara, se declara.
fn chave_do_assinante(certificado: &Certificate) -> Option<Vec<u8>> {
    let extensoes = certificado.tbs_certificate.extensions.as_ref()?;
    let extensao = extensoes.iter().find(|e| e.extn_id == OID_CHAVE_DO_ASSINANTE)?;
    Some(OctetStringRef::from_der(extensao.extn_value.as_bytes()).ok()?.as_bytes().to_vec())
}

fn achar_certificado(dados: &SignedData, assinante: &SignerInfo) -> Option<Certificate> {
    let certificados: Vec<&Certificate> = dados
        .certificates
        .as_ref()?
        .0
        .iter()
        .filter_map(|c| match c {
            CertificateChoices::Certificate(c) => Some(c),
            CertificateChoices::Other(_) => None,
        })
        .collect();
    let achado = match &assinante.sid {
        SignerIdentifier::IssuerAndSerialNumber(id) => {
            certificados.iter().find(|c| c.tbs_certificate.serial_number == id.serial_number && c.tbs_certificate.issuer == id.issuer)
        }
        SignerIdentifier::SubjectKeyIdentifier(id) => {
            let procurado = id.0.as_bytes();
            certificados.iter().find(|c| chave_do_assinante(c).is_some_and(|k| k == procurado)).or(
                // Um certificado só, e que não diz a própria chave: não há outro candidato.
                match certificados.as_slice() {
                    [unico] if chave_do_assinante(unico).is_none() => certificados.first(),
                    _ => None,
                },
            )
        }
    };
    achado.map(|&c| c.clone())
}

enum Metodo {
    Pkcs1,
    /// Com o tamanho do sal que os parâmetros declaram.
    Pss(usize),
    Ecdsa,
}

/// Como a assinatura diz que foi feita, quando isso combina com o algoritmo do resumo.
fn metodo(assinatura: &AlgorithmIdentifierOwned, resumo: ObjectIdentifier) -> Option<Metodo> {
    let sha = |n: &str| resumo.to_string() == format!("2.16.840.1.101.3.4.2.{n}");
    let com = |serve: bool, metodo| serve.then_some(metodo);
    match assinatura.oid.to_string().as_str() {
        "1.2.840.113549.1.1.1" => Some(Metodo::Pkcs1),
        "1.2.840.113549.1.1.5" => com(resumo == OID_SHA1, Metodo::Pkcs1),
        "1.2.840.113549.1.1.11" => com(sha("1"), Metodo::Pkcs1),
        "1.2.840.113549.1.1.12" => com(sha("2"), Metodo::Pkcs1),
        "1.2.840.113549.1.1.13" => com(sha("3"), Metodo::Pkcs1),
        "1.2.840.113549.1.1.10" => {
            // Sem parâmetros valem os da norma: SHA-1 e sal de 20 bytes.
            let Some(parametros) = &assinatura.parameters else {
                return com(resumo == OID_SHA1, Metodo::Pss(20));
            };
            let bytes = parametros.to_der().ok()?;
            let p = RsaPssParams::from_der(&bytes).ok()?;
            let mascara = p.mask_gen.parameters.map(|m| m.oid);
            let serve = p.hash.oid == resumo && p.mask_gen.oid == OID_MGF1 && mascara == Some(resumo);
            com(serve, Metodo::Pss(usize::from(p.salt_len)))
        }
        "1.2.840.10045.2.1" => Some(Metodo::Ecdsa),
        "1.2.840.10045.4.1" => com(resumo == OID_SHA1, Metodo::Ecdsa),
        "1.2.840.10045.4.3.2" => com(sha("1"), Metodo::Ecdsa),
        "1.2.840.10045.4.3.3" => com(sha("2"), Metodo::Ecdsa),
        "1.2.840.10045.4.3.4" => com(sha("3"), Metodo::Ecdsa),
        _ => None,
    }
}

/// `None` quando o método não é dos que o app confere.
fn verificar(certificado: &Certificate, assinante: &SignerInfo, resumo: &[u8]) -> Option<bool> {
    let chave = &certificado.tbs_certificate.subject_public_key_info;
    let bytes = chave.subject_public_key.as_bytes()?;
    let assinatura = assinante.signature.as_bytes();
    let metodo = metodo(&assinante.signature_algorithm, assinante.digest_alg.oid)?;
    let rsa = |esquema_pss: Option<usize>| -> Option<bool> {
        let publica = RsaPublicKey::from_pkcs1_der(bytes).ok()?;
        let resultado = match (esquema_pss, resumo.len()) {
            (None, 20) => publica.verify(Pkcs1v15Sign::new::<Sha1>(), resumo, assinatura),
            (None, 32) => publica.verify(Pkcs1v15Sign::new::<Sha256>(), resumo, assinatura),
            (None, 48) => publica.verify(Pkcs1v15Sign::new::<Sha384>(), resumo, assinatura),
            (None, 64) => publica.verify(Pkcs1v15Sign::new::<Sha512>(), resumo, assinatura),
            (Some(sal), 20) => publica.verify(Pss::new_with_salt::<Sha1>(sal), resumo, assinatura),
            (Some(sal), 32) => publica.verify(Pss::new_with_salt::<Sha256>(sal), resumo, assinatura),
            (Some(sal), 48) => publica.verify(Pss::new_with_salt::<Sha384>(sal), resumo, assinatura),
            (Some(sal), 64) => publica.verify(Pss::new_with_salt::<Sha512>(sal), resumo, assinatura),
            _ => return None,
        };
        Some(resultado.is_ok())
    };
    match metodo {
        Metodo::Pkcs1 if chave.algorithm.oid == OID_RSA => rsa(None),
        Metodo::Pss(sal) if chave.algorithm.oid == OID_RSA || chave.algorithm.oid == OID_PSS => rsa(Some(sal)),
        Metodo::Ecdsa if chave.algorithm.oid == OID_CHAVE_EC => {
            let curva: ObjectIdentifier = chave.algorithm.parameters.as_ref()?.decode_as().ok()?;
            if curva == OID_P256 {
                use p256::ecdsa::signature::hazmat::PrehashVerifier;
                let publica = p256::ecdsa::VerifyingKey::from_sec1_bytes(bytes).ok()?;
                let assinatura = p256::ecdsa::Signature::from_der(assinatura).ok()?;
                Some(publica.verify_prehash(resumo, &assinatura).is_ok())
            } else if curva == OID_P384 {
                use p384::ecdsa::signature::hazmat::PrehashVerifier;
                let publica = p384::ecdsa::VerifyingKey::from_sec1_bytes(bytes).ok()?;
                let assinatura = p384::ecdsa::Signature::from_der(assinatura).ok()?;
                Some(publica.verify_prehash(resumo, &assinatura).is_ok())
            } else {
                None
            }
        }
        _ => None,
    }
}
