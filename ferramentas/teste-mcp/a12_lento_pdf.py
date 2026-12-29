import sys, os, time, json, zlib, re; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a12_lento_pdf"); p = d / "provas"
def montar(objs):
    out, pos = bytearray(b"%PDF-1.7\n"), []
    for i, o in enumerate(objs): pos.append(len(out)); out += b"%d 0 obj\n" % (i + 1) + o + b"\nendobj\n"
    x = len(out); out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % q for q in pos)
    return bytes(out + b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x))
def paginas(n, linhas, mesmo=True):
    c = zlib.compress(b"BT /F1 12 Tf 10 100 Td (linha de texto repetida muitas vezes) Tj ET\n" * linhas, 9)
    fl = b"<< /Length %d /Filter /FlateDecode >>\nstream\n" % len(c) + c + b"\nendstream"
    kids = b"<< /Type /Pages /Kids [" + b" ".join(b"%d 0 R" % (i + 5) for i in range(n)) + b"] /Count %d >>" % n
    return montar([b"<< /Type /Catalog /Pages 2 0 R >>", kids, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>", fl] + [b"<< /Type /Page /Parent 2 0 R /Contents 4 0 R /Resources << /Font << /F1 3 0 R >> >> >>"] * n)
s = Servidor(d)
def medir(nome, dados, limite):
    f = p / (re.sub(r"\W", "_", nome) + ".pdf"); f.write_bytes(dados); t0 = time.time(); t, e, _ = s.analisar(f, 150); dt = time.time() - t0
    res(f"tempo: {nome} ({len(dados)>>10} KB)", f"até {limite} s e com laudo", f"{dt:.1f}s; erro={e}; {(t or '')[-220:] if e else ''}", "PASSOU" if t and not e and dt <= limite else "FALHOU")
medir("comum de 300 paginas, 40 linhas cada", paginas(300, 40), 10)
medir("20000 paginas sobre um fluxo grande", paginas(20000, 100000), 30)
# datas no XMP: enche a linha do tempo
x = ('<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:dc="http://purl.org/dc/elements/1.1/">'
     + "".join(f"<xmp:ModifyDate>{1990+i%30}-0{i%9+1}-{i%27+1:02d}T10:{i%60:02d}:{i//60%60:02d}Z</xmp:ModifyDate>" for i in range(450))
     + "".join(f"<dc:title>{chr(0x1F600)*300}{i}</dc:title>" for i in range(100)) + '</rdf:Description></rdf:RDF></x:xmpmeta>').encode()
f = p / "marcos.pdf"; f.write_bytes(montar([b"<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>", b"<< /Type /Page /Parent 2 0 R >>", b"<< /Type /Metadata /Subtype /XML /Length %d >>\nstream\n" % len(x) + x + b"\nendstream"]))
t, e, _ = s.analisar(f, 150); l = laudo(t); nomes = [z["campo"] for sec in l.get("secoes", []) for z in sec["dados"]]
ok("teto com 200 marcos", "<= 24 mil bytes, hashes, contagens", f"{len(t.encode())} bytes; marcos enviados={len(l.get('linha_do_tempo', []))}; hashes={[n for n in nomes if n in ('SHA-256','BLAKE3')]}; alertas={len(l.get('alertas', []))}; cortes={l.get('cortes')}; erro={l.get('erro')}", len(t.encode()) <= 24000 and "SHA-256" in nomes)
s.fechar(30); ok("sem processos sobrando", "[]", descendentes(s.p.pid), not descendentes(s.p.pid))
