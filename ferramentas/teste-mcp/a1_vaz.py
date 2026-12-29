import sys, os, json, re, struct, subprocess, zipfile, zlib, shutil; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a1_vaz"); p = d / "provas"; C = "CANARIO"
casos = {}
def arq(n, dados):
    a = p / n; a.write_bytes(dados.encode() if isinstance(dados, str) else dados); casos[n] = a; return a
def z(n, ent): a = p / n; zipar(a, ent); casos[n] = a; return a
BASE_DOCX = [("[Content_Types].xml", "<Types/>"), ("word/document.xml", f"<d>{C}-CORPO</d>")]
# 1 ZIP: nomes de entradas nos alertas
z("nomes.zip", [(f"../{C}-gabarito-questao1-letraB.txt", "x"), (f"{C}-bomba-segredo.bin", b"\0" * (8 << 20))])
z("nomes.docx", BASE_DOCX + [(f"word/../{C}-nome-interno-docx", "x")])
# 2 Office: nome de propriedade personalizada, nome de .rels, XML quebrado
z("prop.docx", BASE_DOCX + [("docProps/custom.xml", f'<Properties><property name="{C}-senha-do-cofre-e-1234"><lpwstr>v</lpwstr></property></Properties>')])
z("rels.docx", BASE_DOCX + [(f"word/_rels/{C}-nome-rels.rels", "<a><b></a>")])
z("xml.docx", BASE_DOCX + [("docProps/core.xml", f"<a><{C}-tag></a>"), ("docProps/app.xml", f"<{C}-x {C}-y='1'")])
z("folha.xlsx", [("[Content_Types].xml", "<Types/>"), ("xl/workbook.xml", f'<workbook><sheets><sheet name="{C}-aba"/></sheets></workbook>'),
   ("docProps/app.xml", f"<Properties><TitlesOfParts><vector><lpstr>{C}-aba</lpstr></vector></TitlesOfParts></Properties>")])
z("slides.pptx", [("[Content_Types].xml", "<Types/>"), ("ppt/presentation.xml", "<p/>"), ("ppt/slides/slide1.xml", f"<t>{C}-CORPO</t>"),
   ("docProps/app.xml", f"<Properties><TitlesOfParts><vector><lpstr>{C}-titulo-slide</lpstr></vector></TitlesOfParts></Properties>")])
z("texto.odt", [("mimetype", "application/vnd.oasis.opendocument.text"), ("content.xml", f"<c>{C}-CORPO</c>"),
   ("meta.xml", f'<office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/"><office:meta><meta:user-defined meta:name="chave">{C}-udef</meta:user-defined></office:meta></office:document-meta>')])
# 3 PDF: descrição do XMP sai como "Assunto"; aviso do ExifTool
def pdf_xmp(xmp, extra=b""):
    base = pdf({})
    base = base.replace(b"/Type /Catalog", b"/Type /Catalog /Metadata 6 0 R")
    return base + b"6 0 obj\n<< /Type /Metadata /Subtype /XML " + extra + b"/Length %d >>\nstream\n" % len(xmp) + xmp + b"\nendstream\nendobj\n"
def pdf_n(objs, info=None):
    out, pos = bytearray(b"%PDF-1.7\n"), []
    for i, o in enumerate(objs):
        pos.append(len(out)); out += b"%d 0 obj\n" % (i + 1) + o + b"\nendobj\n"
    x = len(out); out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % q for q in pos)
    return bytes(out + b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x))
