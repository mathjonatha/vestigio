import sys, os, io, json, time, zipfile, struct, base64, ctypes; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("b3_recursos"); p = d / "provas"; a = p / "a.pdf"; a.write_bytes(pdf({}))
class PMC(ctypes.Structure):
    _fields_ = [("cb", W.DWORD), ("f", W.DWORD)] + [(n, ctypes.c_size_t) for n in ("peak", "ws", "a", "b", "c", "d", "pf", "ppf")]
k32.OpenProcess.restype = W.HANDLE
def pico(pid):
    h = k32.OpenProcess(0x1000 | 0x10, False, pid)
    if not h: return 0
    m = PMC(); m.cb = ctypes.sizeof(m); ctypes.WinDLL("psapi").GetProcessMemoryInfo(W.HANDLE(h), ctypes.byref(m), m.cb); k32.CloseHandle(h); return m.peak >> 20
s = Servidor(d)
def medir(nome, arq, limite=60):
    i = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(arq)}}); t0 = time.time(); picos = {}; r = None
    while time.time() - t0 < 140 and r is None:
        for pid, n in [x for x in descendentes(s.p.pid) if x[1].lower() in ("vestigio.exe", "exiftool.exe", "werfault.exe")]: picos[n] = max(picos.get(n, 0), pico(pid))
        r = s.esperar(i, 0.1)
    dt = time.time() - t0; t = r["result"]["content"][0]["text"] if r else ""; e = r["result"]["isError"] if r else None
    try: l = laudo(t)
    except Exception: l = {}
    time.sleep(0.5); sobra = [n for _, n in descendentes(s.p.pid) if n.lower() in ("vestigio.exe", "exiftool.exe")]
    ok(f"{nome} ({arq.stat().st_size >> 10} KB)", f"laudo em até {limite} s, <= 1 GB, sem sobrar processo", f"{dt:.1f}s erro={e}; pico={picos} MB; sobra={sobra}; bytes={len(t.encode())}; falhas={[f['motivo'][:60] for f in l.get('falhas', [])][:3]} {'' if not e else t[-200:]}", r is not None and not e and dt <= limite and max(picos.values(), default=0) <= 1100 and not sobra and len(t.encode()) <= 24000)
    return dt
def zipb(ent, m=zipfile.ZIP_DEFLATED):
    b = io.BytesIO()
    with zipfile.ZipFile(b, "w", m) as z:
        for n, c in ent: z.writestr(n, c)
    return b.getvalue()
def grava(n, b): f = p / n; f.write_bytes(b); return f
x = zipb([("base.txt", "x")])
for i in range(300): x = zipb([(f"n{i}.zip", x)])
medir("ZIP dentro de ZIP, 300 níveis", grava("niveis.zip", x))
largo = zipb([(f"a{i}.zip", zipb([(f"b{j}.zip", zipb([("c.txt", "x")])) for j in range(100)])) for i in range(100)])
medir("ZIP com 100 x 100 ZIPs dentro", grava("largo.zip", largo))
bomba_buf = io.BytesIO()
with zipfile.ZipFile(bomba_buf, "w", zipfile.ZIP_DEFLATED) as z:
    with z.open("zeros.bin", "w", force_zip64=True) as f:
        bloco = bytes(16 << 20)
        for _ in range(128): f.write(bloco)
bomba = bomba_buf.getvalue()
medir("bomba de 2 GB num filho de ZIP (2 níveis)", grava("bomba.zip", zipb([(f"b{i}.zip", bomba) for i in range(20)])))
medir("bomba dentro de DOCX incorporado", grava("bomba.docx", zipb([("[Content_Types].xml", "<Types/>"), ("word/document.xml", "<d/>")] + [(f"word/embeddings/o{i}.zip", bomba) for i in range(50)])))
def eml(n, dados=b"QUJD\r\n"):
    h = b"From: a@x.com\r\nTo: b@x.com\r\nSubject: s\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=B\r\n\r\n"
    return h + b"".join(b"--B\r\nContent-Type: application/octet-stream; name=\"f%d.bin\"\r\nContent-Disposition: attachment; filename=\"f%d.bin\"\r\nContent-Transfer-Encoding: base64\r\n\r\n" % (i, i) + dados for i in range(n)) + b"--B--\r\n"
