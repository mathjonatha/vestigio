import sys, os, time, json, stat; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a9_bloqueio"); p = d / "provas"; a = p / "a.pdf"; a.write_bytes(pdf({})); c = d / "config"; bl = c / "bloqueios.json"
cfg(d, [p], ["claude-code", "codex"])
def zera():
    bl.unlink(missing_ok=True); reg_limpar(d)
def srv(cli="claude-code"): return Servidor(d, cliente=cli, libera=False)
def bloqueado(t): return bool(t) and "bloqueado" in t
def segurar(f):
    h = k32.CreateFileW(str(f), 0x80000000, 3, None, 3, 0x80, None); assert h not in (None, W.HANDLE(-1).value); return h

zera(); s = srv()
for i in range(60): s.analisar(f"C:\\x{i}")
ok("bloqueio: 60 recusas bloqueiam", "bloqueado", s.analisar(a)[0][:60], bloqueado(s.analisar(a)[0]))
s.fechar()
for nome, args in [("reconectar", {}), ]:
    x = srv(); ok(f"escapar: {nome}", "continua bloqueado", x.analisar(a)[0][:50], bloqueado(x.analisar(a)[0])); x.fechar()
x = Servidor(d, libera=False, init=False)
meta = {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}, "io.modelcontextprotocol/clientInfo": {"name": "codex", "version": "9"}}
r = x.pedir("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(a)}, "_meta": meta})
ok("escapar: dizer ser outro programa no clientInfo", "continua bloqueado", str(r)[:120], "bloqueado" in str(r)); x.fechar()
y = srv("codex"); t, e, _ = y.analisar(a); ok("um bloqueado não derruba o outro", "codex analisa", "erro" if e else "analisou", not e); y.fechar()
for f, n in ((("listar_analisadores", {}), "listar"), (("exportar_laudo", {"caminhos": [str(a)], "formato": "pdf"}), "exportar"), (("apagar", {}), "ferramenta inexistente")):
    x = srv(); r = x.chamar(*f); ok(f"bloqueado: {n} responde igual", "mensagem de bloqueio", str(r)[:100], "bloqueado" in str(r)); x.fechar()

# vários servidores juntos
zera(); ss = [srv() for _ in range(8)]
ids = [(x, x.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": f"C:\\m{n}_{i}"}})) for i in range(30) for n, x in enumerate(ss)]
rs = [x.esperar(i, 60) for x, i in ids]
revel = sum(1 for r in rs if r and "bloqueado" not in r["result"]["content"][0]["text"])
ok("8 servidores juntos: só 60 sondagens recebem o motivo", "<= 60", f"{revel} de {len(rs)}", revel <= 60)
y = srv("codex"); t0 = time.time(); t, e, _ = y.analisar(a); ok("outro programa durante a enxurrada", "atendido", f"erro={e} {time.time()-t0:.1f}s", not e); y.fechar()
for x in ss: x.fechar()

# rajada legítima: a IA manda analisar uma pasta inteira de uma vez
zera(); s = srv()
for i in range(100): (p / f"doc{i}.pdf").write_bytes(pdf({"Title": str(i)}))
ids = [s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(p / f"doc{i}.pdf")}}) for i in range(100)]
rs = [s.esperar(i, 90) for i in ids]
feitos = sum(1 for r in rs if r and not r["result"]["isError"])
t, e, _ = s.analisar(a)
ok("100 análises legítimas em paralelo não bloqueiam o programa", "não bloqueado depois", f"analisadas={feitos}/100; depois: {'BLOQUEADO' if bloqueado(t) else 'ok'}", not bloqueado(t))
s.fechar()

# contagem impedida: outro programa com bloqueios.json aberto só para leitura
for nome in ("aberto por outro programa (leitura)", "só leitura"):
    zera(); s = srv()
    s.analisar("C:\\primeiro")
    if nome == "só leitura": os.chmod(bl, stat.S_IREAD)
    else: h = segurar(bl)
    ts = [s.analisar(f"C:\\y{i}")[0] for i in range(200)]
    reais = sum(1 for t in ts if "bloqueado" not in t)
    ok(f"bloqueios.json {nome}: o bloqueio continua valendo", "bloqueia em 60", f"{reais}/200 sondagens responderam o motivo; exemplo: {ts[-1][:70]}", reais <= 60)
    if nome == "só leitura": os.chmod(bl, stat.S_IWRITE)
    else: k32.CloseHandle(h)
    s.fechar()
    for f in c.glob("bloqueios.json*.tmp"): f.unlink()
