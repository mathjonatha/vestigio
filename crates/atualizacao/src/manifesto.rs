//! O que se diz de uma versão publicada, e a assinatura disso.

use p256::ecdsa::signature::{Signer, Verifier};
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

/// A parte pública da chave do dono (P-256, ponto não comprimido, em hexadecimal). A
/// privada nunca entra no repositório.
const CHAVE_DO_DONO: &str = include_str!("../chave-publica.txt");

/// Maior executável aceito.
const MAX_TAMANHO: u64 = 300 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifesto {
    pub versao: String,
    /// Do executável publicado.
    pub tamanho: u64,
    pub sha256: String,
    /// O que mudou, em frases curtas.
    pub novidades: Vec<String>,
}

impl Manifesto {
    /// Só devolve o que a chave do dono assinou e faz sentido.
    pub fn conferir(json: &[u8], assinatura: &str) -> Result<Self, &'static str> {
        Self::conferir_com(json, assinatura, CHAVE_DO_DONO)
    }

    fn conferir_com(json: &[u8], assinatura: &str, chave: &str) -> Result<Self, &'static str> {
        const NAO_CONFERE: &str = "a versão publicada não está assinada pelo dono do projeto, e foi recusada";
        let chave = de_hex(chave).and_then(|b| VerifyingKey::from_sec1_bytes(&b).ok()).ok_or(NAO_CONFERE)?;
        let assinatura = de_hex(assinatura).and_then(|b| Signature::from_slice(&b).ok()).ok_or(NAO_CONFERE)?;
        chave.verify(json, &assinatura).map_err(|_| NAO_CONFERE)?;
        let lido: Self = serde_json::from_slice(json).map_err(|_| "a descrição da versão publicada não foi entendida")?;
        let hash_certo = lido.sha256.len() == 64 && lido.sha256.bytes().all(|b| b.is_ascii_hexdigit());
        if partes(&lido.versao).is_none() || !hash_certo || !(1..=MAX_TAMANHO).contains(&lido.tamanho) {
            return Err("a descrição da versão publicada não faz sentido");
        }
        Ok(lido)
    }
}

/// `maior.menor.correcao`, só números.
fn partes(versao: &str) -> Option<[u32; 3]> {
    let numeros: Vec<u32> = versao.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    numeros.try_into().ok()
}

/// `nova` é maior que `atual`? Uma versão antiga assinada não volta a ser instalada.
pub fn maior(nova: &str, atual: &str) -> bool {
    matches!((partes(nova), partes(atual)), (Some(n), Some(a)) if n > a)
}

/// Para quem publica: a assinatura de `json` em hexadecimal, com a chave privada em
/// hexadecimal.
pub fn assinar(json: &[u8], privada: &str) -> Option<String> {
    let chave = SigningKey::from_slice(&de_hex(privada)?).ok()?;
    let assinatura: Signature = chave.sign(json);
    Some(em_hex(&assinatura.to_bytes()))
}

/// A parte pública de uma chave privada.
pub fn chave_publica(privada: &str) -> Option<String> {
    let chave = SigningKey::from_slice(&de_hex(privada)?).ok()?;
    Some(em_hex(chave.verifying_key().to_sec1_point(false).as_bytes()))
}

pub(crate) fn em_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn de_hex(texto: &str) -> Option<Vec<u8>> {
    let limpo = texto.trim().as_bytes();
    if limpo.is_empty() || !limpo.len().is_multiple_of(2) {
        return None;
    }
    limpo.chunks(2).map(|par| u8::from_str_radix(std::str::from_utf8(par).ok()?, 16).ok()).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    const PRIVADA: &str = "0101010101010101010101010101010101010101010101010101010101010101";

    fn exemplo(versao: &str) -> Vec<u8> {
        let m = Manifesto { versao: versao.into(), tamanho: 10, sha256: "a".repeat(64), novidades: vec!["Uma frase".into()] };
        serde_json::to_vec(&m).unwrap()
    }

    #[test]
    fn so_vale_o_que_a_chave_assinou() {
        let json = exemplo("1.2.3");
        let publica = chave_publica(PRIVADA).unwrap();
        let assinatura = assinar(&json, PRIVADA).unwrap();
        assert_eq!(Manifesto::conferir_com(&json, &assinatura, &publica).unwrap().versao, "1.2.3");
        // Um byte trocado, outra chave, assinatura vazia ou torta.
        let mut trocado = json.clone();
        trocado[12] ^= 1;
        assert!(Manifesto::conferir_com(&trocado, &assinatura, &publica).is_err());
        let outra = chave_publica(&"02".repeat(32)).unwrap();
        assert!(Manifesto::conferir_com(&json, &assinatura, &outra).is_err());
        for ruim in ["", "zz", "00", &assinatura[2..]] {
            assert!(Manifesto::conferir_com(&json, ruim, &publica).is_err(), "{ruim}");
        }
        // A chave deste projeto é outra: nada assinado aqui vale no app.
        assert!(Manifesto::conferir(&json, &assinatura).is_err());
    }

    #[test]
    fn assinado_mas_sem_sentido_nao_passa() {
        let publica = chave_publica(PRIVADA).unwrap();
        for json in [exemplo("1.2"), exemplo("1.2.x"), exemplo("../1.0.0"), b"{}".to_vec()] {
            let assinatura = assinar(&json, PRIVADA).unwrap();
            assert!(Manifesto::conferir_com(&json, &assinatura, &publica).is_err());
        }
    }

    #[test]
    fn compara_por_numero_e_nunca_volta() {
        assert!(maior("0.10.0", "0.9.9") && maior("1.0.0", "0.99.99") && maior("0.1.1", "0.1.0"));
        assert!(!maior("0.1.0", "0.1.0") && !maior("0.0.9", "0.1.0") && !maior("abc", "0.1.0"));
    }

    #[test]
    fn a_chave_do_dono_e_uma_chave() {
        assert!(VerifyingKey::from_sec1_bytes(&de_hex(CHAVE_DO_DONO).unwrap()).is_ok());
    }
}
