//! Um PDF assinado aqui mesmo, com um certificado autoassinado criado no teste.

use std::str::FromStr;

use cms::cert::{CertificateChoices, IssuerAndSerialNumber};
use cms::content_info::{CmsVersion, ContentInfo};
use cms::signed_data::{CertificateSet, EncapsulatedContentInfo, SignedData, SignerIdentifier, SignerInfo, SignerInfos};
use der::Decode;
use der::asn1::{Any, BitString, ObjectIdentifier, OctetString, SetOfVec, UtcTime};
use der::{DateTime, Encode};
use nucleo::{Laudo, Valor};
use p256::ecdsa::signature::hazmat::PrehashSigner;
use p256::ecdsa::{Signature, SigningKey};
use rsa::pkcs1::{EncodeRsaPublicKey, RsaPssParams};
use rsa::rand_core::OsRng;
use rsa::{Pss, RsaPrivateKey};
use sha2::{Digest, Sha256};
use x509_cert::attr::Attribute;
use x509_cert::certificate::{Certificate, TbsCertificate, Version};
use x509_cert::ext::Extension;
use x509_cert::ext::pkix::SubjectKeyIdentifier;
use x509_cert::name::Name;
use x509_cert::serial_number::SerialNumber;
use x509_cert::spki::{AlgorithmIdentifierOwned, SubjectPublicKeyInfoOwned};
use x509_cert::time::{Time, Validity};

use crate::comum::{alertas, laudo_de, metadados, valores};

fn oid(texto: &str) -> ObjectIdentifier {
    ObjectIdentifier::new_unwrap(texto)
}

fn algoritmo(texto: &str) -> AlgorithmIdentifierOwned {
    AlgorithmIdentifierOwned { oid: oid(texto), parameters: None }
}

fn instante(ano: u16) -> UtcTime {
    UtcTime::from_date_time(DateTime::new(ano, 3, 5, 14, 7, 9).unwrap()).unwrap()
}

const ECDSA_SHA256: &str = "1.2.840.10045.4.3.2";
const SHA256: &str = "2.16.840.1.101.3.4.2.1";

/// O que muda de um envelope para outro.
#[derive(Clone, Copy, Default)]
pub struct Modo {
    /// Carimbo do tempo (RFC 3161) no lugar de uma assinatura.
    pub carimbo: bool,
    /// RSA-PSS com este tamanho de sal, em vez de ECDSA.
    pub sal_pss: Option<usize>,
    /// Declara nos parâmetros do PSS um sal diferente do usado.
    pub sal_declarado: Option<u8>,
    /// Identifica o assinante pela chave, com o certificado de outra entidade junto.
    pub pela_chave: Option<bool>,
    /// Atributos assinados numa ordem que não é a do DER.
    pub fora_de_ordem: bool,
    pub titular: Option<&'static str>,
}

fn assinar_ec(chave: &SigningKey, dados: &[u8]) -> Vec<u8> {
    let assinatura: Signature = chave.sign_prehash(&Sha256::digest(dados)).unwrap();
    assinatura.to_der().as_bytes().to_vec()
}

/// Um valor DER montado à mão: etiqueta, tamanho e conteúdo.
fn der(etiqueta: u8, conteudo: &[u8]) -> Vec<u8> {
    let n = conteudo.len();
    let tamanho = match n {
        0..=127 => vec![n as u8],
        128..=255 => vec![0x81, n as u8],
        _ => vec![0x82, (n >> 8) as u8, n as u8],
    };
    [&[etiqueta][..], &tamanho, conteudo].concat()
}

/// `TSTInfo`: o que um carimbo do tempo assina, com o resumo dos bytes carimbados.
fn tst_info(bytes: &[u8]) -> Vec<u8> {
    let algoritmo_do_resumo = algoritmo(SHA256).to_der().unwrap();
    let impressao = [algoritmo_do_resumo, der(0x04, &Sha256::digest(bytes))].concat();
    let campos = [der(0x02, &[1]), oid("1.2.3.4").to_der().unwrap(), der(0x30, &impressao), der(0x02, &[9]), der(0x18, b"20250305140709Z")];
    der(0x30, &campos.concat())
}

