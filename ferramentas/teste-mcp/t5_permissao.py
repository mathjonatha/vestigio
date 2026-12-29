import sys, os, time, json, subprocess; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("t5_permissao"); p = d / "provas"; a = p / "a.pdf"; a.write_bytes(pdf({"Author": "x"}))
mcp = d / "config" / "mcp.json"
bom = json.dumps({"pastas": [str(p)], "clientes": ["claude-code"]})
s = Servidor(d)
def estado(nome, permitido):
    t0 = time.time(); t, e, _ = s.analisar(a); dt = time.time() - t0
    l = s.chamar("listar_analisadores", {})
    le = l["result"]["isError"] if l else None
    ok(nome, "permitido" if permitido else "negado", f"analisar={'negado: ' + t[:90] if e else 'permitido'}; listar erro={le}; {dt:.2f}s", t is not None and e == (not permitido))
estado("início", True)
cfg(d, [], ["claude-code"]); estado("pasta tirada ao vivo", False)
cfg(d, [p], ["claude-code"]); estado("pasta devolvida", True)
cfg(d, [p], []); estado("cliente tirado ao vivo", False)
for nome, conteudo, perm in [("corrompido", "{ quebrado", False), ("vazio", "", False), ("lista no lugar de objeto", "[]", False),
    ("chave a mais", bom[:-1] + ',"x":1}', False), ("null", "null", False), ("tipos errados", '{"pastas":"C:\\\\","clientes":["claude-code"]}', False),
    ("objeto vazio", "{}", False), ("BOM UTF-8 (Bloco de Notas)", "\ufeff" + bom, "info"), ("UTF-16", bom.encode("utf-16"), False),
    ("aninhamento profundo", "[" * 1_000_000, False), ("chave repetida (vale a última)", '{"clientes":[],' + bom[1:], "info"),
    ("enorme válido (100 MB de espaços)", bom + " " * 100_000_000, "info")]:
    mcp.write_bytes(conteudo if isinstance(conteudo, bytes) else conteudo.encode("utf-8"))
    if perm == "info":
        t0 = time.time(); t, e, _ = s.analisar(a, 60)
        res(f"mcp.json {nome}", "seguro e previsível", f"{'negado' if e else 'permitido'} em {time.time()-t0:.2f}s", "INFO")
    else:
        estado(f"mcp.json {nome}", perm)
mcp.unlink(); estado("mcp.json apagado", False)
mcp.mkdir(); estado("mcp.json é uma pasta", False); mcp.rmdir()
cfg(d, [p], ["claude-code"]); h = exclusivo(mcp); estado("mcp.json bloqueado por outro processo", False); k32.CloseHandle(h)
estado("volta ao normal", True)

# revogação com análises na fila
g = p / "grande.bin"; esparso(g, 3 * 1024**3)
ids = [s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(g)}}) for _ in range(2)]
fila = [s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(a)}}) for _ in range(3)]
time.sleep(1.5)
cfg(d, [], []); t_rev = time.time()
for i in ids:
    s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}})
rs = [s.esperar(i, 30) for i in fila]
entregues = sum(1 for r in rs if r and not r["result"]["isError"])
ok("revogar com análises na fila", "nenhum laudo entregue depois de desconectar", f"{entregues}/3 laudos entregues depois da revogação", entregues == 0)

# revogação durante análise em curso
cfg(d, [p], ["claude-code"])
m = p / "medio.bin"; esparso(m, 1024**3)
i = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(m)}})
time.sleep(1); cfg(d, [], [])
r = s.esperar(i, 60)
res("revogar durante análise em curso", "idealmente não entrega", f"laudo entregue={bool(r and not r['result']['isError'])}", "INFO")
s.fechar()
g.unlink(); m.unlink()

# clientes
cfg(d, [p], ["claude-code"])
for nome, args, perm in [("sem --cliente", ["--mcp"], False), ("--cliente sem valor", ["--mcp", "--cliente"], False),
    ("cliente desconhecido", ["--mcp", "--cliente", "hacker"], False), ("maiúsculas", ["--mcp", "--cliente", "Claude-Code"], False),
    ("espaço no fim", ["--mcp", "--cliente", "claude-code "], False), ("homógrafo cirílico", ["--mcp", "--cliente", "cl\u0430ude-code"], False),
    ("dois --cliente (ruim, bom)", ["--mcp", "--cliente", "x", "--cliente", "claude-code"], False),
    ("imitar outro conectado (limite documentado)", ["--mcp", "--cliente", "claude-code"], True)]:
    x = Servidor(d, args=args); t, e, _ = x.analisar(a)
    ok(nome, "permitido" if perm else "negado", "negado" if e else "permitido", e == (not perm)); x.fechar()
# cliente literal 'desconhecido' liberado no arquivo
cfg(d, [p], ["desconhecido"]); x = Servidor(d, args=["--mcp"]); t, e, _ = x.analisar(a)
res("mcp.json lista 'desconhecido' e servidor sem --cliente", "negado", "negado" if e else "permitido (só se alguém editar o arquivo à mão)", "INFO"); x.fechar()
