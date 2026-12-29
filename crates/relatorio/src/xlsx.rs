//! A planilha. Todo valor vindo de arquivo é gravado como texto, número ou data, nunca
//! como fórmula.

use nucleo::{Dado, Data, Laudo, Valor};
use rust_xlsxwriter::{Color, ExcelDateTime, Format, FormatAlign, FormatBorder, Workbook, Worksheet, XlsxError};

use crate::conteudo::{self, Aviso};
use crate::{APP, Erro, Relatorio, leitura, paleta, texto};

/// Limite do Excel, em unidades UTF-16.
const CELULA: usize = 32_767;
/// Acima disto o Excel arredonda: o número vai como texto.
const MAIOR_EXATO: u64 = 999_999_999_999_999;

struct Coluna {
    titulo: &'static str,
    largura: f64,
}

const fn coluna(titulo: &'static str, largura: f64) -> Coluna {
    Coluna { titulo, largura }
}

/// Os formatos de uma célula comum: borda fina embaixo, alinhada no alto e quebrando.
fn base() -> Format {
    Format::new()
        .set_align(FormatAlign::Top)
        .set_text_wrap()
        .set_border_bottom(FormatBorder::Thin)
        .set_border_bottom_color(Color::RGB(paleta::BORDA))
        .set_font_color(Color::RGB(paleta::TEXTO))
}

fn colorido(cor: u32) -> Format {
    base().set_font_color(Color::RGB(cor)).set_bold()
}

/// Uma aba com a faixa de título, o cabeçalho e o que a impressão precisa.
struct Aba<'a> {
    folha: &'a mut Worksheet,
    linha: u32,
    colunas: usize,
    /// Valores cortados por não caberem numa célula.
    cortes: &'a mut Vec<String>,
}

impl<'a> Aba<'a> {
    fn nova(folha: &'a mut Worksheet, nome: &str, colunas: &[Coluna], cortes: &'a mut Vec<String>) -> Result<Self, XlsxError> {
        folha.set_name(nome)?;
        folha.set_screen_gridlines(false);
        let marca = Format::new().set_bold().set_font_size(14).set_font_color(Color::RGB(paleta::DESTAQUE));
        folha.write_string_with_format(0, 0, format!("{APP} · {nome}"), &marca)?;
        let cabecalho = base().set_bold().set_background_color(Color::RGB(paleta::SUAVE));
        for (i, c) in colunas.iter().enumerate() {
            folha.set_column_width(i as u16, c.largura)?;
            folha.write_string_with_format(1, i as u16, c.titulo, &cabecalho)?;
        }
        folha.set_freeze_panes(2, 0)?;
        folha.set_repeat_rows(0, 1)?;
        folha.set_landscape();
        folha.set_paper_size(9); // A4
        folha.set_print_fit_to_pages(1, 0);
        Ok(Self { folha, linha: 2, colunas: colunas.len(), cortes })
    }

    fn texto(&mut self, coluna: u16, valor: &str, formato: Format) -> Result<(), XlsxError> {
        let (mut valor, _) = texto::visivel(valor, |_| true);
        let tamanho = valor.encode_utf16().count();
        if tamanho > CELULA {
            let aviso = format!("… [cortado: {tamanho} caracteres no total; o valor inteiro está no JSON]");
            let mut cabe = CELULA - aviso.encode_utf16().count();
            valor = valor.chars().take_while(|c| cabe.checked_sub(c.len_utf16()).map(|r| cabe = r).is_some()).collect();
            valor.push_str(&aviso);
            let onde = format!("{}, linha {}: {tamanho} caracteres", self.folha.name(), self.linha + 1);
            self.cortes.push(onde);
        }
        // Se alguém editar a célula, o Excel continua a tratá-la como texto.
        let formato = if valor.starts_with(['=', '+', '-', '@']) { formato.set_quote_prefix() } else { formato };
        self.folha.write_string_with_format(self.linha, coluna, valor, &formato)?;
        Ok(())
    }