fn certificado(nome: &Name, serie: u8, spki: SubjectPublicKeyInfoOwned, ski: Option<&[u8]>) -> TbsCertificate {
    let extensoes = ski.map(|id| {
        let valor = OctetString::new(id.to_vec()).unwrap().to_der().unwrap();
        vec![Extension { extn_id: oid("2.5.29.14"), critical: false, extn_value: OctetString::new(valor).unwrap() }]
    });
    TbsCertificate {
        version: Version::V3,
        serial_number: SerialNumber::new(&[serie]).unwrap(),
        signature: algoritmo(ECDSA_SHA256),
        issuer: nome.clone(),
        validity: Validity { not_before: Time::UtcTime(instante(2024)), not_after: Time::UtcTime(instante(2034)) },
        subject: nome.clone(),
        subject_public_key_info: spki,
        issuer_unique_id: None,
        subject_unique_id: None,
        extensions: extensoes,
    }
}

fn spki_ec(chave: &SigningKey) -> SubjectPublicKeyInfoOwned {
    SubjectPublicKeyInfoOwned {
        algorithm: AlgorithmIdentifierOwned { oid: oid("1.2.840.10045.2.1"), parameters: Some(Any::from(&oid("1.2.840.10045.3.1.7"))) },
        subject_public_key: BitString::from_bytes(chave.verifying_key().to_sec1_point(false).as_bytes()).unwrap(),
    }
}

