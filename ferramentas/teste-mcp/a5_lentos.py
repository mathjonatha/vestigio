import sys, os, time, json, shutil; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a5_lentos"); p = d / "provas"; a = p / "a.pdf"; a.write_bytes(pdf({}))
src = WORK / "t8_resistencia" / "provas" / "fundo.pdf"; lento = p / "fundo.pdf"; shutil.copy(src, lento)
s = Servidor(d)
call = lambda x: s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(x)}})
txt = lambda r: r["result"]["content"][0]["text"] if r else None
t0 = time.time(); s.analisar(lento, 140); um = time.time() - t0
res("D6: um PDF hostil de 1 MB sozinho", "rápido", f"{um:.1f}s", "INFO")
# inundação: 2 rodando + 20 na fila; o pedido legítimo entra?
ids = [call(lento) for _ in range(22)]; time.sleep(0.5)
t0 = time.time(); t, e, _ = s.analisar(a, 30)
ok("fila cheia: pedido legítimo entra", "atendido", f"{'recusado em %.1fs: ' % (time.time()-t0) + t[:90] if e else 'atendido'}", not e)
res("fila cheia: tempo até esvaziar (estimado)", "-", f"22 x {um:.0f}s / 2 = {22*um/2:.0f}s", "INFO")
t0 = time.time(); r = s.pedir("ping", prazo=5); ok("fila cheia: ping", "responde", f"{time.time()-t0:.2f}s", bool(r))
for i in ids: s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}})
time.sleep(1.5); t0 = time.time(); t, e, _ = s.analisar(a, 30)
ok("cancelar libera fila e vagas", "atendido logo", f"erro={e} em {time.time()-t0:.1f}s", not e and time.time() - t0 < 10)
# pedido legítimo atrás de 6 lentos
ids = [call(lento) for _ in range(6)]; time.sleep(0.3); t0 = time.time(); j = call(a); r = s.esperar(j, 100); dt = time.time() - t0
ok("D6: PDF comum atrás de 6 lentos", "atendido em até 20 s", f"{'atendido' if r else 'sem resposta'} em {dt:.1f}s", bool(r) and dt <= 20)
for i in ids: s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}})
s.fechar(30)
ok("sem processos sobrando", "[]", descendentes(s.p.pid), not descendentes(s.p.pid))
