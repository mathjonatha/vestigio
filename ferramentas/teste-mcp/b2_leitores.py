import sys, os, json, io, re, base64, zipfile, subprocess, struct, zlib; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
from vazcomum import *
d = area("b2_leitores"); p = d / "provas"; saida = d / "laudos"; saida.mkdir(); tmp = d / "tmp"; tmp.mkdir()
JPG = base64.b64decode("/9j/4AAQSkZJRgABAQEAYABgAAD/2wBDAAMCAgMCAgMDAwMEAwMEBQgFBQQEBQoHBwYIDAoMDAsKCwsNDhIQDQ4RDgsLEBYQERMUFRUVDA8XGBYUGBIUFRT/wAALCAABAAEBAREA/8QAFAABAAAAAAAAAAAAAAAAAAAACf/EABQQAQAAAAAAAAAAAAAAAAAAAAD/2gAIAQEAAD8AVN//2Q==")
def zipb(ent, com=b""):
    b = io.BytesIO()
    with zipfile.ZipFile(b, "w", zipfile.ZIP_DEFLATED) as z:
        for n, c in ent: z.writestr(n, c)
        z.comment = com
    return b.getvalue()
def exif(nome, pref, thumb=None):
    f = tmp / nome; f.write_bytes(JPG)
    a = [f"-Artist={(D if pref=='foto' else M)(pref+'artista')}", f"-Copyright={M(pref+'copyright')}", f"-ImageDescription={M(pref+'descricao')}", f"-UserComment={M(pref+'usercomment')}", f"-SerialNumber={M(pref+'serie')}",
         f"-Make={D(pref+'marca')}", f"-Model={D(pref+'modelo')}", f"-Software={D(pref+'programa')}", f"-XMP-dc:Creator={(D if pref=='foto' else M)(pref+'xmpcriador')}", f"-XMP-dc:Subject={M(pref+'xmpkw')}", f"-XMP-dc:Description={M(pref+'xmpdesc')}",
         "-GPSLatitude=12.345678", "-GPSLatitudeRef=S", "-GPSLongitude=54.321987", "-GPSLongitudeRef=W"]
    if thumb: a.append(f"-ThumbnailImage<={thumb}")
    r = subprocess.run([str(EXIFTOOL), "-config", "", "-m", "-overwrite_original", *a, str(f)], capture_output=True)
    assert r.returncode == 0, r.stderr
    return f.read_bytes()
W_ = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
core = lambda p_: (f'<cp><title>{D(p_+"titulo")}</title><creator>{D(p_+"autor")}</creator><description>{M(p_+"comentprop")}</description><keywords>{M(p_+"palavras")}</keywords><category>{M(p_+"categoria")}</category></cp>')
appx = lambda p_: f'<Properties><Company>{D(p_+"empresa")}</Company><Manager>{M(p_+"gerente")}</Manager><Template>C:\\Users\\{M(p_+"usuariomodelo")}\\m.dotx</Template></Properties>'
def docx(p_, extra=()):
    corpo = (f'<w:document {W_}><w:body><w:p><w:r><w:t>{M(p_+"corpo")}</w:t></w:r></w:p><w:p><w:ins w:id="1" w:author="{M(p_+"autorins")}" w:date="2026-03-01T10:00:00Z"><w:r><w:t>{M(p_+"inserido")}</w:t></w:r></w:ins>'
             f'<w:del w:id="2" w:author="{M(p_+"autordel")}" w:date="2026-03-02T10:00:00Z"><w:r><w:delText>{M(p_+"apagado")}</w:delText></w:r></w:del></w:p><w:p><w:r><w:rPr><w:vanish/></w:rPr><w:t>{M(p_+"oculto")}</w:t></w:r></w:p>'
             f'<w:p><w:r><w:instrText>INCLUDETEXT "C:\\\\Users\\\\{M(p_+"usuariocampo")}\\\\x.docx"</w:instrText></w:r></w:p></w:body></w:document>')
    return zipb([("[Content_Types].xml", "<Types/>"), ("word/document.xml", corpo),
        ("word/comments.xml", f'<w:comments {W_}><w:comment w:id="0" w:author="{M(p_+"autorcoment")}" w:initials="{M(p_+"iniciais")}" w:date="2026-03-03T10:00:00Z"><w:p><w:r><w:t>{M(p_+"comentario")}</w:t></w:r></w:p></w:comment></w:comments>'),
        ("word/settings.xml", f'<w:settings {W_}><w:trackRevisions/><w:attachedTemplate r:id="r1"/><w:rsids><w:rsidRoot w:val="{M(p_+"rsidraiz")}"/><w:rsid w:val="{M(p_+"rsid")}"/></w:rsids><w:docVars><w:docVar w:name="{M(p_+"varnome")}" w:val="{M(p_+"varvalor")}"/></w:docVars></w:settings>'),
        ("word/_rels/settings.xml.rels", f'<Relationships><Relationship Id="r1" Type="x/attachedTemplate" TargetMode="External" Target="file:///C:\\Users\\{M(p_+"usuariovinculo")}\\AppData\\m.dotm"/></Relationships>'),
        ("word/people.xml", f'<w15:people xmlns:w15="x"><w15:person w15:author="{M(p_+"pessoa")}"><w15:presenceInfo w15:providerId="{M(p_+"provedor")}" w15:userId="{M(p_+"conta")}"/></w15:person></w15:people>'),
        ("docProps/core.xml", core(p_)), ("docProps/app.xml", appx(p_)), *extra])