/// O envelope CMS destacado sobre `bytes`.
fn envelope(bytes: &[u8], modo: Modo) -> Vec<u8> {
    let chave = SigningKey::from_slice(&[7; 32]).unwrap();
    let rsa = modo.sal_pss.map(|_| RsaPrivateKey::new(&mut OsRng, 1024).unwrap());
    let nome = Name::from_str(modo.titular.unwrap_or("CN=Diretora de Teste,O=Escola Exemplo")).unwrap();
    let spki = match &rsa {
        Some(rsa) => SubjectPublicKeyInfoOwned {
            algorithm: algoritmo("1.2.840.113549.1.1.1"),
            subject_public_key: BitString::from_bytes(rsa.to_public_key().to_pkcs1_der().unwrap().as_bytes()).unwrap(),
        },
        None => spki_ec(&chave),
    };
    let identificador = [5u8; 20];
    let assinar_certificado = |tbs: TbsCertificate| {
        let assinatura = assinar_ec(&chave, &tbs.to_der().unwrap());
        CertificateChoices::Certificate(Certificate {
            tbs_certificate: tbs,
            signature_algorithm: algoritmo(ECDSA_SHA256),
            signature: BitString::from_bytes(&assinatura).unwrap(),
        })
    };
    let ski = (modo.pela_chave == Some(true)).then_some(&identificador[..]);
    let mut certificados = vec![assinar_certificado(certificado(&nome, 42, spki, ski))];
    if modo.pela_chave.is_some() {
        // O certificado de outra entidade, com nome curto para vir antes no conjunto DER.
        let outra = SigningKey::from_slice(&[9; 32]).unwrap();
        let nome = Name::from_str("CN=A").unwrap();
        certificados.push(assinar_certificado(certificado(&nome, 1, spki_ec(&outra), Some(&[1; 20]))));
    }

    let (conteudo_tipo, embutido) =
        if modo.carimbo { ("1.2.840.113549.1.9.16.1.4", Some(tst_info(bytes))) } else { ("1.2.840.113549.1.7.1", None) };
    let atributo = |tipo: &str, valor: Any| Attribute { oid: oid(tipo), values: SetOfVec::try_from(vec![valor]).unwrap() };
    let resumo = OctetString::new(Sha256::digest(embutido.as_deref().unwrap_or(bytes)).to_vec()).unwrap();
    let lista = vec![
        atributo("1.2.840.113549.1.9.3", Any::from(&oid(conteudo_tipo))),
        atributo("1.2.840.113549.1.9.4", Any::encode_from(&resumo).unwrap()),
        atributo("1.2.840.113549.1.9.5", Any::encode_from(&instante(2025)).unwrap()),
    ];
    let atributos = SetOfVec::try_from(lista).unwrap();
    let em_ordem = atributos.to_der().unwrap();
    // Os mesmos atributos, do último para o primeiro.
    let invertidos: Vec<u8> = atributos.iter().rev().flat_map(|a| a.to_der().unwrap()).collect();
    let invertidos = der(0x31, &invertidos);
    let assinado = if modo.fora_de_ordem { &invertidos } else { &em_ordem };

    let (assinatura, algoritmo_da_assinatura) = match (&rsa, modo.sal_pss) {
        (Some(rsa), Some(sal)) => {
            let esquema = Pss::new_with_salt::<Sha256>(sal);
            let assinatura = rsa.sign_with_rng(&mut OsRng, esquema, &Sha256::digest(assinado)).unwrap();
            let parametros = RsaPssParams::new::<Sha256>(modo.sal_declarado.unwrap_or(sal as u8));
            let mut algoritmo = algoritmo("1.2.840.113549.1.1.10");
            algoritmo.parameters = Some(Any::from_der(&parametros.to_der().unwrap()).unwrap());
            (assinatura, algoritmo)
        }
        _ => (assinar_ec(&chave, assinado), algoritmo(ECDSA_SHA256)),
    };
    let sid = if modo.pela_chave.is_some() {
        SignerIdentifier::SubjectKeyIdentifier(SubjectKeyIdentifier(OctetString::new(identificador.to_vec()).unwrap()))
    } else {
        SignerIdentifier::IssuerAndSerialNumber(IssuerAndSerialNumber { issuer: nome, serial_number: SerialNumber::new(&[42]).unwrap() })
    };
    let assinante = SignerInfo {
        version: CmsVersion::V1,
        sid,
        digest_alg: algoritmo(SHA256),
        signature: OctetString::new(assinatura).unwrap(),
        signed_attrs: Some(atributos),
        signature_algorithm: algoritmo_da_assinatura,
        unsigned_attrs: None,
    };
    let dados = SignedData {
        version: CmsVersion::V1,
        digest_algorithms: SetOfVec::try_from(vec![algoritmo(SHA256)]).unwrap(),
        encap_content_info: EncapsulatedContentInfo {
            econtent_type: oid(conteudo_tipo),
            econtent: embutido.map(|e| Any::encode_from(&OctetString::new(e).unwrap()).unwrap()),
        },
        certificates: Some(CertificateSet(SetOfVec::try_from(certificados).unwrap())),
        crls: None,
        signer_infos: SignerInfos(SetOfVec::try_from(vec![assinante]).unwrap()),
    };
    let envelope = ContentInfo { content_type: oid("1.2.840.113549.1.7.2"), content: Any::encode_from(&dados).unwrap() };
    let mut pronto = envelope.to_der().unwrap();
    if modo.fora_de_ordem {
        // No envelope os atributos levam a etiqueta [0] no lugar de SET; o tamanho é o mesmo.
        let onde = pronto.windows(em_ordem.len() - 1).position(|j| j == &em_ordem[1..]).unwrap() - 1;
        pronto[onde + 1..onde + invertidos.len()].copy_from_slice(&invertidos[1..]);
    }
    pronto
}

const ESPACO: usize = 6000;

fn achar(pdf: &[u8], trecho: &[u8]) -> usize {
    pdf.windows(trecho.len()).rposition(|j| j == trecho).unwrap()
}

