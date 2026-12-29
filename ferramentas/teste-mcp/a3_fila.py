import sys, os, time, json; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a3_fila"); p = d / "provas"; a = p / "a.pdf"; a.write_bytes(pdf({"Author": "ORIGINAL"}))
s = Servidor(d)
call = lambda x: s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(x)}})
def liberado(r): return bool(r and "result" in r and not r["result"]["isError"])
def cancelar(i): s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}})
g = p / "g.bin"; esparso(g, 1024**3)
# revogar durante a análise
i = call(g); time.sleep(0.8); cfg(d, [], []); r = s.esperar(i, 90)
ok("D2: revogar durante a análise", "não entrega", "entregou" if liberado(r) else r["result"]["content"][0]["text"][:100] if r else None, r and not liberado(r))
cfg(d, [p], ["claude-code"])
# revogar na fila
ids = [call(g), call(g)]; fila = [call(a) for _ in range(3)]; time.sleep(1); cfg(d, [], [])
for i in ids: cancelar(i)
n = sum(liberado(s.esperar(i, 30)) for i in fila)
ok("D2: revogar com análises na fila", "0 entregues", f"{n}/3", n == 0); cfg(d, [p], ["claude-code"])
# instante da entrega: revoga em vários momentos; sucesso que chega >150 ms depois da revogação é violação
viol, piores = 0, []
for k in range(30):
    cfg(d, [p], ["claude-code"]); i = call(a); time.sleep(0.02 + k * 0.05); cfg(d, [], []); t0 = time.time()
    r = s.esperar(i, 30); dt = time.time() - t0
    if liberado(r) and dt > 0.15: viol += 1; piores.append(round(dt, 2))
ok("D2: revogar no instante da entrega (30 momentos)", "nada entregue >150 ms depois", f"violações={viol} {piores[:5]}", viol == 0)
# pasta trocada por outra de mesmo nome
cfg(d, [p], ["claude-code"])
ids = [call(g), call(g)]; i = call(a); time.sleep(1)
for x in ids: cancelar(x)
r = s.esperar(i, 30)
j = call(g); time.sleep(0.8)
try:
    p.rename(d / "provas_velha"); p.mkdir(); (p / "g.bin").write_bytes(b"outro"); renomeou = True
except OSError as e:
    renomeou = str(e)
r = s.esperar(j, 90)
res("D2: trocar a pasta por outra de mesmo nome durante a análise", "não entrega laudo do arquivo antigo", f"renomeou={renomeou}; " + (f"entregou={liberado(r)}: {r['result']['content'][0]['text'][:80]}" if r else "sem resposta"), "INFO")
if renomeou is True:
    a2 = p / "a.pdf"; a2.write_bytes(pdf({"Author": "PASTA_NOVA"}))
    ids = [call(p / "g.bin")]
    t = s.analisar(a2)[0]
    res("D2: pasta nova de mesmo nome continua permitida (permissão é pelo caminho)", "-", "PASTA_NOVA" in t, "INFO")
s.fechar()
g2 = d / "provas_velha" / "g.bin"
for x in (g, g2):
    if x.exists() and x.stat().st_size > 1000: x.unlink()