def xlsx(p_):
    return zipb([("[Content_Types].xml", "<Types/>"), ("xl/workbook.xml", f'<workbook><sheets><sheet name="{M(p_+"aba")}" sheetId="1"/><sheet name="{M(p_+"abaoculta")}" state="veryHidden" sheetId="2"/></sheets><definedNames><definedName name="{M(p_+"nomedef")}">1</definedName></definedNames></workbook>'),
        ("xl/sharedStrings.xml", f"<sst><si><t>{M(p_+'celula')}</t></si></sst>"), ("xl/comments1.xml", f"<comments><authors><author>{M(p_+'autorcel')}</author></authors><commentList><comment ref=\"A1\" authorId=\"0\"><text><t>{M(p_+'comentcel')}</t></text></comment></commentList></comments>"),
        ("xl/persons/person.xml", f'<personList><person displayName="{M(p_+"pessoaxl")}" userId="{M(p_+"contaxl")}"/></personList>'),
        ("xl/externalLinks/_rels/externalLink1.xml.rels", f'<Relationships><Relationship Type="x/externalLinkPath" TargetMode="External" Target="file:///C:\\Users\\{M(p_+"usuarioplanilha")}\\n.xlsx"/></Relationships>'),
        ("docProps/core.xml", core(p_))])
def pptx(p_):
    t = lambda x: f"<p:sld xmlns:p='p' xmlns:a='a'><a:t>{x}</a:t></p:sld>"
    return zipb([("[Content_Types].xml", "<Types/>"), ("ppt/presentation.xml", "<p/>"), ("ppt/slides/slide1.xml", t(M(p_+"slide"))),
        ("ppt/slides/slide2.xml", f"<p:sld xmlns:p='p' xmlns:a='a' show=\"0\"><a:t>{M(p_+'slideoculto')}</a:t></p:sld>"), ("ppt/notesSlides/notesSlide1.xml", t(M(p_+"nota"))),
        ("ppt/commentAuthors.xml", f'<cmAuthorLst><cmAuthor id="0" name="{M(p_+"autorslide")}" initials="x"/></cmAuthorLst>'), ("ppt/comments/comment1.xml", f"<cmLst><cm authorId=\"0\"><text>{M(p_+'comentslide')}</text></cm></cmLst>"),
        ("docProps/app.xml", f"<Properties><TitlesOfParts><v><l>{M(p_+'tituloslide')}</l></v></TitlesOfParts></Properties>"), ("docProps/core.xml", core(p_))])
def b64(x): return base64.encodebytes(x).decode()
def eml(p_, anexos):
    h = (f"Return-Path: <{M(p_+'retorno')}@x.com>\r\nReceived: from {M(p_+'host1')}.com ([10.231.77.201]) by {M(p_+'host2')}.com with ESMTP id {M(p_+'idfila')} for <{M(p_+'para')}@x.com>; Mon, 02 Mar 2026 10:00:00 -0300\r\n"
         f"Received: from [10.231.77.202] by {M(p_+'host3')}.com; Mon, 02 Mar 2026 09:59:00 -0300\r\nAuthentication-Results: mx; spf=fail smtp.mailfrom={M(p_+'spf')}.com; dkim=pass header.d={M(p_+'dkim')}.com\r\n"
         f"DKIM-Signature: v=1; a=rsa-sha256; d={M(p_+'dominio')}.com; s={M(p_+'seletor')}; b=x\r\nFrom: {M(p_+'nomede')} <{M(p_+'de')}@x.com>\r\nTo: {M(p_+'nomepara')} <{M(p_+'para')}@x.com>\r\nCc: {M(p_+'cc')}@x.com\r\nBcc: {M(p_+'bcc')}@x.com\r\nReply-To: {M(p_+'responder')}@x.com\r\n"
         f"Subject: {M(p_+'assunto')}\r\nDate: Mon, 02 Mar 2026 09:58:00 -0300\r\nMessage-ID: <{M(p_+'msgid')}@x.com>\r\nX-Mailer: {M(p_+'mailer')}\r\nX-Originating-IP: [10.231.77.203]\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=B{p_}\r\n\r\n"
         f"--B{p_}\r\nContent-Type: text/plain\r\n\r\n{M(p_+'corpoemail')}\r\n")
    for nome, dados in anexos:
        h += f"--B{p_}\r\nContent-Type: application/octet-stream; name=\"{nome}\"\r\nContent-Disposition: attachment; filename=\"{nome}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{b64(dados)}\r\n"
    return (h + f"--B{p_}--\r\n").encode()
