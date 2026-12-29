"""Procura um arquivo que derrube o filho: aninhamento profundo em vários formatos."""
import sys, os, struct, json; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("c4_fundo"); p = d / "provas"
def box(t, c): return struct.pack(">I", len(c) + 8) + t + c
def aninhar(n, tipo, miolo=b""):
    cab = []; tam = len(miolo)
    for _ in range(n): tam += 8; cab.append(struct.pack(">I", tam) + tipo)
    return b"".join(reversed(cab)) + miolo
def jumbf_jpeg(n):
    desc = box(b"jumd", b"c2pa\x00\x11\x00\x10\x80\x00\x00\xaa\x008\x9bq\x03c2pa\x00")
    cab, tam = [], 0
    for _ in range(n): tam += 8 + len(desc); cab.append(struct.pack(">I", tam) + b"jumb" + desc)
    dados = b"".join(reversed(cab))
    segs, i, seq = b"", 0, 1
    while i < len(dados):
        parte = dados[i:i + 60000]; i += 60000
        corpo = b"JP" + struct.pack(">HI", 1, seq) + (dados[:8] if seq > 1 else b"") + parte; seq += 1
        segs += b"\xff\xeb" + struct.pack(">H", len(corpo) + 2) + corpo
    return b"\xff\xd8" + segs + b"\xff\xd9"
ftyp = box(b"ftyp", b"isom\0\0\x02\0isomc2pa")
casos = {"jumbf_fundo.jpg": jumbf_jpeg(3000), "moov_fundo.mp4": ftyp + aninhar(200000, b"moov", b"c2pa"), "heic_fundo.heic": box(b"ftyp", b"heic\0\0\0\0mif1heic") + aninhar(200000, b"meta", b"c2pa"),
         "mime_fundo.eml": b"From: a@x\r\nSubject: s\r\nMIME-Version: 1.0\r\n" + b"".join(b"Content-Type: multipart/mixed; boundary=b%d\r\n\r\n--b%d\r\n" % (i, i) for i in range(20000)) + b"\r\nx\r\n",
         "xmp_fundo.jpg": b"\xff\xd8\xff\xe1" + struct.pack(">H", 60029 + 2) + b"http://ns.adobe.com/xap/1.0/\x00" + (b"<x:xmpmeta>" + b"<a>" * 20000)[:60000] + b"\xff\xd9",
         "tiff_ifd.tif": b"II*\x00" + struct.pack("<I", 8) + struct.pack("<H", 1) + struct.pack("<HHII", 0x8769, 4, 1, 8) + struct.pack("<I", 8),
         "pdf_dic.pdf": b"%PDF-1.7\n1 0 obj\n" + b"<</A " * 200000 + b">>" * 200000 + b"\nendobj\ntrailer\n<</Root 1 0 R>>\n%%EOF\n",
         "pdf_ref.pdf": b"%PDF-1.7\n" + b"".join(b"%d 0 obj\n%d 0 R\nendobj\n" % (i, i + 1) for i in range(1, 100000)) + b"trailer\n<</Root 1 0 R /Info 1 0 R>>\n%%EOF\n",
         "svg.docx": b""}
del casos["svg.docx"]
s = Servidor(d)
for n, b in casos.items():
    (p / n).write_bytes(b); t, e, r = s.analisar(p / n, 140)
    try: l = laudo(t)
    except Exception: l = {}
    falhas = [f["motivo"][:80] for f in l.get("falhas", [])][:3]
    morreu = any("foi encerrada" in f for f in falhas) or bool(e)
    res(f"profundo: {n}", "laudo (completo ou básico)", f"erro={e} morreu={morreu} falhas={falhas} {t[-220:] if e else ''}", "FALHOU" if t is None or e else "PASSOU")
s.fechar(30)