    fn valor(&mut self, coluna: u16, valor: &Valor) -> Result<(), XlsxError> {
        match valor {
            Valor::Texto(t) => self.texto(coluna, t, base()),
            Valor::Numero { numero } if numero.unsigned_abs() <= MAIOR_EXATO => {
                let formato = base().set_num_format("#,##0").set_align(FormatAlign::Left);
                self.folha.write_number_with_format(self.linha, coluna, *numero as f64, &formato)?;
                Ok(())
            }
            Valor::Bytes { bytes } if *bytes <= MAIOR_EXATO => {
                let formato = base().set_num_format("#,##0\" bytes\"").set_align(FormatAlign::Left);
                self.folha.write_number_with_format(self.linha, coluna, *bytes as f64, &formato)?;
                Ok(())
            }
            Valor::Data { data } => match data_excel(data) {
                Some(excel) => {
                    // O fuso vai no formato: a célula continua sendo uma data.
                    let fuso = match data.fuso {
                        Some(f) => {
                            format!("UTC{}", jiff::Zoned::new(jiff::Timestamp::UNIX_EPOCH, jiff::tz::TimeZone::fixed(f)).strftime("%:z"))
                        }
                        None => "fuso não informado".to_owned(),
                    };
                    let formato = base().set_num_format(format!("dd/mm/yyyy hh:mm:ss\" ({fuso})\"")).set_align(FormatAlign::Left);
                    self.folha.write_datetime_with_format(self.linha, coluna, &excel, &formato)?;
                    Ok(())
                }
                None => self.texto(coluna, &valor.to_string(), base()),
            },
            _ => self.texto(coluna, &valor.to_string(), base()),
        }
    }

    fn proxima(&mut self) {
        self.linha += 1;
    }

    /// Liga o filtro sobre o que foi escrito.
    fn fechar(self) -> Result<(), XlsxError> {
        if self.colunas > 1 {
            self.folha.autofilter(1, 0, self.linha.max(3) - 1, self.colunas as u16 - 1)?;
        }
        Ok(())
    }
}

/// O Excel só conta datas a partir de 1900.
fn data_excel(data: &Data) -> Option<ExcelDateTime> {
    let d = data.local;
    let ano = u16::try_from(d.year()).ok().filter(|a| (1900..=9999).contains(a))?;
    ExcelDateTime::from_ymd(ano, d.month().unsigned_abs(), d.day().unsigned_abs())
        .and_then(|e| e.and_hms(d.hour().unsigned_abs().into(), d.minute().unsigned_abs(), d.second().unsigned_abs()))
        .ok()
}

/// O nome do arquivo, ou o caminho quando outro tem o mesmo nome.
fn rotulo<'a>(laudo: &'a Laudo, todos: &[Laudo]) -> &'a str {
    if todos.iter().filter(|l| l.nome == laudo.nome).count() > 1 { &laudo.caminho } else { &laudo.nome }
}

fn resumo(folha: &mut Worksheet, laudos: &[Laudo], por_ia: bool, cortes: &mut Vec<String>) -> Result<(), XlsxError> {
    let colunas = [
        coluna("Arquivo", 34.0),
        coluna("Caminho", 60.0),
        coluna("Tipo real", 24.0),
        coluna("Tamanho", 18.0),
        coluna("Falhas", 10.0),
        coluna("Alertas", 10.0),
        coluna("Alertas e falhas", 50.0),
        coluna("História do arquivo", 70.0),
    ];
    let mut aba = Aba::nova(folha, "Resumo", &colunas, cortes)?;
    for laudo in laudos {
        let avisos = conteudo::avisos(laudo, por_ia);
        aba.texto(0, &laudo.nome, base())?;
        aba.texto(1, &laudo.caminho, base())?;
        for (i, valor) in [(2, conteudo::tipo_real(laudo)), (3, conteudo::tamanho(laudo))] {
            match valor {
                Some(v) => aba.valor(i, v)?,
                None => aba.texto(i, "não informado", base())?,
            }
        }
        for (i, grave) in [(4, true), (5, false)] {
            let quantos = avisos.iter().filter(|a| a.grave == grave).count();
            aba.folha.write_number_with_format(aba.linha, i, quantos as f64, &base())?;
        }
        let texto = if avisos.is_empty() {
            "nenhum".to_owned()
        } else {
            avisos.iter().map(|a| format!("{}: {}", a.rotulo, a.titulo)).collect::<Vec<_>>().join("\n")
        };
        let formato = match avisos.iter().map(|a| a.grave).max() {
            Some(true) => colorido(paleta::PERIGO),
            Some(false) => colorido(paleta::ATENCAO),
            None => base(),
        };
        aba.texto(6, &texto, formato)?;
        aba.texto(7, &leitura::historia(laudo).join("\n"), base())?;
        aba.proxima();
    }
    aba.fechar()
}

