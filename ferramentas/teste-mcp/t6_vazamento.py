import sys, os, time, json, subprocess, zipfile; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("t6_vazamento"); p = d / "provas"
C = "CANARIO"
casos = {}
def arq(nome, dados):
    a = p / nome; a.write_bytes(dados.encode("utf-8") if isinstance(dados, str) else dados); casos[nome] = a; return a
app = f'''<?xml version="1.0"?><Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes">
<Application>Microsoft Office Word</Application><Company>{C}-empresa</Company><HeadingPairs><vt:vector size="2" baseType="variant"><vt:variant><vt:lpstr>Title</vt:lpstr></vt:variant><vt:variant><vt:i4>2</vt:i4></vt:variant></vt:vector></HeadingPairs>
<TitlesOfParts><vt:vector size="2" baseType="lpstr"><vt:lpstr>{C}-TITULO-DE-PARTE gabarito da questao 1 B</vt:lpstr><vt:lpstr>{C}-TITULO-2</vt:lpstr></vt:vector></TitlesOfParts></Properties>'''
a = p / "doc.docx"
zipar(a, [("[Content_Types].xml", '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>'),
  ("word/document.xml", f"<w:document><w:t>{C}-CORPO</w:t></w:document>"), ("word/comments.xml", f"<c>{C}-COMENTARIO-REVISAO</c>"),
  ("docProps/app.xml", app),
  ("word/_rels/document.xml.rels", f'<Relationships><Relationship Type="x/attachedTemplate" TargetMode="External" Target="https://srv.example/m.dotx?token={C}-TOKEN-NA-URL"/></Relationships>')])
casos["doc.docx"] = a
pd = pdf({"Title": "t"}).replace(b"/MediaBox [0 0 200 200]", b"/MediaBox [0 0 200 200] /Annots [6 0 R]")
pd += f"6 0 obj\n<< /Type /Annot /Subtype /Text /Rect [0 0 9 9] /Contents ({C}-COMENTARIO-PDF) >>\nendobj\n7 0 obj\n<< /Type /Filespec /F ({C}-nome-anexo.txt) /EF << /F 8 0 R >> >>\nendobj\n8 0 obj\n<< /Length 20 >>\nstream\n{C}-CONTEUDO-ANEXO\nendstream\nendobj\n".encode()
arq("texto.pdf", pd)
arq("dados.json", json.dumps({"aluno": f"{C}-nome", "senha": f"{C}-senha", "gabarito": [f"{C}-q1", f"{C}-q2"]}))
arq("dados.xml", f'<?xml version="1.0"?><provas><aluno cpf="{C}-cpf">{C}-nome</aluno><gabarito>{C}-gab</gabarito></provas>')
arq("pagina.html", f'<!DOCTYPE HTML>\n<html>\n<head>\n<title>{C}-titulo</title>\n<meta name="description" content="{C}-meta">\n<meta name="token" content="{C}-token-meta">\n</head>\n<body>{C}-CORPO</body>\n</html>\n')
arq("desenho.svg", f'<svg xmlns="http://www.w3.org/2000/svg"><desc>{C}-desc</desc><text>{C}-CORPO</text></svg>')
arq("contato.vcf", f"BEGIN:VCARD\r\nVERSION:3.0\r\nFN:{C}-nome\r\nTEL:{C}-11999998888\r\nEMAIL:{C}@x.com\r\nNOTE:{C}-nota secreta\r\nEND:VCARD\r\n")
arq("agenda.ics", f"BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nSUMMARY:{C}-assunto\r\nDESCRIPTION:{C}-descricao completa do evento\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n")
arq("lista.plist", f'<?xml version="1.0"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd"><plist version="1.0"><dict><key>token</key><string>{C}-token</string></dict></plist>')
arq("notas.txt", f"{C}-CORPO linha 1\n" * 5)
arq("tabela.csv", f"{C}-cab1,{C}-cab2\n{C}-v1,{C}-v2\n")
arq("mensagem.eml", f"From: a@b\r\nSubject: {C}-assunto\r\n\r\n{C}-CORPO\r\n")
arq("legenda.srt", f"1\r\n00:00:01,000 --> 00:00:02,000\r\n{C}-CORPO\r\n")
arq("chaves.json", json.dumps({"Title": f"{C}-v-title", "Author": f"{C}-v-author", "Description": f"{C}-v-description", "Comment": f"{C}-v-comment", "Keywords": [f"{C}-v-keywords"], "Subject": f"{C}-v-subject"}))
s = Servidor(d)
for nome, a in casos.items():
    t, e, _ = s.analisar(a)
    try:
        l = laudo(t)
    except Exception:
        res(f"vazamento: {nome}", "laudo", t[:200], "INFO"); continue
    (d / (nome + ".laudo.json")).write_text(json.dumps(l, ensure_ascii=False, indent=1), encoding="utf-8")
    def achar(obj):
        import re
        return sorted(set(re.findall(C + r"[\w@.\-]*", json.dumps(obj, ensure_ascii=False))))
    sec = achar(l["secoes"]) + achar(l["alertas"]); bru = achar(l.get("campos_brutos", []))
    conteudo = [x for x in bru + sec if not any(k in x for k in ("empresa", "TOKEN", "anexo.txt"))]
    res(f"vazamento: {nome}", "sem texto/conteúdo do documento", f"em campos_brutos={bru} | em secoes/alertas={sec} | resposta={len(t)} chars", "FALHOU" if conteudo else "PASSOU")

# tamanho da resposta
g = p / "muitos.json"; g.write_text(json.dumps({f"campo{i}": "v" * 1000 for i in range(5000)}))
t, e, _ = s.analisar(g)
res("tamanho máximo de resposta (JSON de 5 MB)", "pequena o bastante para a IA (~100 mil chars no Claude Code)", f"{len(t)} chars", "FALHOU" if len(t) > 150_000 else "PASSOU")
# todos os campos_brutos de um PDF comum
t, e, _ = s.analisar(casos["texto.pdf"])
brutos = laudo(t).get("campos_brutos", [])
ok("campos_brutos não vão para a IA", "só a contagem", brutos, not isinstance(brutos, list))
s.fechar()
