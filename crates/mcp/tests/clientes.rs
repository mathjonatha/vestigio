//! Os adaptadores, sempre em pastas temporárias: nenhuma configuração real é tocada.

use std::fs;
use std::path::{Path, PathBuf};

use mcp::clientes::{Adaptador, CHAVE, Cliente, Entrada, Erro, Pastas};
use mcp::{Armazem, Central, Linha, Resultado, Situacao};

const EXE: &str = r"C:\Apps\Vestigio\vestigio.exe";

struct Cena {
    _temporaria: tempfile::TempDir,
    raiz: PathBuf,
    pastas: Pastas,
    copias: PathBuf,
}

/// Todos os programas "instalados", sem nenhum arquivo de configuração.
fn cena() -> Cena {
    let temporaria = tempfile::tempdir().unwrap();
    let raiz = temporaria.path().to_owned();
    let pastas = Pastas::dentro_de(&raiz);
    for pasta in [".claude", ".codex", ".gemini", ".lmstudio", ".cursor"] {
        fs::create_dir_all(pastas.usuario.join(pasta)).unwrap();
    }
    fs::create_dir_all(pastas.appdata.join("Claude")).unwrap();
    fs::create_dir_all(pastas.appdata.join(r"Code\User")).unwrap();
    let copias = raiz.join("copias");
    Cena { _temporaria: temporaria, raiz, pastas, copias }
}

impl Cena {
    fn adaptador(&self, cliente: Cliente) -> Adaptador<'_> {
        Adaptador { cliente, pastas: &self.pastas, copias: &self.copias }
    }

    fn central(&self) -> Central {
        Central::nova(Armazem::em(self.raiz.join("config")), self.pastas.clone(), EXE)
    }

    fn linha(&self, cliente: Cliente) -> Linha {
        self.central().quadro().clientes.into_iter().find(|l| l.cliente == cliente).unwrap()
    }
}

/// Configurações de um usuário, com formatação própria que não pode mudar.
fn exemplos(cliente: Cliente) -> Vec<String> {
    if cliente == Cliente::Codex {
        return vec![
            "# minhas preferências\nmodel = \"x\"   # comentário\n\n[mcp_servers.outro]\ncommand = 'npx'\nargs = [ \"-y\",\"z\" ]\n".into(),
            "model = \"x\"\r\n\r\n[profiles.a]\r\nnivel = 2\r\n".into(),
            "\u{feff}model = \"x\"".into(),
            "mcp_servers = { outro = { command = \"a\" } }\n".into(),
            String::new(),
        ];
    }
    let mapa = if cliente == Cliente::VsCode { "servers" } else { "mcpServers" };
    vec![
        format!(
            "{{\n    \"tema\": \"escuro\",\n    \"{mapa}\": {{\n        \"outro\": {{\"command\":\"npx\",   \"args\": []}}\n    }},\n    \"z\": [1,2 , 3]\n}}\n"
        ),
        format!("{{\r\n\t\"{mapa}\": {{}},\r\n\t\"a\": \"}} , {{ \\\" texto\"\r\n}}"),
        "{\n  \"numStartups\": 12,\n  \"projects\": {\"C:\\\\x\": {\"mcpServers\": {}}}\n}".into(),
        format!("{{\"{mapa}\":{{\"outro\":{{\"command\":\"a\"}}}},\"b\":1.50}}"),
        "\u{feff}{}".into(),
        "{ }\n".into(),
        String::new(),
    ]
}

fn escrever(arquivo: &Path, conteudo: &str) {
    fs::create_dir_all(arquivo.parent().unwrap()).unwrap();
    fs::write(arquivo, conteudo).unwrap();
}

/// O que sobra depois de tirar a nossa chave deve ter o mesmo significado de antes.
fn sem_a_nossa(cliente: Cliente, texto: &str) -> serde_json::Value {
    let texto = texto.trim_start_matches('\u{feff}');
    let mut valor: serde_json::Value = if cliente == Cliente::Codex {
        let documento: toml_edit::DocumentMut = texto.parse().unwrap();
        serde_json::json!({ "toml": documento.to_string() })
    } else if texto.trim().is_empty() {
        serde_json::json!({})
    } else {
        serde_json::from_str(texto).unwrap()
    };
    let mapa = if cliente == Cliente::VsCode { "servers" } else { "mcpServers" };
    if let Some(objeto) = valor.get_mut(mapa).and_then(|m| m.as_object_mut()) {
        objeto.remove(CHAVE);
        if objeto.is_empty() {
            valor.as_object_mut().unwrap().remove(mapa);
        }
    }
    valor
}