fn dados(folha: &mut Worksheet, laudos: &[Laudo], cortes: &mut Vec<String>) -> Result<(), XlsxError> {
    let colunas = [
        coluna("Arquivo", 30.0),
        coluna("Seção", 24.0),
        coluna("Campo", 22.0),
        coluna("Valor", 72.0),
        coluna("Fonte", 36.0),
        coluna("Certeza", 10.0),
    ];
    let mut aba = Aba::nova(folha, "Dados", &colunas, cortes)?;
    for laudo in laudos {
        for secao in &laudo.secoes {
            let titulo = conteudo::titulo_secao(secao.tipo, secao.grupo.as_deref());
            for dado in leitura::juntar(&secao.dados).iter() {
                aba.texto(0, rotulo(laudo, laudos), base())?;
                aba.texto(1, &titulo, base())?;
                aba.texto(2, &dado.campo, base())?;
                match &dado.valor {
                    // Hash é texto, em fonte de largura fixa.
                    Valor::Texto(t) if t.len() >= 32 && t.bytes().all(|b| b.is_ascii_hexdigit()) => {
                        aba.texto(3, t, base().set_font_name("Consolas"))?;
                    }
                    valor => aba.valor(3, valor)?,
                }
                aba.texto(4, &dado.fonte, base().set_font_color(Color::RGB(paleta::SECUNDARIO)))?;
                let (palavra, _, cor) = conteudo::certeza(dado.certeza);
                aba.texto(5, palavra, colorido(cor))?;
                aba.proxima();
            }
        }
    }
    aba.fechar()
}

fn alertas(folha: &mut Worksheet, laudos: &[Laudo], por_ia: bool, cortes: &mut Vec<String>) -> Result<(), XlsxError> {
    let colunas = [
        coluna("Arquivo", 30.0),
        coluna("Tipo", 10.0),
        coluna("Título", 50.0),
        coluna("Descrição", 70.0),
        coluna("O que foi achado", 70.0),
    ];
    let mut aba = Aba::nova(folha, "Alertas", &colunas, cortes)?;
    for laudo in laudos {
        for Aviso { rotulo: tipo, titulo, descricao, achados, grave } in conteudo::avisos(laudo, por_ia) {
            aba.texto(0, rotulo(laudo, laudos), base())?;
            aba.texto(1, tipo, colorido(if grave { paleta::PERIGO } else { paleta::ATENCAO }))?;
            aba.texto(2, &titulo, base())?;
            aba.texto(3, &descricao, base())?;
            aba.texto(4, &achados.join("\n"), base())?;
            aba.proxima();
        }
    }
    aba.fechar()
}

fn historia(folha: &mut Worksheet, laudos: &[Laudo], cortes: &mut Vec<String>) -> Result<(), XlsxError> {
    let colunas = [
        coluna("Arquivo", 30.0),
        coluna("Etapa", 18.0),
        coluna("O que se sabe", 60.0),
        coluna("Data", 30.0),
        coluna("Peso", 14.0),
        coluna("Fonte", 32.0),
        coluna("Detalhe", 40.0),
        coluna("O que não mostra", 60.0),
    ];
    let mut aba = Aba::nova(folha, "História", &colunas, cortes)?;
    for laudo in laudos {
        for p in &laudo.cadeia {
            aba.texto(0, rotulo(laudo, laudos), base())?;
            aba.texto(1, leitura::etapa(p.etapa), base())?;
            aba.texto(2, &p.frase, base())?;
            if let Some(data) = p.quando {
                aba.valor(3, &Valor::Data { data })?;
            }
            aba.texto(4, leitura::peso(p.peso), base())?;
            aba.texto(5, &p.fonte, base().set_font_color(Color::RGB(paleta::SECUNDARIO)))?;
            aba.texto(6, p.detalhe.as_deref().unwrap_or_default(), base())?;
            aba.texto(7, &p.nao_mostra, base())?;
            aba.proxima();
        }
        for lacuna in &laudo.lacunas {
            aba.texto(0, rotulo(laudo, laudos), base())?;
            aba.texto(1, "Não se sabe", base())?;
            aba.texto(2, lacuna, base())?;
            aba.proxima();
        }
    }
    aba.fechar()
}

