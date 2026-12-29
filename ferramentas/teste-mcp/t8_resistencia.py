import sys, os, time, json, subprocess, threading, zipfile, zlib; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("t8_resistencia"); p = d / "provas"; a = p / "a.pdf"; a.write_bytes(pdf({}))
s = Servidor(d)
def vivo(item):
    t, e, _ = s.analisar(a)
    ok(f"servidor responde depois: {item}", "sim", "sim" if t and not e else str(t)[:100], bool(t) and not e)
def analisar(item, arq, prazo=60):
    t0 = time.time(); t, e, _ = s.analisar(arq, prazo); dt = time.time() - t0
    info = "SEM RESPOSTA" if t is None else f"{'erro' if e else 'laudo'} em {dt:.1f}s, {len(t)} chars"
    if t:
        try:
            l = laudo(t)
            info += f"; falhas={[f['motivo'][:80] for f in l.get('falhas', [])][:3]}; alertas={[x['titulo'] for x in l.get('alertas', [])][:4]}; inalterado={l.get('inalterado')}; erro={l.get('erro')}"
        except Exception:
            info += "; " + t[:150]
    ok(item, "laudo ou erro claro", info, t is not None)
    vivo(item)
    return t

g = p / "cinco_gb.bin"; esparso(g, 5 * 1024**3)
i = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(g)}})
time.sleep(3); filhos = descendentes(s.p.pid)
s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}})
t0 = time.time()
while vivos([f for f, _ in filhos]) and time.time() - t0 < 10: time.sleep(0.05)
ok("5 GB: cancelar encerra o processo filho", "< 2 s", f"filhos={[n for _, n in filhos]} sumiram em {time.time()-t0:.2f}s restam={vivos([f for f,_ in filhos])}", bool(filhos) and not vivos([f for f, _ in filhos]))
vivo("cancelamento de 5 GB")
g.unlink()

with zipfile.ZipFile(p / "bomba.docx", "w", zipfile.ZIP_DEFLATED) as z:
    z.writestr("[Content_Types].xml", "<Types/>"); z.writestr("word/document.xml", "<w/>")
    with z.open("docProps/core.xml", "w", force_zip64=True) as f:
        bloco = b" " * (16 << 20)
        for _ in range(64): f.write(bloco)
analisar("ZIP bomb (DOCX, core.xml de 1 GB)", p / "bomba.docx")
with zipfile.ZipFile(p / "muitas.zip", "w") as z:
    for i in range(150_000): z.writestr(f"e{i}", "")
def lento(item, arqs, prazo=25):
    ids = [s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(x)}}) for x in arqs]
    t0 = time.time(); r = s.esperar(ids[0], prazo)
    ok(item, f"laudo ou erro em até {prazo} s", f"respondeu em {time.time()-t0:.1f}s: {str(r)[-300:]}" if r else f"sem resposta em {prazo}s; filhos={[n for _, n in descendentes(s.p.pid)]}", bool(r))
    if len(arqs) > 1:
        i = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(a)}})
        r = s.esperar(i, 20)
        ok("2 arquivos lentos não travam um PDF comum", "responde em até 20 s", "respondeu" if r else "PDF de 500 bytes sem resposta em 20 s (as 2 vagas ocupadas)", bool(r))
        ids.append(i)
    for i in ids:
        s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}})
    vivo(item + " (cancelado)")
lento("ZIP com 150 mil entradas", [p / "muitas.zip"])

def pdf_bruto(objs, raiz=1):
    out, pos = bytearray(b"%PDF-1.7\n"), []
    for i, o in enumerate(objs):
        pos.append(len(out)); out += b"%d 0 obj\n" % (i + 1) + o + b"\nendobj\n"
    x = len(out); out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % q for q in pos)
    return bytes(out + b"trailer\n<< /Size %d /Root %d 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, raiz, x))
c = zlib.compressobj(9); corpo = b"".join(c.compress(b"\0" * (16 << 20)) for _ in range(128)) + c.flush()
(p / "flate.pdf").write_bytes(pdf_bruto([b"<< /Type /Catalog /Metadata 2 0 R >>", b"<< /Length %d /Filter /FlateDecode >>\nstream\n" % len(corpo) + corpo + b"\nendstream"]))
analisar("PDF hostil: fluxo de 2 GB comprimido", p / "flate.pdf")
(p / "fundo.pdf").write_bytes(pdf_bruto([b"<< /Type /Catalog /X " + b"[" * 500_000 + b"]" * 500_000 + b" >>"]))
lento("PDF hostil de 1 MB (500 mil níveis), dois ao mesmo tempo", [p / "fundo.pdf", p / "fundo.pdf"])
(p / "ciclo.pdf").write_bytes(pdf_bruto([b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [2 0 R 2 0 R] /Count 99999999 >>"]))
analisar("PDF hostil: árvore de páginas em ciclo", p / "ciclo.pdf")

h = exclusivo(a); t, e, _ = s.analisar(a); k32.CloseHandle(h)
ok("arquivo aberto com exclusividade por outro processo", "erro claro", str(t)[-220:], bool(e)); vivo("arquivo exclusivo")

m = p / "muda.bin"; m.write_bytes(os.urandom(1 << 20) * 600)
parar = threading.Event()
def mexer():
    n = 0
    while not parar.is_set():
        with open(m, "r+b") as f:
            f.seek(0); f.write(n.to_bytes(8, "little"))
        n += 1; time.sleep(0.01)
th = threading.Thread(target=mexer); th.start()
t = analisar("arquivo muda durante a análise", m); parar.set(); th.join()
l = laudo(t)
ok("arquivo que muda: laudo avisa", "inalterado=false E um alerta", f"inalterado={l['inalterado']} alertas={[x['titulo'] for x in l['alertas']]} falhas={l['falhas'][:2]}", not l["inalterado"] and bool(l["alertas"]))
m.unlink()
# some no meio
m.write_bytes(b"0" * (600 << 20))
i = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(m)}}); time.sleep(0.6)
m.unlink(); r = s.esperar(i, 60)
ok("arquivo apagado durante a análise", "resposta", r["result"]["content"][0]["text"][-200:] if r else None, bool(r)); vivo("apagado")

# memória do próprio servidor com linha enorme (fora do processo isolado)
import ctypes
class PMC(ctypes.Structure):
    _fields_ = [("cb", W.DWORD), ("f", W.DWORD)] + [(n, ctypes.c_size_t) for n in ("peak", "ws", "a", "b", "c", "d", "pf", "ppf")]
def pico(pid):
    k32.OpenProcess.restype = W.HANDLE
    h = k32.OpenProcess(0x1000 | 0x10, False, pid); m = PMC(); m.cb = ctypes.sizeof(m)
    ctypes.WinDLL("psapi").GetProcessMemoryInfo(W.HANDLE(h), ctypes.byref(m), m.cb); k32.CloseHandle(h); return m.peak >> 20
s.bruto(b"x" * (400 << 20)); time.sleep(1)
res("memória do servidor com linha de 400 MB sem fim", "teto de tamanho de mensagem", f"pico={pico(s.p.pid)} MB", "INFO")
s.bruto(b"\n"); ok("depois da linha de 400 MB", "responde", bool(s.pedir("ping", prazo=30)), bool(s.pedir("ping", prazo=30)))
s.fechar()
ok("nenhum processo sobrando", "[]", descendentes(s.p.pid), not descendentes(s.p.pid))
