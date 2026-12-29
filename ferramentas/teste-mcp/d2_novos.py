"""Título/assunto/autores e leitores novos (códigos, OCR, C2PA em PDF, DOCX do Google Docs, anexos)."""
import sys, os, io, json, re, base64, zipfile, subprocess, struct, zlib; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
from vazcomum import *
from figurasgen import *
d = area("d2_novos"); p = d / "provas"; saida = d / "laudos"; saida.mkdir(); tmp = d / "tmp"; tmp.mkdir()
def zipb(ent):
    b = io.BytesIO()
    with zipfile.ZipFile(b, "w", zipfile.ZIP_DEFLATED) as z:
        for n, c in ent: z.writestr(n, c)
    return b.getvalue()
arquivos = {}
def arq(n, b): a = p / n; a.write_bytes(b); arquivos[n] = a; return a
def T(n): return M("titulo" + n)
def S(n): return M("assunto" + n)
LONGO = "Fulano " * 14 + M("autorlongo")   # mais de 80 letras
NL = "Fulano\n" + M("autorquebra")
def xml_(t): return t.replace("\n", "&#10;")
JPG = base64.b64decode("/9j/4AAQSkZJRgABAQEAYABgAAD/2wBDAAMCAgMCAgMDAwMEAwMEBQgFBQQEBQoHBwYIDAoMDAsKCwsNDhIQDQ4RDgsLEBYQERMUFRUVDA8XGBYUGBIUFRT/wAALCAABAAEBAREA/8QAFAABAAAAAAAAAAAAAAAAAAAACf/EABQQAQAAAAAAAAAAAAAAAAAAAAD/2gAIAQEAAD8AVN//2Q==")
def exif(nome, args):
    f = tmp / nome; f.write_bytes(JPG); r = subprocess.run([str(EXIFTOOL), "-config", "", "-m", "-overwrite_original", "-charset", "utf8", *args, str(f)], capture_output=True); assert r.returncode == 0, r.stderr; return f.read_bytes()
# PDF
def pdfm(info, extra_xmp=None):
    b = pdf(info)
    if extra_xmp:
        x = ('<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/">' + extra_xmp + "</rdf:Description></rdf:RDF></x:xmpmeta>").encode()
        b = b.replace(b"/Type /Catalog", b"/Type /Catalog /Metadata 9 0 R /Outlines 10 0 R")
        b += b"9 0 obj\n<< /Type /Metadata /Subtype /XML /Length %d >>\nstream\n" % len(x) + x + b"\nendstream\nendobj\n10 0 obj\n<< /Type /Outlines /First 11 0 R /Last 11 0 R /Count 1 >>\nendobj\n11 0 obj\n<< /Title (" + T("marcador").encode() + b") /Parent 10 0 R >>\nendobj\n"
    return b
arq("titulos.pdf", pdfm({"Title": T("pdf"), "Subject": S("pdf"), "Author": LONGO}, f"<dc:title>{T('xmp')}</dc:title><dc:description>{S('xmpdesc')}</dc:description><dc:subject>{S('xmpkw')}</dc:subject>"))
arq("autorquebra.pdf", pdf({"Author": NL, "Creator": D("programacurto"), "Producer": D("produtorcurto")}))
core = lambda n, autor: f"<cp><title>{T(n)}</title><subject>{S(n)}</subject><creator>{autor}</creator><lastModifiedBy>{xml_(NL)}</lastModifiedBy></cp>"
app = lambda n: f"<Properties><Company>{LONGO}</Company><TitlesOfParts><v><l>{T(n+'partes')}</l></v></TitlesOfParts><HyperlinkBase>C:\\Users\\{M(n+'base')}\\</HyperlinkBase></Properties>"
def docx(n, extra=(), autor=None):
    return zipb([("[Content_Types].xml", "<Types/>"), ("word/document.xml", f"<d><t>{M(n+'corpo')}</t></d>"), ("docProps/core.xml", core(n, autor or LONGO)), ("docProps/app.xml", app(n)), *extra])
