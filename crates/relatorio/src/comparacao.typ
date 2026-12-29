// A comparação de dois arquivos. Tudo o que veio de arquivo chega por `dados.json` e entra
// como texto: nada daqui é avaliado como código.
#let d = json("dados.json")
#let cor(nome) = rgb(d.cores.at(nome))

#set document(title: "Comparação de arquivos", author: d.app)
#set page(paper: "a4", margin: 20mm, footer: context {
  set text(size: 8pt, fill: cor("apagado"))
  grid(columns: (1fr, auto), gutter: 12pt, d.rodape, [página #counter(page).display("1 de 1", both: true)])
})
#set text(font: ("Inter",), size: 9.5pt, fill: cor("texto"), lang: "pt", region: "br", hyphenate: false)
#set par(justify: false, leading: 0.55em, spacing: 0.9em)
#show "\u{200b}": box()
#show heading: set text(font: ("Geist", "Inter"), weight: "medium")
#show heading.where(level: 1): set text(size: 20pt)
#show heading.where(level: 2): set text(size: 13pt)
#show heading.where(level: 2): set block(above: 20pt, below: 8pt)
#set table(
  stroke: (x, y) => (bottom: 0.5pt + cor("borda")),
  fill: (x, y) => if y == 0 { cor("suave") },
  inset: (x: 6pt, y: 5pt),
  align: left + top,
)

#text(weight: "medium", fill: cor("destaque"), d.app)
#heading(level: 1, "Comparação de arquivos")
#block(width: 100%, inset: (left: 8pt, y: 3pt), stroke: (left: 2pt + cor("destaque")), {
  text(weight: "medium", size: 11pt, d.frase)
  if d.ressalva != "" { linebreak(); text(fill: cor("secundario"), d.ressalva) }
})

#table(
  columns: (24pt, 1fr),
  table.header(text(weight: "medium", size: 8pt, ""), text(weight: "medium", size: 8pt, "Arquivo")),
  ..d.arquivos.map(a => (text(weight: "medium", a.at(0)), a.at(1))).flatten(),
)

#for b in d.blocos {
  heading(level: 2, b.titulo)
  if b.linhas.len() == 0 {
    text(fill: cor("secundario"), b.vazio)
  } else {
    for l in b.linhas { block(spacing: 0.5em, "• " + l) }
  }
}

#if d.metadados.len() > 0 {
  heading(level: 2, "Metadados que diferem")
  table(
    columns: (112pt, 1fr, 1fr),
    table.header(..("Campo", "A", "B").map(n => text(weight: "medium", size: 8pt, n))),
    ..d.metadados.map(l => (text(weight: "medium", l.at(0)), l.at(1), l.at(2))).flatten(),
  )
}

#if d.partes.len() > 0 {
  heading(level: 2, "Partes do arquivo")
  for l in d.partes { block(spacing: 0.5em, "• " + l) }
}
