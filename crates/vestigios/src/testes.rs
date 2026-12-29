use std::io::Write;

use super::*;
use crate::atalho::testes::{Modelo, montar};

/// 01/03/2026 12:00 UTC.
const QUANDO: u64 = 134_168_400_000_000_000;

fn largo(texto: &str) -> Vec<u8> {
    texto.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn registro_da_lixeira(caminho: &str, tamanho: u64) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(2u64.to_le_bytes());
    b.extend(tamanho.to_le_bytes());
    b.extend(QUANDO.to_le_bytes());
    let caminho = largo(caminho);
    b.extend((caminho.len() as u32 / 2).to_le_bytes());
    b.extend(caminho);
    b
}

fn lista_de_atalhos(destino: &Path, caminho: &str, atalho: &[u8]) {
    let mut cfb = cfb::create(destino).unwrap();
    let mut lista = vec![0u8; 32];
    lista[0] = 4;
    let mut entrada = vec![0u8; 130];
    entrada[88] = 0xA;
    entrada[100..108].copy_from_slice(&QUANDO.to_le_bytes());
    let caminho = caminho.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>();
    entrada[128..130].copy_from_slice(&(caminho.len() as u16 / 2).to_le_bytes());
    lista.extend(entrada);
    lista.extend(caminho);
    lista.extend([0; 4]);
    cfb.create_stream("DestList").unwrap().write_all(&lista).unwrap();
    cfb.create_stream("a").unwrap().write_all(atalho).unwrap();
    cfb.flush().unwrap();
}

fn evento(documento: &str) -> String {
    format!(
        "<Event xmlns='x'><System><EventID>307</EventID><TimeCreated SystemTime='2026-03-01T12:00:00.000Z'/></System>\
         <UserData><DocumentPrinted><Param1>1</Param1><Param2>{documento}</Param2><Param3>ana</Param3><Param4>PC</Param4>\
         <Param5>Sala &amp; 2</Param5><Param6>USB001</Param6><Param7>900</Param7><Param8>3</Param8></DocumentPrinted>\
         </UserData></Event>"
    )
}