arq("titulos.docx", docx("docx"))
arq("titulos.xlsx", zipb([("[Content_Types].xml", "<Types/>"), ("xl/workbook.xml", "<w/>"), ("docProps/core.xml", core("xlsx", LONGO)), ("docProps/app.xml", app("xlsx"))]))
arq("titulos.pptx", zipb([("[Content_Types].xml", "<Types/>"), ("ppt/presentation.xml", "<p/>"), ("docProps/core.xml", core("pptx", LONGO)), ("docProps/app.xml", app("pptx"))]))
arq("titulos.odt", zipb([("mimetype", "application/vnd.oasis.opendocument.text"), ("content.xml", "<c/>"), ("meta.xml", f'<office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/"><office:meta><dc:title>{T("odt")}</dc:title><dc:subject>{S("odt")}</dc:subject><dc:creator>{xml_(NL)}</dc:creator></office:meta></office:document-meta>')]))
arq("titulos.jpg", exif("t.jpg", [f"-XPTitle={T('xp')}", f"-XPSubject={S('xp')}", f"-ImageDescription={T('imgdesc')}", f"-XMP-dc:Title={T('jpgxmp')}", f"-IPTC:ObjectName={T('iptc')}", f"-IPTC:Headline={T('headline')}", f"-XMP-photoshop:Headline={T('psh')}", f"-Artist={LONGO}"]))
def fr(i, c): return i + struct.pack(">I", len(c)) + b"\0\0" + c
fs = fr(b"TIT2", b"\x03" + T("id3").encode()) + fr(b"TIT3", b"\x03" + T("id3sub").encode()) + fr(b"TALB", b"\x03" + T("album").encode()) + fr(b"TPE1", b"\x03" + LONGO.encode())
arq("titulos.mp3", b"ID3\x03\x00\x00" + bytes([(len(fs) >> x) & 0x7F for x in (21, 14, 7, 0)]) + fs + b"\xff\xfb\x90\x00" + b"\0" * 413)
def b64(x): return base64.encodebytes(x).decode()
def eml(n, anexos):
    h = f"From: a@x.com\r\nSubject: {S(n)}\r\nThread-Topic: {S(n+'thread')}\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=B{n}\r\n\r\n--B{n}\r\nContent-Type: text/plain\r\n\r\nx\r\n"
    for nome, dados in anexos: h += f"--B{n}\r\nContent-Disposition: attachment; filename=\"{nome}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{b64(dados)}\r\n"
    return (h + f"--B{n}--\r\n").encode()