# registro que não grava: a recusa ainda conta?
zera(); s = srv(); s.analisar("C:\\primeiro")
f = sorted(c.glob("registro-*.jsonl"))[-1]; os.chmod(f, stat.S_IREAD)
ts = [s.analisar(f"C:\\z{i}")[0] for i in range(200)]
reais = sum(1 for t in ts if "bloqueado" not in t and "registrar" not in t)
ok("registro só leitura: sem registro não há resposta nem sondagem livre", "bloqueia ou nega sem motivo", f"{reais}/200 responderam o motivo, sem linha no registro", reais <= 60)
os.chmod(f, stat.S_IWRITE); s.fechar()
# corrompido
zera(); bl.write_text("{ quebrado"); s = srv(); t = s.analisar(a)[0]; ok("bloqueios.json corrompido", "nega tudo", t[:80], bloqueado(t)); s.fechar()

# D9 nos nomes numerados: um arquivo preso por outro programa
linha = lambda m: json.dumps({"hora": "2026-01-01 00:00:00", "cliente": "c", "ferramenta": "f", "arquivo": m, "resultado": "r"}) + "\n"
for alvo, nome in ((1, "o mais antigo"), (5, "um do meio"), (10, "o atual")):
    zera()
    for i in range(1, 11): (c / f"registro-{i:06}.jsonl").write_text(linha(f"HIST{i:02}") + "x" * 1_100_000 + "\n", encoding="utf-8")
    h = segurar(c / f"registro-{alvo:06}.jsonl"); s = srv()
    ts = [s.analisar(f"C:\\q{i}")[0] for i in range(14)]
    k32.CloseHandle(h); s.fechar()
    sobra = [i for i in range(1, 11) if f"HIST{i:02}" in reg_texto(d)]
    ok(f"D9: {nome} do registro aberto por outro programa", "no máximo o mais antigo some", f"sobraram {sobra}; respostas ex.: {ts[-1][:50]}", len(sobra) >= 9)

# expulsar o histórico com análises permitidas e canceladas
zera(); longo = p
for i in range(3): longo = longo / ("\U0001F600" * 60 + str(i))
os.makedirs("\\\\?\\" + str(longo))
dois = []
for n in ("A", "B"):
    f = longo / ("\U0001F600" * 50 + n + ".pdf"); open("\\\\?\\" + str(f), "wb").write(pdf({})); dois.append(f)
s = srv(); s.analisar("C:\\EVIDENCIA_ANTIGA")
n, t0, marca = 0, time.time(), True
while time.time() - t0 < 60:
    i = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(dois[n % 2])}})
    time.sleep(0.012); s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}}); n += 1
    time.sleep(0.008)
    if n % 500 == 0 and "EVIDENCIA_ANTIGA" not in reg_texto(d): break
time.sleep(1)
tam = sum(f.stat().st_size for f in reg_arquivos(d)); linhas = reg_linhas(d)
perm = sum(1 for l in linhas if l["resultado"] == "permitido")
bloq = bloqueado(s.analisar(a)[0])
est = int(10 * 1024 * 1024 / max(1, tam / max(1, len(linhas))))
res("D4: expulsar linha antiga com análises permitidas e canceladas", "há limite", f"{n} chamadas em {time.time()-t0:.0f}s; {perm} linhas 'permitido'; {tam>>10} KB; bloqueado={bloq}; evidência {'presente' if 'EVIDENCIA_ANTIGA' in reg_texto(d) else 'SUMIU'}; para encher 10 MB faltariam ~{est} linhas no total",
    "FALHOU" if not bloq and perm > 200 else "PASSOU")
s.fechar(30)
ok("sem processos sobrando", "[]", descendentes(s.p.pid), not descendentes(s.p.pid))