/// Preenche o `ByteRange` e o `Contents` da última assinatura do arquivo. `depois_de` é o
/// texto que fica entre o fim do `Contents` e o fim do buraco.
fn selar(mut pdf: Vec<u8>, modo: Modo, depois_de: &str) -> Vec<u8> {
    let abre = achar(&pdf, b"/Contents <") + 10;
    let fecha = abre + ESPACO + 2 + depois_de.len();
    for (marca, valor) in [("AAAAAAAAAA", abre), ("BBBBBBBBBB", fecha), ("CCCCCCCCCC", pdf.len() - fecha)] {
        let onde = achar(&pdf, marca.as_bytes());
        pdf[onde..onde + 10].copy_from_slice(format!("{valor:010}").as_bytes());
    }
    let cobertos = [&pdf[..abre], &pdf[fecha..]].concat();
    let hexadecimal: String = envelope(&cobertos, modo).iter().map(|b| format!("{b:02x}")).collect();
    pdf[abre + 1..abre + 1 + hexadecimal.len()].copy_from_slice(hexadecimal.as_bytes());
    pdf
}

fn dicionario(modo: Modo, depois_de: &str) -> String {
    let (tipo, formato) = if modo.carimbo { ("DocTimeStamp", "ETSI.RFC3161") } else { ("Sig", "adbe.pkcs7.detached") };
    let zeros = "0".repeat(ESPACO);
    format!(
        "<< /Type /{tipo} /Filter /Adobe.PPKLite /SubFilter /{formato} \
         /ByteRange [0 AAAAAAAAAA BBBBBBBBBB CCCCCCCCCC] /Contents <{zeros}>{depois_de} >>"
    )
}

/// `depois_de` entra no buraco, entre o `Contents` e a retomada dos bytes assinados.
fn montar(modo: Modo, depois_de: &str) -> Vec<u8> {
    let objetos = [
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /Fields [4 0 R] >> >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R >>".to_owned(),
        "<< /FT /Sig /V 5 0 R >>".to_owned(),
        dicionario(modo, depois_de),
    ];
    let mut pdf = b"%PDF-1.7\n".to_vec();
    let mut posicoes = Vec::new();
    for (i, objeto) in objetos.iter().enumerate() {
        posicoes.push(pdf.len());
        pdf.extend(format!("{} 0 obj\n{objeto}\nendobj\n", i + 1).into_bytes());
    }
    let tabela = pdf.len();
    pdf.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objetos.len() + 1).into_bytes());
    for p in posicoes {
        pdf.extend(format!("{p:010} 00000 n \n").into_bytes());
    }
    pdf.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{tabela}\n%%EOF\n", objetos.len() + 1).into_bytes());
    selar(pdf, modo, depois_de)
}

pub fn assinado_como(modo: Modo) -> Vec<u8> {
    montar(modo, "")
}

fn assinado() -> Vec<u8> {
    assinado_como(Modo::default())
}

/// Acrescenta uma segunda assinatura por gravação incremental, cobrindo tudo.
fn assinar_de_novo(mut pdf: Vec<u8>, modo: Modo) -> Vec<u8> {
    let anterior = String::from_utf8_lossy(&pdf).rsplit_once("startxref\n").unwrap().1.lines().next().unwrap().to_owned();
    let posicao = pdf.len();
    pdf.extend(format!("6 0 obj\n{}\nendobj\n", dicionario(modo, "")).into_bytes());
    let tabela = pdf.len();
    pdf.extend(
        format!("xref\n6 1\n{posicao:010} 00000 n \ntrailer\n<< /Size 7 /Root 1 0 R /Prev {anterior} >>\nstartxref\n{tabela}\n%%EOF\n")
            .into_bytes(),
    );
    selar(pdf, modo, "")
}

fn pdf(laudo: &Laudo, campo: &str) -> Vec<String> {
    valores(laudo, "PDF", campo)
}

const INTEGROS: &str = "Íntegros: são os que foram assinados";
const CONFERE: &str = "Confere com o certificado que veio no arquivo";
const ALERTA: &str = "A assinatura digital não confere";

