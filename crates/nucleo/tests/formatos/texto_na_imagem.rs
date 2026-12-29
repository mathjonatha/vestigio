//! OCR do Windows sobre imagens desenhadas pelo próprio teste. Precisa do pacote de
//! reconhecimento em português; sem ele, o teste confere que a falta é dita.

use std::path::Path;
use std::process::Command;

use nucleo::Laudo;

use crate::comum::{falhas, laudo_de, valores};
use crate::office::zip;

/// PNG com as linhas em preto sobre branco, desenhado pelo Windows.
pub fn png_com_texto(linhas: &[&str], giro: i32) -> Vec<u8> {
    let pasta = tempfile::tempdir().unwrap();
    let destino = pasta.path().join("t.png");
    desenhar(linhas, giro, &destino);
    std::fs::read(destino).unwrap()
}

pub fn desenhar(linhas: &[&str], giro: i32, destino: &Path) {
    // O texto vai por arquivo, para os acentos não passarem pela linha de comando.
    let pasta = tempfile::tempdir().unwrap();
    let entrada = pasta.path().join("linhas.txt");
    std::fs::write(&entrada, linhas.join("\n")).unwrap();
    let altura = 80 + 60 * linhas.len();
    let roteiro = format!(
        "Add-Type -AssemblyName System.Drawing; $b = New-Object System.Drawing.Bitmap 1500, {altura}; \
         $g = [System.Drawing.Graphics]::FromImage($b); $g.Clear('White'); $g.TextRenderingHint = 'AntiAlias'; \
         $g.TranslateTransform(750, {meio}); $g.RotateTransform({giro}); $g.TranslateTransform(-750, -{meio}); \
         $f = New-Object System.Drawing.Font 'Times New Roman', 24; $y = 40; \
         foreach ($l in [IO.File]::ReadAllLines('{entrada}', [Text.Encoding]::UTF8)) {{ \
         $g.DrawString($l, $f, [System.Drawing.Brushes]::Black, 30, $y); $y += 60 }}; \
         $b.Save('{saida}', [System.Drawing.Imaging.ImageFormat]::Png)",
        meio = altura / 2,
        entrada = entrada.display(),
        saida = destino.display(),
    );
    let feito = Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &roteiro]).output().unwrap();
    assert!(destino.is_file(), "{}", String::from_utf8_lossy(&feito.stderr));
}

fn lido(laudo: &Laudo) -> String {
    valores(laudo, "Texto na imagem", "Texto lido na imagem").join("\n")
}

const LINHAS: &[&str] = &["Uma função quadrática tem raízes iguais a três e cinco.", "Qual é a soma dos coeficientes da equação?"];

#[test]
fn le_texto_em_portugues_de_imagem_e_de_figura_de_dentro() {
    let figura = png_com_texto(LINHAS, 0);
    let laudo = laudo_de("foto.png", &figura);
    let falha = falhas(&laudo, "texto na imagem");
    if falha.iter().any(|m| m.contains("português")) {
        eprintln!("AVISO: sem OCR em português neste Windows; teste PULADO.");
        return;
    }
    assert!(falha.is_empty(), "{falha:?}");
    let texto = lido(&laudo);
    for trecho in ["função quadrática", "raízes iguais", "coeficientes da equação"] {
        assert!(texto.contains(trecho), "{texto}");
    }
    assert!(!laudo.para_fora().para_json().unwrap().contains("quadrática"));

    let laudo = laudo_de("p.zip", &zip(&[("print.png", &figura)]));
    let filho = &laudo.filhos[0];
    assert!(filho.dados.iter().any(|d| d.valor.to_string().contains("função quadrática") && !d.liberado), "{filho:?}");
    assert!(!laudo.para_fora().para_json().unwrap().contains("quadrática"));
}

#[test]
fn imagem_sem_texto_nao_vira_dado_nem_falha() {
    let laudo = laudo_de("v.png", &crate::imagens::png());
    assert!(lido(&laudo).is_empty() && falhas(&laudo, "texto na imagem").is_empty(), "{:?}", laudo.falhas);
}
