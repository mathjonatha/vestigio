// Modelo do laudo (docs/design-system/laudo.md). Tudo o que veio de arquivo chega por
// `dados.json` e entra como texto: nada daqui é avaliado como código.
#let d = json("dados.json")
#let cor(nome) = rgb(d.cores.at(nome))

// A data do documento vem das opções do PDF, com o fuso.
#set document(title: d.titulo_simples, author: d.app)
#set page(paper: "a4", margin: 20mm, footer: context {
  set text(size: 8pt, fill: cor("apagado"))
  grid(columns: (1fr, auto), gutter: 12pt, d.rodape, [página #counter(page).display("1 de 1", both: true)])
})
#set text(font: ("Inter",), size: 9.5pt, fill: cor("texto"), lang: "pt", region: "br", hyphenate: false)
#set par(justify: false, leading: 0.55em, spacing: 0.9em)
// Onde um trecho sem espaços pode quebrar vem um espaço de largura zero. Ele vira uma
// caixa vazia: dá o mesmo ponto de quebra sem entrar no texto que se copia.
#show "\u{200b}": box()

#show heading: set text(font: ("Geist", "Inter"), weight: "medium")
#show heading.where(level: 1): set text(size: 20pt)
#show heading.where(level: 1): set block(above: 6pt, below: 10pt)
#show heading.where(level: 2): set text(size: 13pt)
#show heading.where(level: 2): set block(above: 20pt, below: 8pt)
#show heading.where(level: 3): set text(size: 10pt)
#show heading.where(level: 3): set block(above: 14pt, below: 6pt)

#set table(
  stroke: (x, y) => (bottom: 0.5pt + cor("borda")),
  fill: (x, y) => if y == 0 { cor("suave") },
  inset: (x: 6pt, y: 5pt),
  align: left + top,
)

#let mono(texto, tamanho: 7.5pt) = text(font: ("Geist Mono", "Inter"), size: tamanho, texto)
#let apoio(texto) = text(size: 8pt, fill: cor("secundario"), texto)
#let estado(rotulo, tom) = text(weight: "medium", fill: cor(tom), rotulo)
#let cabecalho(..nomes) = table.header(..nomes.pos().map(n => text(weight: "medium", size: 8pt, n)))

// `junto`: o aviso vai para a página seguinte com o que vem depois dele.
#let aviso(a, junto) = block(
  width: 100%, breakable: false, sticky: junto, inset: (left: 8pt, y: 3pt), stroke: (left: 2pt + cor(a.tom)),
  {
    estado(a.rotulo, a.tom)
    [: ]
    text(weight: "medium", a.titulo)
    if a.descricao != "" { linebreak(); text(fill: cor("secundario"), a.descricao) }
    for l in a.achados { linebreak(); apoio("› " + l) }
  },
)

// Dados, passos e datas usam a mesma tabela.
// Campos de um conjunto, como os de uma assinatura, vêm sob um subtítulo.
#let celulas(linhas) = {
  let saida = ()
  let anterior = ""
  for l in linhas {
    if l.grupo != anterior {
      let nome = if l.grupo == "" { "Geral" } else { l.grupo }
      saida.push(table.cell(colspan: 3, fill: cor("suave"), text(weight: "medium", nome)))
      anterior = l.grupo
    }
    saida.push(table.cell(breakable: l.longa, text(weight: "medium", l.campo)))
    saida.push(table.cell(breakable: l.longa, {
      if l.mono { mono(l.valor) } else { l.valor }
      linebreak()
      apoio(l.fonte)
    }))
    saida.push(table.cell(breakable: l.longa, estado(l.certeza, l.tom)))
  }
  saida
}
#let tabela(linhas, selo) = table(
  columns: (112pt, 1fr, 56pt),
  cabecalho("Campo", "Valor e fonte", selo),
  ..celulas(linhas),
)