arquivos = {}
def arq(n, b): a = p / n; a.write_bytes(b); arquivos[n] = a; return a
thumb = tmp / "thumb.jpg"; thumb.write_bytes(JPG); subprocess.run([str(EXIFTOOL), "-config", "", "-overwrite_original", f"-Comment={M('minicoment')}", str(thumb)], capture_output=True)
foto = exif("f.jpg", "foto", thumb=str(thumb))
arq("IMG-20261229-WA0001.jpg", foto)
arq("WhatsApp Image 2026-12-29 at 10.11.12.jpeg", foto + zipb([(M("depoisfimnome") + ".txt", M("depoisfimconteudo"))]))
arq("sobra.jpg", foto + M("sobracrua").encode() * 20)
arq("sobra.pdf", pdf({"Title": D("t")}) + zipb([(M("pdfsobranome"), "x")]))
arq("revisoes.docx", docx("w")); arq("planilha.xlsx", xlsx("x")); arq("slides.pptx", pptx("s"))
rico = docx("in", [("word/media/image1.jpeg", exif("m.jpg", "midia")), ("word/embeddings/oleObject1.bin", xlsx("emb")), (f"word/media/{M('nomemidia')}.jpg", exif("n.jpg", "midia2")),
                   ("docProps/thumbnail.jpeg", exif("th.jpg", "minidoc"))])
arq("com_dentro.docx", rico)
n3 = zipb([(M("nivel3nome") + ".jpg", exif("n3.jpg", "nivel3")), (M("nivel3b") + ".eml", eml("tres", []))], M("comentzip3").encode())
n2 = zipb([(M("nivel2nome") + ".zip", n3), (M("nivel2doc") + ".docx", docx("dois"))])
n1 = zipb([(M("nivel1pasta") + "/" + M("nivel1nome") + ".zip", n2), ("../" + M("sai"), "x")], M("comentzip1").encode())
arq("caixas.zip", n1)
arq("mensagem.eml", eml("um", [(M("nomeanexo") + ".docx", docx("anx")), (M("nomeanexo2") + ".eml", eml("filho", [(M("netonome") + ".jpg", exif("neto.jpg", "neto"))])), (M("nomeanexo3") + ".zip", n2), (M("nomeanexo4") + ".pdf", pdf({"Title": D("an"), "Author": D("anx"), "Keywords": M("kwanexo")}))]))
todos = {M(x) for a in [] for x in a}
brutos = b"".join([]) 
r_ = set()
def colher(dados):
    for m in re.findall(rb"KZQ[A-Za-z0-9]+?KZQ", dados): r_.add(m.decode())
for a in arquivos.values():
    r = subprocess.run([str(EXE), "--analisar-isolado", str(a)], capture_output=True, timeout=120)
    (d / (a.name + ".completo.json")).write_bytes(r.stdout); colher(r.stdout)
IPS = "10.231.77."
todos = r_
controle = {}
for a in arquivos.values():
    txt = (d / (a.name + ".completo.json")).read_text(encoding="utf-8")
    controle[a.name] = len({m for m in re.findall(r"KZQ[A-Za-z0-9]+?KZQ", txt) if "DECL" not in m})
res("controle: marcadores não declarados recuperados pelo app", "muitos", f"total={len([x for x in r_ if 'DECL' not in x])}; por arquivo={controle}; IPs={sum(IPS in (d / (n + '.completo.json')).read_text(encoding='utf-8') for n in arquivos)}", "INFO")
(d / "config" / "mcp.json").write_text(json.dumps({"pastas": [str(p)], "clientes": ["claude-code"], "laudos": str(saida)}), encoding="utf-8")
s = Servidor(d)
for n, a in arquivos.items():
    t, e, _ = s.analisar(a, 130)
    if t is None: res(f"MCP {n}", "resposta", "sem resposta", "FALHOU"); continue
    (d / (n + ".ia.txt")).write_text(t, encoding="utf-8")
    ach = procurar(resposta(t), todos) + (["IP"] if IPS in t else []) + (["GPS"] if "12.345" in t or "54.3219" in t else [])
    ok(f"vazamento MCP: {n}", "nenhum marcador não declarado", f"erro={e} vazou={ach} (app recupera {controle[n]})", not ach)
    r = s.chamar("exportar_laudo", {"caminhos": [str(a)], "formato": "os dois"}, 140)
    if not r or r["result"].get("isError"): res(f"exportar {n}", "grava", str(r)[:300], "FALHOU")
    else:
        t2 = r["result"]["content"][0]["text"]
        if procurar(t2, todos): res(f"resposta do exportar {n}", "sem marcador", procurar(t2, todos), "FALHOU")
for f in sorted(saida.iterdir()):
    txt, legivel = documento(f); ach = procurar(txt + f.name, todos) + (["IP"] if IPS in txt else []) + (["GPS"] if "12.345" in txt or "54.3219" in txt else [])
    ok(f"documento exportado {f.name}", "sem marcador, legível", f"vazou={ach} legível={legivel}", not ach and legivel)
s.fechar(30); ok("sem processos sobrando", "[]", descendentes(s.p.pid), not descendentes(s.p.pid))
