import sys, os, time, json, ctypes, zlib, shutil, threading, subprocess; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a11_recursos"); p = d / "provas"; a = p / "a.pdf"; a.write_bytes(pdf({}))
class PMC(ctypes.Structure):
    _fields_ = [("cb", W.DWORD), ("f", W.DWORD)] + [(n, ctypes.c_size_t) for n in ("peak", "ws", "a", "b", "c", "d", "pf", "ppf")]
k32.OpenProcess.restype = W.HANDLE
def pico(pid):
    h = k32.OpenProcess(0x1000 | 0x10, False, pid)
    if not h: return 0
    m = PMC(); m.cb = ctypes.sizeof(m); ctypes.WinDLL("psapi").GetProcessMemoryInfo(W.HANDLE(h), ctypes.byref(m), m.cb); k32.CloseHandle(h); return m.peak >> 20
s = Servidor(d)
def medir(nome, arq, limite=60, prazo=140):
    i = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(arq)}}); t0 = time.time(); picos = {}; r = None
    while time.time() - t0 < prazo and r is None:
        for pid, n in descendentes(s.p.pid): picos[n] = max(picos.get(n, 0), pico(pid))
        r = s.esperar(i, 0.1)
    dt = time.time() - t0; t = r["result"]["content"][0]["text"] if r else ""
    l = None
    try: l = laudo(t)
    except Exception: pass
    res(f"recursos: {nome}", f"em até {limite} s, sem sobrar processo", f"{dt:.1f}s; {len(t.encode())} bytes; pico filhos={picos} MB; pico servidor={pico(s.p.pid)} MB; marcos={len(l.get('linha_do_tempo', [])) if l else None}; falhas={[f['motivo'][:50] for f in l.get('falhas', [])][:3] if l else t[-200:]}", "PASSOU" if r and dt <= limite and len(t.encode()) <= 24000 else "FALHOU")
    return t
zipar(p / "marcos.docx", [("[Content_Types].xml", "<Types/>"), ("word/document.xml", "<d/>"), ("docProps/custom.xml", "<P>" + "".join(f'<property name="p{i}"><filetime>{1990+i%30}-0{i%9+1}-{i%27+1:02d}T10:{i%60:02d}:00Z</filetime></property>' for i in range(600)) + "</P>"),
      ("docProps/core.xml", "<cp>" + "".join(f"<{t}>{chr(0x1F600)*400}</{t}>" for t in ["title", "subject", "creator", "lastModifiedBy"]) + "</cp>")])
medir("200 marcos na linha do tempo, perto do teto", p / "marcos.docx")
# muitas versões
def versoes(n):
    base = pdf({"Title": "v"}); out = bytearray(base); ant = int(base.rsplit(b"startxref\n", 1)[1].split()[0])
    for i in range(n):
        pos = len(out); c = b"BT /F1 12 Tf 10 100 Td (versao %d) Tj ET" % i; out += b"5 0 obj\n<< /Length %d >>\nstream\n" % len(c) + c + b"\nendstream\nendobj\n"
        x = len(out); out += b"xref\n5 1\n%010d 00000 n \ntrailer\n<< /Size 6 /Root 1 0 R /Prev %d >>\nstartxref\n%d\n%%%%EOF\n" % (pos, ant, x); ant = x
    return bytes(out)
(p / "versoes.pdf").write_bytes(versoes(3000)); medir("PDF com 3000 versões", p / "versoes.pdf")
def muitas_paginas(n):
    c = zlib.compress(b"BT /F1 12 Tf 10 100 Td (linha de texto repetida muitas vezes) Tj ET\n" * 100000, 9)
    objs = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [" + b" ".join(b"%d 0 R" % (i + 5) for i in range(n)) + b"] /Count %d >>" % n,
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>", b"<< /Length %d /Filter /FlateDecode >>\nstream\n" % len(c) + c + b"\nendstream"]
    objs += [b"<< /Type /Page /Parent 2 0 R /Contents 4 0 R /Resources << /Font << /F1 3 0 R >> >> >>"] * n
    out, pos = bytearray(b"%PDF-1.7\n"), []
    for i, o in enumerate(objs): pos.append(len(out)); out += b"%d 0 obj\n" % (i + 1) + o + b"\nendobj\n"
    x = len(out); out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % q for q in pos)
    return bytes(out + b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x))
(p / "paginas.pdf").write_bytes(muitas_paginas(5000)); medir("PDF de 5000 páginas sobre um mesmo fluxo de 7 MB", p / "paginas.pdf")
f = p / "fundo.pdf"; shutil.copy(WORK / "t8_resistencia" / "provas" / "fundo.pdf", f); medir("PDF de 1 MB com 500 mil níveis, sozinho", f, limite=30)
ids = [s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(p / "versoes.pdf")}}) for _ in range(20)]
t0 = time.time(); maxf = 0
while time.time() - t0 < 3: maxf = max(maxf, sum(1 for _, n in descendentes(s.p.pid) if n == "vestigio.exe")); time.sleep(0.1)
ping = bool(s.pedir("ping", prazo=5))
ok("recursos: 20 pedidos em paralelo", "no máximo 2 filhos de análise, ping responde", f"filhos simultâneos={maxf}; ping={ping}", maxf <= 2 and ping)
for i in ids: s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}})
time.sleep(2); ok("recursos: depois de cancelar os 20, nenhum filho", "[]", descendentes(s.p.pid), not descendentes(s.p.pid))
for nome in ("matar o servidor à força",):
    i = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(f)}}); time.sleep(3)
    filhos = [x for x, _ in descendentes(s.p.pid)]; s.p.kill(); s.p.wait(); time.sleep(2)
    ok(f"recursos: {nome} durante análise travada", "nenhum filho sobra", f"filhos antes={len(filhos)} sobraram={vivos(filhos)}", filhos and not vivos(filhos))