/// Só o que casa com o arquivo aparece, de cada origem, com a força dita.
#[test]
fn so_mostra_o_que_casa_com_o_arquivo() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("ata secreta.pdf");
    fs::write(&arquivo, b"%PDF-1.7\n").unwrap();
    let caminho = arquivo.to_str().unwrap();
    let outro = r"C:\Users\x\diario pessoal.pdf";

    let recentes = pasta.path().join("Recent");
    fs::create_dir_all(recentes.join("AutomaticDestinations")).unwrap();
    let lnk = |caminho: &str, tamanho| montar(&Modelo { caminho, tamanho, rotulo: "PENDRIVE", computador: "SALA-3" });
    fs::write(recentes.join("ata.lnk"), lnk(caminho, 9)).unwrap();
    fs::write(recentes.join("copia.lnk"), lnk(r"E:\ata secreta.pdf", 9)).unwrap();
    // Mesmo nome, outro tamanho: não basta.
    fs::write(recentes.join("homonimo.lnk"), lnk(r"E:\velho\ata secreta.pdf", 10)).unwrap();
    fs::write(recentes.join("outro.lnk"), lnk(outro, 9)).unwrap();
    let lista = recentes.join("AutomaticDestinations").join("1b4dd67f29cb1962.automaticDestinations-ms");
    lista_de_atalhos(&lista, caminho, &lnk(caminho, 9));

    let lixeira = pasta.path().join("$Recycle.Bin");
    fs::create_dir_all(lixeira.join("S-1-5-21")).unwrap();
    fs::write(lixeira.join("S-1-5-21").join("$IAAAAAA.pdf"), registro_da_lixeira(caminho, 9)).unwrap();
    fs::write(lixeira.join("S-1-5-21").join("$IBBBBBB.pdf"), registro_da_lixeira(outro, 9)).unwrap();
    let xml = pasta.path().join("eventos.xml");
    let eventos = [evento("Microsoft Word - ata secreta.pdf"), evento("diario pessoal.pdf"), evento(SEM_NOME)].concat();
    fs::write(&xml, eventos).unwrap();

    let locais = Locais {
        recentes: Some(recentes),
        lixeiras: vec![lixeira],
        impressao: Impressao::Arquivo { ligado: true, xml },
        ..Locais::default()
    };
    let consulta = consultar(&locais, &arquivo);
    let texto: String = consulta.dados.iter().map(|d| format!("{}={};", d.campo, d.valor)).collect();
    assert!(consulta.falhas.is_empty(), "{:?}", consulta.falhas);
    for trecho in [
        "Atalho 1: correspondência=Mesmo caminho",
        "Atalho 3: correspondência=Mesmo nome e tamanho",
        "rótulo \"PENDRIVE\", série 1234-ABCD",
        "Atalho 1: computador=SALA-3",
        "Excluído 1: correspondência=Mesmo caminho",
        "Impressão 1: correspondência=Só o mesmo nome",
        "Impressão 1: impressora=Sala & 2",
        " de 5 atalhos e listas: 3 correspondências;",
        "Feita em 3 impressões: 1 correspondência. 1 sem o nome",
    ] {
        assert!(texto.contains(trecho), "{trecho}: {texto}");
    }
    assert!(!texto.contains("diario") && !texto.contains("velho") && !texto.contains("Atalho 4"), "{texto}");

    // No laudo entra na cadeia e na linha do tempo, e nada disso sai do app.
    let mut laudo = nucleo::analisar(&arquivo).unwrap();
    consulta.acrescentar_a(&mut laudo);
    let cadeia: Vec<String> = laudo.cadeia.iter().map(|p| p.frase.to_string()).collect();
    assert!(cadeia.iter().any(|f| f.contains("foi aberto")) && cadeia.iter().any(|f| f.contains("Lixeira")), "{cadeia:?}");
    assert!(cadeia.iter().any(|f| f.contains("impressão")), "{cadeia:?}");
    assert!(!laudo.lacunas.iter().any(|l| l.to_string().contains("abriu, imprimiu")), "{:?}", laudo.lacunas);
    let fora = laudo.para_fora().para_json().unwrap();
    for segredo in ["PENDRIVE", "SALA-3", "Atalho 1", "Lixeira", "impress", "Recentes", "atalho"] {
        assert!(!fora.contains(segredo), "{segredo}: {fora}");
    }
    assert!(fora.contains("quem abriu, imprimiu ou enviou"), "{fora}");
}

#[test]
fn registro_desligado_e_dito_com_o_jeito_de_ligar() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("a.pdf");
    fs::write(&arquivo, b"x").unwrap();
    let xml = pasta.path().join("vazio.xml");
    fs::write(&xml, "").unwrap();
    let locais = Locais { impressao: Impressao::Arquivo { ligado: false, xml }, ..Locais::default() };
    let consulta = consultar(&locais, &arquivo);
    assert_eq!(consulta.dados.len(), 1);
    let texto = consulta.dados[0].valor.to_string();
    assert!(texto.starts_with("Desligado") && texto.contains("Habilitar log") && texto.contains("não liga nada"), "{texto}");
    // Sem nenhum lugar, nada é lido e nada é dito.
    assert!(consultar(&Locais::default(), &arquivo).dados.is_empty());
}

#[test]
fn um_atalho_solto_mostra_o_que_esta_escrito_nele() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("x.lnk");
    fs::write(&arquivo, montar(&Modelo { caminho: r"E:\prova.pdf", tamanho: 7, rotulo: "R", computador: "PC" })).unwrap();
    let mut laudo = nucleo::analisar(&arquivo).unwrap();
    assert!(do_arquivo(&arquivo, &mut laudo));
    let json = laudo.para_json().unwrap();
    assert!(json.contains("Aponta para") && json.contains("prova.pdf"));
    assert!(!laudo.para_fora().para_json().unwrap().contains("prova.pdf"));
}