#[test]
fn conectar_e_desconectar_devolve_byte_a_byte() {
    for cliente in Cliente::TODOS {
        for original in exemplos(cliente) {
            let c = cena();
            let adaptador = c.adaptador(cliente);
            let arquivo = adaptador.arquivo();
            escrever(&arquivo, &original);

            adaptador.conectar(EXE).unwrap();
            let conectado = fs::read_to_string(&arquivo).unwrap();
            let leitura = adaptador.estado().unwrap();
            assert_eq!(leitura.entrada, Entrada::Presente { comando: EXE.into() }, "{cliente:?}\n{conectado}");
            assert!(leitura.intocavel.is_none(), "{cliente:?} gravou algo inválido:\n{conectado}");
            assert!(conectado.contains(CHAVE));
            // Conectar de novo não muda nada.
            adaptador.conectar(EXE).unwrap();
            assert_eq!(fs::read_to_string(&arquivo).unwrap(), conectado);

            adaptador.desconectar().unwrap();
            assert_eq!(fs::read_to_string(&arquivo).unwrap(), original, "{cliente:?}");
            assert_eq!(fs::read_dir(&c.copias).unwrap().count(), 0, "cópias esquecidas");
        }
    }
}

#[test]
fn arquivo_que_nao_existia_deixa_de_existir() {
    for cliente in Cliente::TODOS {
        let c = cena();
        let adaptador = c.adaptador(cliente);
        adaptador.conectar(EXE).unwrap();
        assert!(adaptador.arquivo().is_file());
        adaptador.desconectar().unwrap();
        assert!(!adaptador.arquivo().exists(), "{cliente:?}");
    }
}

#[test]
fn se_outro_mudou_o_arquivo_sai_so_a_nossa_chave() {
    for cliente in Cliente::TODOS {
        for original in exemplos(cliente) {
            let c = cena();
            let adaptador = c.adaptador(cliente);
            let arquivo = adaptador.arquivo();
            escrever(&arquivo, &original);
            adaptador.conectar(EXE).unwrap();
            // O programa acrescenta algo dele depois.
            let mudado = fs::read_to_string(&arquivo).unwrap();
            let mudado = if cliente == Cliente::Codex {
                format!("{mudado}\n[novo]\nvalor = 1 # deles\n")
            } else {
                mudado.replacen('{', "{\"novo\": 1, ", 1)
            };
            fs::write(&arquivo, &mudado).unwrap();

            adaptador.desconectar().unwrap();
            let depois = fs::read_to_string(&arquivo).unwrap();
            assert_eq!(adaptador.estado().unwrap().entrada, Entrada::Ausente, "{cliente:?}\n{depois}");
            assert!(!depois.contains(CHAVE), "{depois}");
            assert!(depois.contains("novo"));
            if cliente == Cliente::Codex {
                assert!(depois.contains("valor = 1 # deles"));
                assert_eq!(depois.contains("# comentário"), original.contains("# comentário"));
            } else {
                let mut esperado = sem_a_nossa(cliente, &original);
                esperado.as_object_mut().unwrap().insert("novo".into(), 1.into());
                assert_eq!(sem_a_nossa(cliente, &depois), esperado, "{cliente:?}\n{depois}");
            }
        }
    }
}

#[test]
fn a_insercao_preserva_o_resto_do_arquivo() {
    let c = cena();
    let adaptador = c.adaptador(Cliente::Cursor);
    let original = "{\r\n\t\"b\":   1,\r\n\t\"mcpServers\": {\r\n\t\t\"outro\": {\"command\": \"a\"}\r\n\t},\r\n\t\"a\": 2\r\n}\r\n";
    escrever(&adaptador.arquivo(), original);
    adaptador.conectar(EXE).unwrap();
    let conectado = fs::read_to_string(adaptador.arquivo()).unwrap();
    let inicio = conectado.find(",\r\n\t\t\"vestigio\"").unwrap();
    let fim = conectado.find("\r\n\t},\r\n\t\"a\"").unwrap();
    assert_eq!(format!("{}{}", &conectado[..inicio], &conectado[fim..]), original);
    assert!(conectado.contains("\r\n\t\t\t\"command\": \"C:\\\\Apps"), "{conectado}");
}

#[test]
fn arquivo_com_comentarios_ou_invalido_nao_e_tocado() {
    for (cliente, ruim) in [
        (Cliente::VsCode, "{\n  // meus servidores\n  \"servers\": {},\n}\n"),
        (Cliente::GeminiCli, "{ \"mcpServers\": "),
        (Cliente::LmStudio, "[1]"),
        (Cliente::ClaudeDesktop, "{\"mcpServers\": []}"),
        (Cliente::Codex, "model = "),
        (Cliente::Codex, "mcp_servers = 1\n"),
    ] {
        let c = cena();
        let adaptador = c.adaptador(cliente);
        escrever(&adaptador.arquivo(), ruim);
        let erro = adaptador.conectar(EXE).unwrap_err();
        assert!(matches!(erro, Erro::Manual { .. }), "{erro}");
        assert_eq!(fs::read_to_string(adaptador.arquivo()).unwrap(), ruim);
        assert!(adaptador.trecho(EXE).contains(CHAVE) && adaptador.trecho(EXE).contains(cliente.id()));
    }
}