medir("e-mail com 1.000 anexos", grava("mil.eml", eml(1000)))
medir("e-mail com 100.000 anexos", grava("cemmil.eml", eml(100_000)))
prof = b"From: a@x.com\r\nSubject: z\r\n\r\nx\r\n"
for i in range(400): prof = b"From: a@x.com\r\nSubject: z\r\nMIME-Version: 1.0\r\nContent-Type: message/rfc822\r\n\r\n" + prof
medir("e-mail dentro de e-mail, 400 níveis", grava("fundo.eml", prof))
def jpeg_grande(lado, mini=None):
    seg = lambda m, c: b"\xff" + bytes([m]) + struct.pack(">H", len(c) + 2) + c
    dqt = seg(0xDB, b"\x00" + b"\x10" * 64)
    sof = seg(0xC0, b"\x08" + struct.pack(">HH", lado, lado) + b"\x01\x01\x11\x00")
    dht = seg(0xC4, b"\x00" + b"\x01" + b"\x00" * 15 + b"\x00") + seg(0xC4, b"\x10" + b"\x01" + b"\x00" * 15 + b"\x00")
    sos = seg(0xDA, b"\x01\x01\x00\x00\x3f\x00")
    blocos = ((lado + 7) // 8) ** 2
    dados = b"\x00" * (blocos * 2 // 8 + 1)
    app1 = b""
    if mini:
        tiff = b"II*\x00" + struct.pack("<I", 8) + struct.pack("<H", 0) + struct.pack("<I", 14) + struct.pack("<H", 2) + struct.pack("<HHII", 0x0201, 4, 1, 44) + struct.pack("<HHII", 0x0202, 4, 1, len(mini)) + struct.pack("<I", 0) + mini
        app1 = seg(0xE1, b"Exif\x00\x00" + tiff)
    return b"\xff\xd8" + app1 + dqt + sof + dht + sos + dados + b"\xff\xd9"
mini = jpeg_grande(64)
grande = jpeg_grande(9900, mini)
medir("JPEG de 98 megapixels com miniatura", grava("grande.jpg", grande))
medir("ZIP com 200 JPEGs de 98 megapixels", grava("muitasfotos.zip", zipb([(f"f{i}.jpg", grande) for i in range(200)])), limite=90)
seg_com = b"\xff\xfe" + struct.pack(">H", 10) + b"abcdefgh"
seg_app = b"\xff\xe1" + struct.pack(">H", 40) + b"http://ns.adobe.com/xap/1.0/\x00<x:xm!>"
medir("JPEG com 200 mil blocos", grava("blocos.jpg", mini[:2] + (seg_com + seg_app) * 100_000 + mini[2:]))
medir("JPEG com 20 MB depois do fim cheios de marcas", grava("sobra.jpg", grande + b"\xff\xd8\xff\xe0PK\x03\x04" * 2_000_000), limite=60)
# arquivo lento de verdade: 3 GB esparso
g = p / "lento.bin"; esparso(g, 3 * 1024**3)
t0 = time.time(); medir("3 GB esparso (lento de verdade)", g, limite=120); um = time.time() - t0
call = lambda x: s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(x)}})
ids = [call(g) for _ in range(20)]; maxf, t0 = 0, time.time()
while time.time() - t0 < 4: maxf = max(maxf, sum(1 for _, n in descendentes(s.p.pid) if n == "vestigio.exe")); time.sleep(0.05)
tp = time.time(); pg = s.pedir("ping", prazo=10); tp = time.time() - tp
ok("20 pedidos lentos em paralelo", "exatamente 2 filhos, ping < 2 s", f"filhos={maxf} ping={tp:.2f}s", maxf == 2 and pg and tp < 2)
for i in ids: s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}})
time.sleep(2); ok("depois de cancelar os 20: nenhum filho", "[]", descendentes(s.p.pid), not [n for _, n in descendentes(s.p.pid) if n != "conhost.exe"])
i = call(g); time.sleep(3); filhos = [x for x, _ in descendentes(s.p.pid)]; s.p.kill(); s.p.wait(); time.sleep(2)
ok("matar o servidor durante análise em andamento", "nenhum filho sobra", f"filhos antes={len(filhos)} sobraram={vivos(filhos)}", filhos and not vivos(filhos))
g.unlink()
