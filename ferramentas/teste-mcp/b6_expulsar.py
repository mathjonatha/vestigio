import sys, os, time, json; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("b6_expulsar"); p = d / "provas"; L = d / "laudos"; L.mkdir(); a = p / "a.pdf"; a.write_bytes(pdf({}))
def conf(): (d / "config" / "mcp.json").write_text(json.dumps({"pastas": [str(p)], "clientes": ["claude-code"], "laudos": str(L)}), encoding="utf-8")
conf()
def zera(): reg_limpar(d)
def exp(s, cams=None, fmt="os dois", man=True):
    r = s.chamar("exportar_laudo", {"caminhos": [str(c) for c in (cams or [a])], "formato": fmt, "manifesto": man}, 90)
    return r["result"]["content"][0]["text"], r["result"]["isError"]
# expulsar o histórico com chamadas que não analisam e não contam
longo = p
for i in range(3): longo = longo / ("\U0001F600" * 60 + str(i))
os.makedirs("\\\\?\\" + str(longo)); dois = []
for x in "AB":
    f = longo / ("\U0001F600" * 50 + x + ".pdf"); open("\\\\?\\" + str(f), "wb").write(pdf({})); dois.append(f)
def expulsar(rotulo, preparar, chamada, prazo=420):
    zera(); s = Servidor(d, libera=False); s.analisar("C:\\EVIDENCIA_ANTIGA"); preparar(s)
    n, t0 = 0, time.time()
    while "EVIDENCIA_ANTIGA" in reg_texto(d) and n < 16000 and time.time() - t0 < prazo:
        ids = [s.pedido("tools/call", chamada((n + i) % 2)) for i in range(200)]
        rs = [s.esperar(i, 60) for i in ids]; n += 200
    sumiu = "EVIDENCIA_ANTIGA" not in reg_texto(d)
    t, e, _ = s.analisar(a)
    ok(f"D4: {rotulo} não expulsa o histórico", "há limite, a evidência fica", f"{'SUMIU' if sumiu else 'presente'} após {n} chamadas em {time.time()-t0:.0f}s; registro={sum(f.stat().st_size for f in reg_arquivos(d))>>10} KB; bloqueado={'bloqueado' in (t or '')}; ex.: {rs[-1]['result']['content'][0]['text'][:70]!r}", not sumiu)
    s.fechar(30)
expulsar("ler_laudo_salvo alternando dois arquivos", lambda s: None, lambda i: {"name": "ler_laudo_salvo", "arguments": {"caso": 1, "caminho": str(dois[i])}})
