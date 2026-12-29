//! Para quem publica uma versão:
//!   assinar chave <arquivo>                       cria a chave privada e mostra a pública
//!   assinar versao <chave> <exe> <pasta> <frase>… grava o manifesto e a assinatura em <pasta>

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use atualizacao::{ASSINATURA, MANIFESTO, Manifesto, VERSAO, assinar, chave_publica};
use sha2::{Digest, Sha256};
use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn criar_chave(destino: &Path) -> Result<(), String> {
    if destino.exists() {
        return Err("já existe um arquivo nesse lugar, e uma chave não se sobrescreve".into());
    }
    let mut bytes = [0u8; 32];
    // SAFETY: o tamanho é o do buffer.
    unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.ok().map_err(|e| e.to_string())?;
    let privada = hex(&bytes);
    let publica = chave_publica(&privada).ok_or("a chave sorteada não serve; tente de novo")?;
    fs::write(destino, privada).map_err(|e| e.to_string())?;
    println!("{publica}");
    Ok(())
}

fn publicar(chave: &Path, exe: &Path, pasta: &Path, novidades: &[String]) -> Result<(), String> {
    let texto = |e: std::io::Error| e.to_string();
    let bytes = fs::read(exe).map_err(texto)?;
    let manifesto = Manifesto {
        versao: VERSAO.into(),
        tamanho: bytes.len() as u64,
        sha256: hex(&Sha256::digest(&bytes)),
        novidades: novidades.to_vec(),
    };
    let json = serde_json::to_vec_pretty(&manifesto).map_err(|e| e.to_string())?;
    let assinatura = assinar(&json, &fs::read_to_string(chave).map_err(texto)?).ok_or("a chave não serve")?;
    // O que vai ser publicado tem de passar pela mesma conferência do app.
    Manifesto::conferir(&json, &assinatura)?;
    fs::write(pasta.join(MANIFESTO), json).and_then(|()| fs::write(pasta.join(ASSINATURA), assinatura)).map_err(texto)?;
    println!("versão {VERSAO} assinada");
    Ok(())
}

fn main() -> ExitCode {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let feito = match argumentos.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["chave", destino] => criar_chave(Path::new(destino)),
        ["versao", chave, exe, pasta, ..] => publicar(Path::new(chave), Path::new(exe), Path::new(pasta), &argumentos[4..]),
        _ => Err("uso: assinar chave <arquivo> | assinar versao <chave> <exe> <pasta> <novidade>...".into()),
    };
    match feito {
        Ok(()) => ExitCode::SUCCESS,
        Err(motivo) => {
            eprintln!("{motivo}");
            ExitCode::FAILURE
        }
    }
}
