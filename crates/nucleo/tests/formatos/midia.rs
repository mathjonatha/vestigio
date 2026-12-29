//! MP4, MOV, MP3 e HEIC montados byte a byte; a leitura é do ExifTool.

use nucleo::{Laudo, analisar};

use crate::comum::{criar, exiftool, laudo_de, valores};

fn caixa(tipo: &[u8; 4], partes: &[&[u8]]) -> Vec<u8> {
    let conteudo = partes.concat();
    [&(8 + conteudo.len() as u32).to_be_bytes()[..], tipo, &conteudo].concat()
}

/// Caixa com um byte de versão e três de marcas, zerados.
fn completa(tipo: &[u8; 4], partes: &[&[u8]]) -> Vec<u8> {
    caixa(tipo, &[&[0; 4], &partes.concat()])
}

fn be32(valores: &[u32]) -> Vec<u8> {
    valores.iter().flat_map(|v| v.to_be_bytes()).collect()
}

/// Cabeçalho do filme: criado em 05/03/2024 14:07:09 (segundos desde 1904), 2 segundos.
fn mvhd() -> Vec<u8> {
    let criado = 3_792_492_429;
    completa(
        b"mvhd",
        &[
            &be32(&[criado, criado, 1000, 2000, 0x1_0000]),
            &[1, 0],
            &[0; 10],
            &be32(&[0x1_0000, 0, 0, 0, 0x1_0000, 0, 0, 0, 0x4000_0000]),
            &[0; 24],
            &be32(&[2]),
        ],
    )
}

fn mp4() -> Vec<u8> {
    let etiqueta = |nome: &[u8; 4], valor: &str| caixa(nome, &[&caixa(b"data", &[&be32(&[1, 0]), valor.as_bytes()])]);
    let lista =
        caixa(b"ilst", &[&etiqueta(b"\xA9nam", "Aula de teste"), &etiqueta(b"\xA9ART", "Maria"), &etiqueta(b"\xA9too", "Gravador 1.0")]);
    let manipulador = completa(b"hdlr", &[&[0; 4], b"mdirappl", &[0; 9]]);
    let meta = completa(b"meta", &[&manipulador, &lista]);
    let ftyp = caixa(b"ftyp", &[b"isom\0\0\x02\0isomiso2mp41"]);
    [ftyp, caixa(b"moov", &[&mvhd(), &caixa(b"udta", &[&meta])])].concat()
}

fn mov() -> Vec<u8> {
    // Texto do QuickTime: tamanho, idioma e os bytes.
    let texto = |nome: &[u8; 4], valor: &str| caixa(nome, &[&(valor.len() as u16).to_be_bytes(), &[0x55, 0xC4], valor.as_bytes()]);
    let dados = caixa(b"udta", &[&texto(b"\xA9nam", "Aula de teste"), &texto(b"\xA9swr", "Camera 2")]);
    [caixa(b"ftyp", &[b"qt  \0\0\0\0qt  "]), caixa(b"moov", &[&mvhd(), &dados])].concat()
}

/// ID3v2.4 seguido de quadros MPEG.
fn mp3() -> Vec<u8> {
    let mut campos = Vec::new();
    for (nome, valor) in [("TIT2", "Aula de teste"), ("TPE1", "Maria"), ("TALB", "Curso"), ("TSSE", "Gravador 1.0")] {
        campos.extend(nome.as_bytes());
        campos.extend(be32(&[valor.len() as u32 + 1]));
        campos.extend([0, 0, 3]);
        campos.extend(valor.as_bytes());
    }
    // O tamanho do ID3 usa 7 bits por byte.
    let tamanho = campos.len() as u32;
    let sincrono = [21, 14, 7, 0].map(|d| ((tamanho >> d) & 0x7F) as u8);
    let mut quadro = vec![0xFF, 0xFB, 0x90, 0x00];
    quadro.resize(417, 0);
    [&b"ID3\x04\x00\x00"[..], &sincrono, &campos, &quadro.repeat(4)].concat()
}