// Capa curta
#block(below: 0pt, text(weight: "medium", fill: cor("destaque"), d.app))
#heading(level: 1, d.titulo)
#for linha in d.capa { block(spacing: 0.4em, apoio(linha)) }
#for nota in d.notas { block(above: 8pt, apoio(nota)) }
#if d.aviso_geral != "" {
  block(width: 100%, above: 10pt, inset: (left: 8pt, y: 4pt), stroke: (left: 2pt + cor("atencao")),
    text(weight: "medium", d.aviso_geral))
}

// Resumo: só com mais de um arquivo
#if d.resumo.len() > 0 {
  heading(level: 2, text(fill: cor("destaque"), "Resumo"))
  table(
    columns: (1fr, 122pt, 92pt, 128pt),
    cabecalho("Arquivo", "Tipo real", "Tamanho", "Alertas e falhas"),
    ..d.resumo.map(r => (
      table.cell(breakable: false, r.nome),
      table.cell(breakable: false, r.tipo),
      table.cell(breakable: false, r.tamanho),
      table.cell(breakable: false, if r.estados.len() == 0 { apoio("nenhum") } else {
        r.estados.map(e => estado(e.rotulo, e.tom) + [: ] + e.texto).join(linebreak())
      }),
    )).flatten(),
  )
}

// Antes dos arquivos, onde ajuda quem recebe.
#heading(level: 2, "Como ler")
#for p in d.como_ler { block(spacing: 0.5em)[#estado(p.rotulo + ":", p.tom) #p.texto] }

// Um bloco por arquivo
#for a in d.arquivos {
  heading(level: 2, a.nome)
  block(sticky: true, mono(a.caminho, tamanho: 8pt))
  for item in a.avisos { aviso(item, a.avisos.len() <= 6) }
  if a.historia.len() > 0 {
    heading(level: 3, "História do arquivo")
    for linha in a.historia { block(spacing: 0.5em, linha) }
  }
  for s in a.origem {
    heading(level: 3, s.titulo)
    tabela(s.linhas, s.selo)
    for nota in s.notas { block(spacing: 0.45em, apoio(nota)) }
  }
  if a.contradicoes.len() > 0 {
    heading(level: 3, "O que não combina")
    for c in a.contradicoes {
      block(sticky: true, above: 8pt, below: 4pt, {
        estado("Indício de força " + c.forca, "atencao")
        [: ]
        text(weight: "medium", c.titulo)
      })
      table(
        columns: (112pt, 1fr),
        cabecalho("Dado", "Valor e fonte"),
        ..c.evidencias.map(l => (
          table.cell(breakable: l.longa, text(weight: "medium", l.campo)),
          table.cell(breakable: l.longa, {
            if l.mono { mono(l.valor) } else { l.valor }
            linebreak()
            apoio(l.fonte)
          }),
        )).flatten(),
      )
      block(above: 4pt, apoio("Explicação comum: " + c.explicacao))
    }
  }
  for s in a.secoes {
    heading(level: 3, s.titulo)
    tabela(s.linhas, s.selo)
  }
  if a.filhos.len() > 0 {
    heading(level: 3, "Arquivos de dentro")
    block(apoio(d.sobre_os_filhos))
    for f in a.filhos {
      pad(left: f.nivel * 10pt, {
        block(sticky: true, above: 8pt, below: 3pt, text(weight: "medium", f.titulo))
        block(spacing: 0.35em, apoio(f.sobre))
        block(spacing: 0.35em, mono("SHA-256 " + f.sha256, tamanho: 6.5pt))
        if f.linhas.len() > 0 { tabela(f.linhas, "Certeza") }
      })
    }
  }
  if a.brutos != "" { block(apoio(a.brutos)) }
  if a.verificacoes.len() > 0 {
    heading(level: 3, "O que foi verificado")
    for linha in a.verificacoes { block(spacing: 0.45em, apoio(linha)) }
  }
}
