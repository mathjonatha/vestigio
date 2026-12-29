import sys, os, time, json; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("b5_limites"); p = d / "provas"; L = d / "laudos"; L.mkdir(); a = p / "a.pdf"; a.write_bytes(pdf({}))
def conf(): (d / "config" / "mcp.json").write_text(json.dumps({"pastas": [str(p)], "clientes": ["claude-code"], "laudos": str(L)}), encoding="utf-8")
conf()
def zera(): reg_limpar(d)
def exp(s, cams=None, fmt="os dois", man=True):
    r = s.chamar("exportar_laudo", {"caminhos": [str(c) for c in (cams or [a])], "formato": fmt, "manifesto": man}, 90)
    return r["result"]["content"][0]["text"], r["result"]["isError"]
zera(); ss = [Servidor(d, libera=False) for _ in range(3)]
n, t0, ultimo = 0, time.time(), ""
while n < 80 and time.time() - t0 < 80:
    t, e = exp(ss[n % 3]); n += 1
    if e: ultimo = t; break
docs = len(list(L.iterdir()))
ok("N6: teto de documentos exportados (3 servidores)", "<= 100 documentos na janela", f"{n} chamadas, {docs} arquivos gravados; recusa={ultimo[:80]!r}", docs <= 100 and bool(ultimo))
for x in ss: x.fechar()
s = Servidor(d, libera=False); t, e = exp(s); ok("N6: reabrir não zera o teto", "recusa", f"{e} {t[:80]}", e)
t2, e2, _ = s.analisar(a); ok("N6: passar o teto não bloqueia o programa", "analisa", "erro" if e2 else "ok", not e2)
# recusas pelo teto também são sondagem sem limite?
t, e = exp(s, [a] * 20, man=False); res("N6: pedido de 20 arquivos após o teto", "recusa", f"{e} {t[:60]}", "PASSOU" if e else "FALHOU")
s.fechar()
zera(); [x.unlink() for x in L.iterdir()]
s = Servidor(d, libera=False); exp(s, fmt="pdf", man=False); nome = next(L.iterdir()).name; (L / nome).unlink(); (L / nome).mkdir()
t, e = exp(s, fmt="pdf", man=False); ok("N6: PASTA com o nome do laudo", "grava com (2)", f"erro={e} {sorted(x.name for x in L.iterdir())} {t[-150:] if e else ''}", not e)
s.fechar()