arq("anexados.eml", eml("eml", [(M("nomeanexo") + ".docx", docx("anexo")), (M("nomeanexo2") + ".pdf", pdfm({"Title": T("anexopdf"), "Subject": S("anexopdf"), "Author": LONGO}, f"<dc:title>{T('anexoxmp')}</dc:title>")), (M("nomeanexo3") + ".zip", zipb([(M("internonome") + ".docx", docx("fundo")), (M("internonome2") + ".jpg", (tmp / "t.jpg").read_bytes())]))]))
# códigos e OCR
arq("qr.png", qr_png(M("textoqr"))); arq("code39.png", code39_png("KZQBARRAKZQ"))
texto_png(tmp / "ocr.png", ["BANANA AZUL GABARITO SECRETO", "MELANCIA 1B 2C 3A"]); arq("ocr.png", (tmp / "ocr.png").read_bytes())
texto_png(tmp / "ocr.jpg", ["ABACATE ROXO PROVA FINAL"], "Jpeg"); arq("ocr.jpg", (tmp / "ocr.jpg").read_bytes())
arq("figuras.docx", docx("fig", [("word/media/image1.png", qr_png(M("qrdocx"))), ("word/media/image2.png", (tmp / "ocr.png").read_bytes())]))
arq("figuras.zip", zipb([("a.png", qr_png(M("qrzip"))), ("b.png", (tmp / "ocr.png").read_bytes())]))
m = qr(M("qrpdf"))
cont = b"0 g " + b"".join(b"%d %d 4 4 re f " % (20 + x * 4, 180 - y * 4) for y, l in enumerate(m) for x, v in enumerate(l) if v)
def montar(objs, trailer=b""):
    out, pos = bytearray(b"%PDF-1.7\n"), []
    for i, o in enumerate(objs): pos.append(len(out)); out += b"%d 0 obj\n" % (i + 1) + o + b"\nendobj\n"
    x = len(out); out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % q for q in pos)
    return bytes(out + b"trailer\n<< /Size %d /Root 1 0 R %s>>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, trailer, x))
def fl(c, e=b""): return b"<< /Length %d %s>>\nstream\n" % (len(c), e) + c + b"\nendstream"
arq("qr.pdf", montar([b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>", b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 300] /Contents 4 0 R >>", fl(cont)]))
# C2PA dentro de PDF (manifesto inventado)
def box(t, c): return struct.pack(">I", len(c) + 8) + t + c
jumb = box(b"jumb", box(b"jumd", b"c2pa\x00\x11\x00\x10\x80\x00\x00\xaa\x008\x9bq\x03c2pa\x00") + box(b"jumb", box(b"jumd", b"c2ma\x00\x11\x00\x10\x80\x00\x00\xaa\x008\x9bq\x03" + M("c2paid").encode() + b"\x00") + box(b"cbor", b"\xa2\x68dc:title\x78\x19" + T("c2pa").encode()[:25].ljust(25, b"x") + b"\x6fclaim_generator\x6a" + b"KZQc2KZQab")))
arq("c2pa.pdf", montar([b"<< /Type /Catalog /Pages 2 0 R /AF [5 0 R] /Names << /EmbeddedFiles << /Names [(m) 5 0 R] >> >> >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>", b"<< /Type /Page /Parent 2 0 R >>", fl(jumb, b"/Type /EmbeddedFile /Subtype /application#2Fc2pa "), b"<< /Type /Filespec /AFRelationship /C2PA_Manifest /F (manifest.c2pa) /EF << /F 4 0 R >> >>"]))
# DOCX como o do Google Docs: sem app.xml nem core.xml completo, partes estranhas, vínculos
W_ = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
arq("googledocs.docx", zipb([("[Content_Types].xml", "<Types/>"), ("word/document.xml", f'<w:document {W_}><w:body><w:p><w:pPr><w:pStyle w:val="Title"/></w:pPr><w:bookmarkStart w:id="0" w:name="{M("marcadorword")}"/><w:r><w:t>{M("gtitulo")}</w:t></w:r></w:p></w:body></w:document>'),
    ("word/styles.xml", f'<w:styles {W_}><w:style w:styleId="{M("estilo")}"><w:name w:val="{M("nomeestilo")}"/></w:style></w:styles>'), ("word/fontTable.xml", f'<w:fonts {W_}><w:font w:name="{M("fontenome")}"/></w:fonts>'),
    (f"word/{M('partestranha')}.xml", "<x/>"), (f"customXml/{M('itemcustom')}.xml", "<x/>"), ("word/_rels/document.xml.rels", f'<Relationships><Relationship Id="h" Type="x/hyperlink" TargetMode="External" Target="file:///C:\\Users\\{M("usuariolink")}\\Documents\\{M("arquivolink")}.docx"/><Relationship Id="i" Type="x/image" TargetMode="External" Target="C:\\Users\\{M("usuarioimg")}\\f.png"/></Relationships>')]))
TODOS = set()
for a in arquivos.values():
    r = subprocess.run([str(EXE), "--analisar-isolado", str(a)], capture_output=True, timeout=120); (d / (a.name + ".completo.json")).write_bytes(r.stdout)
OCRP = ["BANANA", "MELANCIA", "ABACATE", "GABARITO"]
def achar(t, todos):
    r = procurar(t, todos) + sorted({w for w in OCRP if w in t.upper()}) + (["KZQBARRA"] if "KZQBARRA" in t else [])
    return sorted(set(r))
for a in arquivos.values():
    txt = (d / (a.name + ".completo.json")).read_text(encoding="utf-8"); TODOS |= {x for x in re.findall(r"KZQ[A-Za-z0-9]+?KZQ", txt) if "DECL" not in x}
TODOS |= {T(x) for x in ["pdf", "xmp", "marcador", "docx", "xlsx", "pptx", "odt", "xp", "imgdesc", "jpgxmp", "iptc", "headline", "psh", "id3", "c2pa"]} | {S(x) for x in ["pdf", "docx", "eml"]} | {M("autorlongo"), M("autorquebra"), M("textoqr"), M("qrpdf"), M("qrdocx"), M("qrzip")}
rec = {n: achar((d / (n + ".completo.json")).read_text(encoding="utf-8"), TODOS) for n in arquivos}
res("controle: o que o app recupera (laudo completo)", "muitos", {n: f"{len(v)}: {v[:6]}" for n, v in rec.items()}, "INFO")
esperados = {"qr.png": M("textoqr"), "code39.png": "KZQBARRA", "qr.pdf": M("qrpdf"), "ocr.png": "BANANA", "ocr.jpg": "ABACATE"}
res("controle: leitores novos leram (QR, barras, QR em PDF, OCR)", "todos", {n: any(x.strip("KZQ") in y or x in y for y in rec[n]) for n, x in esperados.items()}, "INFO")
(d / "config" / "mcp.json").write_text(json.dumps({"pastas": [str(p)], "clientes": ["claude-code"], "laudos": str(saida)}), encoding="utf-8")
s = Servidor(d)
for n, a in arquivos.items():
    t, e, _ = s.analisar(a, 130)
    if t is None: res(f"MCP {n}", "resposta", "sem resposta", "FALHOU"); continue
    (d / (n + ".ia.txt")).write_text(t, encoding="utf-8"); ach = achar(resposta(t), TODOS)
    ok(f"vazamento MCP: {n}", "nada do texto, título ou assunto", f"erro={e} vazou={ach} (app recupera {len(rec[n])})", not ach)
    r = s.chamar("exportar_laudo", {"caminhos": [str(a)], "formato": "os dois"}, 140)
    if not r or r["result"].get("isError"): res(f"exportar {n}", "grava", str(r)[:300], "FALHOU")
for f in sorted(saida.iterdir()):
    txt, legivel = documento(f); ach = achar(txt + f.name, TODOS)
    ok(f"exportado {f.name}", "nada do texto, título ou assunto", f"vazou={ach} legível={legivel}", not ach and legivel)
# autor curto continua saindo; programa sem limite de tamanho
frase = "Frase inteira posta no campo de programa: " + D("programalongo") + " " + "texto " * 30
arq("programa.pdf", pdf({"Author": D("autorcurto"), "Producer": frase + "\nsegunda linha", "Creator": frase}))
t = s.analisar(arquivos["programa.pdf"])[0]
ok("autor curto continua saindo", "sai", D("autorcurto") in t, D("autorcurto") in t)
res("programa/produtor: há limite de tamanho e de linha como o do autor?", "curtos, numa linha", f"sai {t.count('texto texto')} vezes um trecho longo; quebra de linha preservada={'segunda linha' in t}", "FALHOU" if "segunda linha" in t else "PASSOU")
s.fechar(30); ok("sem processos sobrando", "[]", descendentes(s.p.pid), not descendentes(s.p.pid))