#[test]
fn o_trecho_colado_em_arquivo_com_comentarios_e_reconhecido() {
    let c = cena();
    let central = c.central();
    let arquivo = c.adaptador(Cliente::VsCode).arquivo();
    escrever(&arquivo, "{\n  // comentário\n  \"servers\": {}\n}\n");

    let Resultado::ColarTrecho { trecho, .. } = central.conectar(Cliente::VsCode).unwrap() else { panic!("devia pedir o trecho") };
    assert!(matches!(c.linha(Cliente::VsCode).situacao, Situacao::ComErro(m) if m.contains("colar")));
    let colado = format!("{{\n  // comentário /* e \"aspas\" */\n  \"url\": \"http://x\",{},\n}}\n", &trecho[1..trecho.len() - 1]);
    escrever(&arquivo, &colado);
    assert_eq!(c.linha(Cliente::VsCode).situacao, Situacao::Conectado);
    // Desconectar tira a permissão mesmo sem poder editar o arquivo.
    let erro = central.desconectar(Cliente::VsCode).unwrap_err();
    assert!(erro.contains("permissão foi desligada"), "{erro}");
    assert!(!c.linha(Cliente::VsCode).autorizado);
    assert_eq!(fs::read_to_string(&arquivo).unwrap(), colado);
}

#[test]
fn estados_de_um_programa() {
    let c = cena();
    let central = c.central();
    fs::remove_dir(c.pastas.usuario.join(".cursor")).unwrap();
    assert_eq!(c.linha(Cliente::Cursor).situacao, Situacao::NaoInstalado);
    assert!(central.conectar(Cliente::Cursor).is_err());

    assert_eq!(c.linha(Cliente::Codex).situacao, Situacao::Disponivel);
    assert_eq!(central.conectar(Cliente::Codex), Ok(Resultado::Feito));
    let linha = c.linha(Cliente::Codex);
    assert_eq!((linha.situacao, linha.autorizado, linha.pode_desconectar), (Situacao::Conectado, true, true));
    assert_eq!(central.quadro().na_nuvem().collect::<Vec<_>>(), ["Codex"]);

    // O app mudou de lugar.
    let movido = Central::nova(Armazem::em(c.raiz.join("config")), c.pastas.clone(), r"D:\novo\vestigio.exe");
    let codex = |central: &Central| central.quadro().clientes.into_iter().find(|l| l.cliente == Cliente::Codex).unwrap().situacao;
    assert!(matches!(codex(&movido), Situacao::ComErro(m) if m.contains("outro executável")));
    movido.conectar(Cliente::Codex).unwrap();
    assert_eq!(codex(&movido), Situacao::Conectado);
    movido.desconectar(Cliente::Codex).unwrap();
    assert!(!c.adaptador(Cliente::Codex).arquivo().exists(), "reconectar não pode perder o original");

    // Entrada apagada por fora.
    central.conectar(Cliente::Codex).unwrap();
    fs::write(c.adaptador(Cliente::Codex).arquivo(), "").unwrap();
    assert!(matches!(c.linha(Cliente::Codex).situacao, Situacao::ComErro(m) if m.contains("não está")));

    central.conectar(Cliente::LmStudio).unwrap();
    assert_eq!(central.quadro().na_nuvem().collect::<Vec<_>>(), ["Codex"]);
}

#[test]
fn caminhos_de_cada_programa() {
    let mut c = cena();
    let arquivo = |c: &Cena, cliente| c.adaptador(cliente).arquivo().strip_prefix(&c.raiz).unwrap().to_owned();
    assert_eq!(arquivo(&c, Cliente::ClaudeCode), Path::new(r"usuario\.claude.json"));
    assert_eq!(arquivo(&c, Cliente::ClaudeDesktop), Path::new(r"appdata\Claude\claude_desktop_config.json"));
    fs::create_dir_all(c.pastas.localappdata.join(r"Packages\Claude_abc123")).unwrap();
    assert_eq!(
        arquivo(&c, Cliente::ClaudeDesktop),
        Path::new(r"local\Packages\Claude_abc123\LocalCache\Roaming\Claude\claude_desktop_config.json")
    );
    c.pastas.claude = Some(c.raiz.join("outra"));
    c.pastas.codex = Some(c.raiz.join("codex"));
    assert_eq!(arquivo(&c, Cliente::ClaudeCode), Path::new(r"outra\.claude.json"));
    assert_eq!(arquivo(&c, Cliente::Codex), Path::new(r"codex\config.toml"));
}

#[test]
fn pastas_permitidas_e_config_ilegivel() {
    let c = cena();
    let central = c.central();
    central.adicionar_pasta(&c.raiz.join("usuario")).unwrap();
    central.adicionar_pasta(&c.raiz.join(r"usuario\.codex\..")).unwrap();
    assert_eq!(central.quadro().pastas.len(), 1);
    assert!(central.adicionar_pasta(&c.raiz.join("nao-existe")).is_err());
    assert!(central.adicionar_pasta(Path::new(r"\\localhost\c$")).is_err());
    let pasta = central.quadro().pastas[0].clone();
    central.remover_pasta(&pasta).unwrap();
    assert!(central.quadro().pastas.is_empty());

    central.conectar(Cliente::Codex).unwrap();
    fs::write(c.raiz.join(r"config\mcp.json"), "lixo").unwrap();
    let quadro = central.quadro();
    assert!(quadro.config_ilegivel && quadro.na_nuvem().next().is_none());
}