fn datas(folha: &mut Worksheet, laudos: &[Laudo], cortes: &mut Vec<String>) -> Result<(), XlsxError> {
    let colunas = [
        coluna("Arquivo", 30.0),
        coluna("De onde", 30.0),
        coluna("Data", 30.0),
        coluna("O quê", 30.0),
        coluna("Fonte", 32.0),
        coluna("Certeza", 10.0),
        coluna("Contradita", 12.0),
        coluna("Faixa, quando falta o fuso", 60.0),
    ];
    let mut aba = Aba::nova(folha, "Linha do tempo", &colunas, cortes)?;
    for laudo in laudos {
        for m in &laudo.linha_do_tempo {
            aba.texto(0, rotulo(laudo, laudos), base())?;
            aba.texto(1, leitura::grupo_de_datas(m.do_sistema), base())?;
            aba.valor(2, &Valor::Data { data: m.quando })?;
            aba.texto(3, &m.o_que, base())?;
            aba.texto(4, &m.fonte, base().set_font_color(Color::RGB(paleta::SECUNDARIO)))?;
            let (palavra, _, cor) = conteudo::certeza(m.certeza);
            aba.texto(5, palavra, colorido(cor))?;
            aba.texto(6, if m.contradito { "sim" } else { "" }, base())?;
            aba.texto(7, &leitura::faixa(m).unwrap_or_default(), base())?;
            aba.proxima();
        }
    }
    aba.fechar()
}

fn de_dentro(folha: &mut Worksheet, laudos: &[Laudo], cortes: &mut Vec<String>) -> Result<(), XlsxError> {
    let colunas = [
        coluna("Arquivo", 30.0),
        coluna("Arquivo de dentro", 40.0),
        coluna("Tipo, tamanho e onde", 40.0),
        coluna("SHA-256", 66.0),
        coluna("Campo", 24.0),
        coluna("Valor", 60.0),
        coluna("Fonte", 32.0),
        coluna("Certeza", 10.0),
    ];
    let mut aba = Aba::nova(folha, "Arquivos de dentro", &colunas, cortes)?;
    for laudo in laudos {
        for ramo in leitura::filhos(laudo) {
            let dados = leitura::juntar(&ramo.filho.dados);
            // Sem dados, uma linha mesmo assim: o arquivo está lá.
            let linhas: Vec<Option<&Dado>> = match dados.is_empty() {
                true => vec![None],
                false => dados.iter().map(Some).collect(),
            };
            for dado in linhas {
                aba.texto(0, rotulo(laudo, laudos), base())?;
                aba.texto(1, &format!("{}{}", "› ".repeat(ramo.nivel), leitura::titulo_do_filho(ramo.filho)), base())?;
                aba.texto(2, &leitura::sobre_o_filho(laudo, ramo.filho), base())?;
                aba.texto(3, &ramo.filho.sha256, base().set_font_name("Consolas"))?;
                if let Some(dado) = dado {
                    aba.texto(4, &dado.campo, base())?;
                    aba.valor(5, &dado.valor)?;
                    aba.texto(6, &dado.fonte, base().set_font_color(Color::RGB(paleta::SECUNDARIO)))?;
                    let (palavra, _, cor) = conteudo::certeza(dado.certeza);
                    aba.texto(7, palavra, colorido(cor))?;
                }
                aba.proxima();
            }
        }
    }
    aba.fechar()
}

fn contradicoes(folha: &mut Worksheet, laudos: &[Laudo], cortes: &mut Vec<String>) -> Result<(), XlsxError> {
    let colunas = [
        coluna("Arquivo", 30.0),
        coluna("O que não combina", 40.0),
        coluna("Força", 10.0),
        coluna("Dado", 22.0),
        coluna("Valor", 50.0),
        coluna("Fonte", 32.0),
        coluna("Explicação comum", 60.0),
    ];
    let mut aba = Aba::nova(folha, "Contradições", &colunas, cortes)?;
    for laudo in laudos {
        for c in &laudo.contradicoes {
            // Uma linha por evidência, para filtrar por dado ou por fonte.
            for dado in &c.evidencias {
                aba.texto(0, rotulo(laudo, laudos), base())?;
                aba.texto(1, &c.titulo, base())?;
                aba.texto(2, conteudo::forca(c.forca), colorido(paleta::ATENCAO))?;
                aba.texto(3, &dado.campo, base())?;
                aba.valor(4, &dado.valor)?;
                aba.texto(5, &dado.fonte, base().set_font_color(Color::RGB(paleta::SECUNDARIO)))?;
                aba.texto(6, &c.explicacao, base())?;
                aba.proxima();
            }
        }
    }
    aba.fechar()
}