/// HEIC com uma imagem de 64×48 declarada; o conteúdo da imagem não é válido.
fn heic() -> Vec<u8> {
    let montar = |inicio_dos_dados: u32| {
        let manipulador = completa(b"hdlr", &[&[0; 4], b"pict", &[0; 13]]);
        let principal = completa(b"pitm", &[&[0, 1]]);
        let posicoes = completa(b"iloc", &[&[0x44, 0, 0, 1, 0, 1, 0, 0, 0, 1], &be32(&[inicio_dos_dados, 4])]);
        let item = caixa(b"infe", &[&[2, 0, 0, 0, 0, 1, 0, 0], b"hvc1\0"]);
        let itens = completa(b"iinf", &[&[0, 1], &item]);
        let dimensoes = caixa(b"ipco", &[&completa(b"ispe", &[&be32(&[64, 48])])]);
        let propriedades = caixa(b"iprp", &[&dimensoes, &completa(b"ipma", &[&[0, 0, 0, 1, 0, 1, 1, 1]])]);
        let meta = completa(b"meta", &[&manipulador, &principal, &posicoes, &itens, &propriedades]);
        [caixa(b"ftyp", &[b"heic\0\0\0\0mif1heic"]), meta].concat()
    };
    let inicio = montar(0).len() as u32 + 8;
    [montar(inicio), caixa(b"mdat", &[&[0; 4]])].concat()
}

fn conferir(laudo: &Laudo, nome: &str, esperado: &[(&str, &str)]) {
    assert!(laudo.falhas.is_empty(), "{nome}: {:?}", laudo.falhas);
    assert!(laudo.alertas.is_empty(), "{nome}: {:?}", laudo.alertas);
    for (campo, valor) in esperado {
        assert_eq!(valores(laudo, "ExifTool", campo), [*valor], "{nome}: {campo}");
    }
}

#[test]
fn video_e_audio() {
    if exiftool().is_none() {
        return;
    }
    let sem_fuso = "05/03/2024 14:07:09 (fuso não informado)";
    conferir(
        &laudo_de("aula.mp4", &mp4()),
        "mp4",
        &[
            ("Título", "Aula de teste"),
            ("Autor", "Maria"),
            ("Programa", "Gravador 1.0"),
            ("Data de criação", sem_fuso),
            ("Duração", "2.00 s"),
        ],
    );
    conferir(
        &laudo_de("aula.mov", &mov()),
        "mov",
        &[("Título", "Aula de teste"), ("Programa", "Camera 2"), ("Data de criação", sem_fuso), ("Duração", "2.00 s")],
    );
    conferir(
        &laudo_de("aula.mp3", &mp3()),
        "mp3",
        &[
            ("Título", "Aula de teste"),
            ("Autor", "Maria"),
            ("Álbum", "Curso"),
            ("Programa", "Gravador 1.0"),
            ("Taxa de bits do áudio", "128 kbps"),
            ("Taxa de amostragem (Hz)", "44100"),
        ],
    );
}

#[test]
fn heic_com_exif() {
    let Some(programa) = exiftool() else { return };
    let (_pasta, caminho) = criar("foto.heic", &heic());
    let gravou = std::process::Command::new(programa)
        .args(["-config", "", "-overwrite_original", "-EXIF:Make=Fabrica", "-EXIF:Artist=Maria"])
        .args(["-EXIF:DateTimeOriginal=2024:03:05 14:07:09", "-EXIF:OffsetTimeOriginal=-03:00"])
        .arg(&caminho)
        .status()
        .unwrap();
    assert!(gravou.success());
    let mut laudo = analisar(&caminho).unwrap();
    // A imagem do teste não é válida: o Windows não a abre para ler texto, e o laudo diz.
    let antes = laudo.falhas.len();
    laudo.falhas.retain(|f| f.analisador != "texto na imagem");
    assert!(antes - laudo.falhas.len() <= 1);
    conferir(
        &laudo,
        "heic",
        &[
            ("Autor", "Maria"),
            ("Fabricante da câmera", "Fabrica"),
            ("Capturado em", "05/03/2024 14:07:09 (UTC-03:00)"),
            ("Dimensões", "64x48"),
        ],
    );
}

#[test]
fn midia_corrompida_gera_laudo() {
    for (nome, mut conteudo) in [("a.mp4", mp4()), ("a.mov", mov()), ("a.mp3", mp3()), ("a.heic", heic())] {
        conteudo.truncate(conteudo.len().min(60));
        let laudo = laudo_de(nome, &conteudo);
        assert!(laudo.secoes.len() >= 3, "{nome}");
    }
}