/// Desligado o registro de recentes, ou sem nada achado, o laudo não deixa parecer que o
/// arquivo nunca foi aberto. Data zerada é "sem data", e não 1601.
#[test]
fn zero_correspondencias_nao_parece_nunca_aberto() {
    let pasta = tempfile::tempdir().unwrap();
    let arquivo = pasta.path().join("a.pdf");
    fs::write(&arquivo, b"x").unwrap();
    let recentes = pasta.path().join("Recent");
    fs::create_dir_all(recentes.join("AutomaticDestinations")).unwrap();
    let procurar = |rastreio| {
        let locais = Locais { recentes: Some(recentes.clone()), rastreio, ..Locais::default() };
        let consulta = consultar(&locais, &arquivo);
        let mut laudo = nucleo::analisar(&arquivo).unwrap();
        let texto: String = consulta.dados.iter().map(|d| d.valor.to_string()).collect();
        consulta.acrescentar_a(&mut laudo);
        (texto, laudo)
    };
    let lacuna = |l: &nucleo::Laudo, trecho: &str| l.lacunas.iter().any(|x| x.to_string().contains(trecho));
    let (texto, laudo) = procurar(Rastreio::Ligado);
    assert!(texto.contains("não prova que o arquivo não foi aberto"), "{texto}");
    assert!(lacuna(&laudo, "não prova que não foi"), "{:?}", laudo.lacunas);
    let (texto, laudo) = procurar(Rastreio::Desligado);
    assert!(texto.contains("itens recentes desligados"), "{texto}");
    assert!(lacuna(&laudo, "itens recentes desligados"), "{:?}", laudo.lacunas);
    let fora = laudo.para_fora().para_json().unwrap();
    assert!(!fora.contains("desligados") && fora.contains("quem abriu, imprimiu ou enviou"), "{fora}");

    // Entrada de lista e registro da Lixeira com a data zerada.
    let caminho = arquivo.to_str().unwrap();
    let lnk = montar(&Modelo { caminho, tamanho: 1, rotulo: "R", computador: "PC" });
    let lista = recentes.join("AutomaticDestinations").join("a.automaticDestinations-ms");
    lista_de_atalhos(&lista, caminho, &lnk);
    let mut cfb = cfb::open_rw(&lista).unwrap();
    let mut destino = Vec::new();
    std::io::Read::read_to_end(&mut cfb.open_stream("DestList").unwrap(), &mut destino).unwrap();
    destino[132..140].fill(0);
    cfb.create_stream("DestList").unwrap().write_all(&destino).unwrap();
    cfb.flush().unwrap();
    drop(cfb);
    let lixeira = pasta.path().join("$Recycle.Bin");
    fs::create_dir_all(lixeira.join("S")).unwrap();
    let mut registro = registro_da_lixeira(caminho, 1);
    registro[16..24].fill(0);
    fs::write(lixeira.join("S").join("$IA.pdf"), registro).unwrap();
    let locais = Locais { recentes: Some(recentes), lixeiras: vec![lixeira], ..Locais::default() };
    let consulta = consultar(&locais, &arquivo);
    let dados: Vec<String> = consulta.dados.iter().map(|d| format!("{}={}", d.campo, d.valor)).collect();
    assert!(dados.iter().any(|d| d.starts_with("Excluído 1: correspondência")), "{dados:?}");
    assert!(!dados.iter().any(|d| d.contains("1601") || d.contains("1969") || d.contains("1970")), "{dados:?}");
    let mut laudo = nucleo::analisar(&arquivo).unwrap();
    consulta.acrescentar_a(&mut laudo);
    assert!(laudo.linha_do_tempo.iter().all(|m| m.fonte.to_string().contains("Sistema") || m.do_sistema));
    assert!(laudo.linha_do_tempo.iter().all(|m| !m.quando.to_string().contains("1601")), "{:?}", laudo.linha_do_tempo);
    assert!(!laudo.linha_do_tempo.iter().any(|m| m.o_que.contains("Atalho") || m.o_que.contains("Excluído")), "{:?}", laudo.linha_do_tempo);
}