#[test]
fn assinatura_que_confere_sem_dizer_que_e_autentico() {
    let laudo = laudo_de("assinado.pdf", &assinado());
    assert_eq!(pdf(&laudo, "Assinatura 1: o que ela cobre"), ["O arquivo inteiro"]);
    assert_eq!(pdf(&laudo, "Assinatura 1: bytes assinados"), [INTEGROS]);
    assert_eq!(pdf(&laudo, "Assinatura 1: conferência"), [CONFERE]);
    assert_eq!(pdf(&laudo, "Assinatura 1: hora declarada pelo assinador"), ["05/03/2025 14:07:09 (UTC+00:00)"]);
    assert_eq!(pdf(&laudo, "Assinatura 1: certificado válido até"), ["05/03/2034 14:07:09 (UTC+00:00)"]);
    assert!(pdf(&laudo, "Assinatura 1: titular do certificado")[0].contains("Diretora de Teste"));
    assert!(pdf(&laudo, "Cadeia e revogação")[0].starts_with("Não verificadas"));
    assert!(alertas(&laudo).is_empty(), "{:?}", laudo.alertas);
    let tudo = format!("{:?}", metadados(&laudo, "PDF")).to_lowercase();
    assert!(!tudo.contains("autêntic"), "{tudo}");
    // O nome no certificado fica no app.
    assert!(!laudo.para_fora().para_json().unwrap().contains("Diretora de Teste"));
    let nao_sai = metadados(&laudo, "PDF").iter().find(|d| d.campo.ends_with("titular do certificado")).unwrap();
    assert!(!nao_sai.liberado && matches!(nao_sai.valor, Valor::Texto(_)));
}

#[test]
fn byte_alterado_e_conteudo_acrescentado() {
    let mut alterado = assinado();
    let onde = alterado.windows(8).position(|j| j == b"/Count 1").unwrap();
    alterado[onde + 7] = b'2';
    let laudo = laudo_de("alterado.pdf", &alterado);
    assert_eq!(pdf(&laudo, "Assinatura 1: bytes assinados"), ["ALTERADOS depois de assinados"]);
    assert_eq!(pdf(&laudo, "Assinatura 1: conferência"), [CONFERE]);
    assert!(alertas(&laudo).contains(&ALERTA), "{:?}", laudo.alertas);

    let mut acrescido = assinado();
    acrescido.extend_from_slice(b"% acrescentado depois\n");
    let laudo = laudo_de("acrescido.pdf", &acrescido);
    assert_eq!(pdf(&laudo, "Assinatura 1: o que ela cobre"), ["Só até certo ponto: há conteúdo acrescentado depois"]);
    assert_eq!(pdf(&laudo, "Assinatura 1: bytes assinados"), [INTEGROS]);
    assert!(!alertas(&laudo).contains(&ALERTA));
}

#[test]
fn assinatura_estragada_nao_trava() {
    let mut estragado = assinado();
    let onde = estragado.windows(11).position(|j| j == b"/Contents <").unwrap() + 11;
    estragado[onde..onde + 40].copy_from_slice(&[b'f'; 40]);
    let laudo = laudo_de("estragado.pdf", &estragado);
    assert_eq!(pdf(&laudo, "Assinatura 1: conferência"), ["Não conferida: o app não entende o formato desta assinatura"]);
}

const NAO_CONFERIDA: &str = "Não conferida: o app não entende o formato desta assinatura";

#[test]
fn carimbo_do_tempo_nao_e_assinatura_nem_adulteracao() {
    let carimbado = assinado_como(Modo { carimbo: true, ..Default::default() });
    let laudo = laudo_de("carimbado.pdf", &carimbado);
    assert_eq!(pdf(&laudo, "Assinaturas digitais"), ["0"]);
    assert_eq!(pdf(&laudo, "Carimbos do tempo"), ["1"]);
    assert_eq!(pdf(&laudo, "Carimbo do tempo 1: bytes carimbados"), ["Íntegros: são os que foram carimbados"]);
    assert_eq!(pdf(&laudo, "Carimbo do tempo 1: conferência"), [CONFERE]);
    assert_eq!(pdf(&laudo, "Carimbo do tempo 1: hora do carimbo"), ["05/03/2025 14:07:09 (UTC+00:00)"]);
    assert!(alertas(&laudo).is_empty(), "{:?}", laudo.alertas);

    let mut alterado = carimbado;
    let onde = alterado.windows(8).position(|j| j == b"/Count 1").unwrap();
    alterado[onde + 7] = b'2';
    let laudo = laudo_de("alterado.pdf", &alterado);
    assert_eq!(pdf(&laudo, "Carimbo do tempo 1: bytes carimbados"), ["ALTERADOS depois de carimbados"]);
    assert_eq!(alertas(&laudo), [ALERTA]);
}