fn cobertura(folha: &mut Worksheet, laudos: &[Laudo], cortes: &mut Vec<String>) -> Result<(), XlsxError> {
    let colunas = [coluna("Arquivo", 30.0), coluna("Situação", 18.0), coluna("O quê", 40.0), coluna("Explicação", 80.0)];
    let mut aba = Aba::nova(folha, "Cobertura", &colunas, cortes)?;
    for laudo in laudos {
        let verificadas = conteudo::verificacoes(laudo).into_iter().flat_map(|(s, nomes)| nomes.into_iter().map(move |n| (s, n, "")));
        let ausentes = laudo.ausencias.iter().map(|a| ("Não encontrado", &*a.o_que, &*a.explicacao));
        for (situacao, o_que, explicacao) in verificadas.chain(ausentes) {
            aba.texto(0, rotulo(laudo, laudos), base())?;
            aba.texto(1, situacao, base())?;
            aba.texto(2, o_que, base())?;
            aba.texto(3, explicacao, base())?;
            aba.proxima();
        }
    }
    aba.fechar()
}

fn sobre(folha: &mut Worksheet, relatorio: &Relatorio, cortes: Vec<String>) -> Result<(), XlsxError> {
    let mut ignorados = Vec::new();
    let mut aba = Aba::nova(folha, "Sobre", &[coluna("Sobre este laudo", 110.0)], &mut ignorados)?;
    let mut linhas = vec![conteudo::titulo(relatorio)];
    linhas.extend(relatorio.pedido_por_ia.then(|| conteudo::PEDIDO_POR_IA.to_owned()));
    linhas.extend(conteudo::capa(relatorio));
    linhas.extend(conteudo::COMO_LER.iter().map(|&(c, texto)| format!("{}: {texto}", conteudo::certeza(c).0)));
    linhas.extend(conteudo::LIMITES.iter().map(|l| format!("Limite: {l}")));
    linhas.extend(relatorio.laudos.iter().filter_map(|l| Some(format!("{}: {}", l.nome, conteudo::brutos(l)?))));
    linhas.extend(cortes.into_iter().map(|c| format!("Valor cortado em {c}. O valor inteiro está no JSON.")));
    for linha in linhas {
        aba.texto(0, &linha, base())?;
        aba.proxima();
    }
    aba.fechar()
}

/// A planilha do laudo.
pub fn xlsx(relatorio: &Relatorio) -> Result<Vec<u8>, Erro> {
    let laudos = relatorio.laudos_do_documento();
    if laudos.is_empty() {
        return Err(Erro::Vazio);
    }
    let mut pasta = Workbook::new();
    let mut cortes = Vec::new();
    // O aviso aparece na aba que abre primeiro, além da "Sobre".
    let primeira = pasta.add_worksheet();
    resumo(primeira, &laudos, relatorio.pedido_por_ia, &mut cortes)?;
    if relatorio.pedido_por_ia {
        let formato = Format::new().set_bold().set_font_color(Color::RGB(paleta::ATENCAO));
        primeira.write_string_with_format(0, 2, conteudo::PEDIDO_POR_IA, &formato)?;
    }
    dados(pasta.add_worksheet(), &laudos, &mut cortes)?;
    alertas(pasta.add_worksheet(), &laudos, relatorio.pedido_por_ia, &mut cortes)?;
    historia(pasta.add_worksheet(), &laudos, &mut cortes)?;
    datas(pasta.add_worksheet(), &laudos, &mut cortes)?;
    de_dentro(pasta.add_worksheet(), &laudos, &mut cortes)?;
    contradicoes(pasta.add_worksheet(), &laudos, &mut cortes)?;
    cobertura(pasta.add_worksheet(), &laudos, &mut cortes)?;
    sobre(pasta.add_worksheet(), &Relatorio { laudos: &laudos, quando: relatorio.quando.clone(), ..*relatorio }, cortes)?;
    Ok(pasta.save_to_buffer()?)
}