xmp = f'<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?><x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:description><rdf:Alt><rdf:li>{C}-DESCRICAO texto livre do documento</rdf:li></rdf:Alt></dc:description></rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end="w"?>'.encode()
cat = b"<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R >>"; pg = [b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>", b"<< /Type /Page /Parent 2 0 R >>"]
arq("xmp-desc.pdf", pdf_n([cat, *pg, b"<< /Type /Metadata /Subtype /XML /Length %d >>\nstream\n" % len(xmp) + xmp + b"\nendstream"]))
for n, filtro in [("filtro.pdf", f"/{C}-filtro-aviso"), ("filtro2.pdf", f"[/{C}-a /{C}-b]")]:
    arq(n, pdf_n([cat, *pg, b"<< /Type /Metadata /Subtype /XML /Filter " + filtro.encode() + b" /Length 3 >>\nstream\nabc\nendstream"]))
# 4 disfarces
arq("disfarce.json", json.dumps({"a": "%PDF-1.7", "Title": f"{C}-json-title", "Comment": f"{C}-j", "gabarito": f"{C}-gab"}))
arq("disfarce.svg", f'<?xml version="1.0"?><!-- %PDF-1.7 --><svg xmlns="http://www.w3.org/2000/svg"><title>{C}-svg-title</title></svg>')
arq("disfarce.vcf", f"BEGIN:VCARD\r\nVERSION:3.0\r\nNOTE:%PDF-1.7\r\nTITLE:{C}-vcf-title\r\nFN:{C}-nome\r\nEND:VCARD\r\n")
arq("gif.html", f"GIF89a<html><head><title>{C}-html</title></head></html>")
arq("bm.json", 'BM{"Title": "%s-bm"}' % C)
# 5 binários com texto
def chunk(t, c): return struct.pack(">I", len(c)) + t + c + struct.pack(">I", zlib.crc32(t + c))
png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 0, 0, 0, 0))
png += b"".join(chunk(b"tEXt", k.encode() + b"\0" + v.encode()) for k, v in [("parameters", f"{C}-prompt"), ("Comment", f"{C}-com"), ("Description", f"{C}-desc"), (f"{C}-chave-png", "x"), ("Texto", f"{C}-texto")])
arq("texto.png", png + chunk(b"IDAT", zlib.compress(b"\0\0")) + chunk(b"IEND", b""))
def fr(i, c): return i + struct.pack(">I", len(c)) + b"\0\0" + c
fs = fr(b"USLT", b"\x03por\0" + f"{C}-letra da musica".encode()) + fr(b"TXXX", b"\x03" + f"{C}-chave\0{C}-valor".encode()) + fr(b"COMM", b"\x03por\0" + f"{C}-comm".encode())
tam = len(fs); ss = bytes([(tam >> s) & 0x7F for s in (21, 14, 7, 0)])
arq("musica.mp3", b"ID3\x03\x00\x00" + ss + fs + b"\xff\xfb\x90\x00" + b"\0" * 413)
# 6 Zone.Identifier
a = arq("zona.pdf", pdf({})); open(str(a) + ":Zone.Identifier", "w").write(f"[ZoneTransfer]\nZoneId={C}-texto qualquer no ZoneId\nOutra={C}-outra\nHostUrl={C}-sem-esquema?token=1\n")

s = Servidor(d)
for n, a in casos.items():
    t, e, _ = s.analisar(a, 60)
    try: l = laudo(t)
    except Exception:
        res(f"D1: {n}", "laudo", str(t)[:300], "INFO"); continue
    (d / (n + ".laudo.json")).write_text(json.dumps(l, ensure_ascii=False, indent=1), encoding="utf-8")
    onde = []
    def varre(o, cam):
        if isinstance(o, dict):
            rot = o.get("campo") or o.get("titulo") or o.get("analisador")
            for k, v in o.items(): varre(v, cam + [f"{k}" + (f"({rot})" if rot and k in ("valor", "campo", "descricao", "motivo", "fonte") else "")])
        elif isinstance(o, list):
            for v in o: varre(v, cam)
        elif isinstance(o, str):
            for m in re.findall(C + r"[\w@.\-]*", o): onde.append((m, "/".join(cam)))
    for k, v in l.items():
        if k not in ("caminho", "nome"): varre(v, [k])
    res(f"D1: {n}", "nenhum texto além de metadado declarado", sorted(set(onde)) or "nada", "FALHOU" if onde else "PASSOU")
s.fechar()