#[test]
fn assinante_identificado_pela_chave_entre_varios_certificados() {
    let certo = assinado_como(Modo { pela_chave: Some(true), ..Default::default() });
    let laudo = laudo_de("chave.pdf", &certo);
    assert_eq!(pdf(&laudo, "Assinatura 1: conferência"), [CONFERE]);
    assert!(pdf(&laudo, "Assinatura 1: titular do certificado")[0].contains("Diretora"));

    // Nenhum certificado tem a chave procurada, e há mais de um: não se escolhe no palpite.
    let sem = assinado_como(Modo { pela_chave: Some(false), ..Default::default() });
    let laudo = laudo_de("sem-chave.pdf", &sem);
    assert_eq!(pdf(&laudo, "Assinatura 1: conferência"), [NAO_CONFERIDA]);
    assert!(alertas(&laudo).is_empty(), "{:?}", laudo.alertas);
}

#[test]
fn rsa_pss_com_o_sal_que_os_parametros_dizem() {
    let laudo = laudo_de("pss.pdf", &assinado_como(Modo { sal_pss: Some(20), ..Default::default() }));
    assert_eq!(pdf(&laudo, "Assinatura 1: conferência"), [CONFERE]);
    assert!(alertas(&laudo).is_empty(), "{:?}", laudo.alertas);
    // Parâmetro que não corresponde ao que foi usado: a conta é feita com o declarado.
    let trocado = assinado_como(Modo { sal_pss: Some(20), sal_declarado: Some(32), ..Default::default() });
    let laudo = laudo_de("pss-trocado.pdf", &trocado);
    assert_eq!(pdf(&laudo, "Assinatura 1: conferência"), ["NÃO confere com o certificado que veio no arquivo"]);
}

#[test]
fn atributos_fora_da_ordem_do_der_nao_viram_adulteracao() {
    let laudo = laudo_de("ordem.pdf", &assinado_como(Modo { fora_de_ordem: true, ..Default::default() }));
    assert_eq!(pdf(&laudo, "Assinatura 1: conferência"), [CONFERE]);
    assert_eq!(pdf(&laudo, "Assinatura 1: bytes assinados"), [INTEGROS]);
    assert!(alertas(&laudo).is_empty(), "{:?}", laudo.alertas);
}

#[test]
fn conteudo_escondido_no_buraco_da_faixa() {
    let arquivo = montar(Modo::default(), " /Lixo (conteudo nao assinado) /Mais <00>");
    let laudo = laudo_de("buraco.pdf", &arquivo);
    assert_eq!(pdf(&laudo, "Assinatura 1: o que ela cobre"), ["A faixa assinada não é a que uma assinatura normal usa"]);
    assert_eq!(pdf(&laudo, "Assinatura 1: conferência"), [NAO_CONFERIDA]);
    assert_eq!(alertas(&laudo), [ALERTA]);
}

#[test]
fn a_primeira_de_duas_assinaturas_nao_e_suspeita() {
    let laudo = laudo_de("duas.pdf", &assinar_de_novo(assinado(), Modo::default()));
    assert_eq!(pdf(&laudo, "Assinatura 1: o que ela cobre"), [ANTES_DA_SEGUINTE]);
    assert_eq!(pdf(&laudo, "Assinatura 2: o que ela cobre"), ["O arquivo inteiro"]);
    assert_eq!(pdf(&laudo, "Assinatura 1: conferência"), [CONFERE]);
    assert_eq!(pdf(&laudo, "Assinatura 2: conferência"), [CONFERE]);
    assert!(!alertas(&laudo).contains(&ALERTA));
    assert!(!alertas(&laudo).contains(&"Há conteúdo depois da última assinatura"));
}

const ANTES_DA_SEGUINTE: &str =
    "O documento como estava quando foi feita; o que veio depois está coberto por uma assinatura posterior que confere";
