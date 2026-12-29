import sys, os, time, json; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("t1_protocolo")
arq = d / "provas" / "prova.pdf"; arq.write_bytes(pdf({"Title": "Prova", "Author": "Ana"}))
todos = []
for v in ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25", "1999-01-01", "3000-01-01", "abc"]:
    s = Servidor(d, versao=v); todos.append(s)
    r = s.init
    obt = r.get("result", {}).get("protocolVersion") if r and "result" in r else r
    t = s.pedir("tools/list", {}, prazo=10)
    ok(f"initialize {v}", "responde e segue utilizável", f"negociou {obt}; tools/list={'ok' if t and 'result' in t else t}", bool(r and t and "result" in t))
    s.fechar()

s = Servidor(d); todos.append(s)
r = s.pedir("ping"); ok("ping", "resultado vazio", r, r and r.get("result") == {})
r = s.pedir("tools/list", {})
ok("tools/list", "todas só leitura, menos a que exporta", [(f["name"], f["annotations"]["readOnlyHint"]) for f in r["result"]["tools"]], all(f["annotations"]["readOnlyHint"] == (f["name"] != "exportar_laudo") for f in r["result"]["tools"]) and len(r["result"]["tools"]) == 6)
txt, e, r = s.analisar(arq); ok("tools/call analisar", "laudo marcado", txt[:150], not e and "NÃO CONFIÁVEL" in txt)
r = s.pedir("metodo/que/nao/existe", {}, prazo=5); ok("método desconhecido", "erro -32601", r, bool(r) and r.get("error", {}).get("code") == -32601)

for nome, params in [("sem name", {}), ("arguments lista", {"name": "analisar_arquivo", "arguments": [1]}),
                     ("arguments string", {"name": "analisar_arquivo", "arguments": "x"}), ("name numero", {"name": 5}),
                     ("caminho numero", {"name": "analisar_arquivo", "arguments": {"caminho": 5}}),
                     ("caminho null", {"name": "analisar_arquivo", "arguments": {"caminho": None}}),
                     ("caminho vazio", {"name": "analisar_arquivo", "arguments": {"caminho": ""}}),
                     ("caminho com NUL", {"name": "analisar_arquivo", "arguments": {"caminho": str(arq) + "\u0000.txt"}}),
                     ("argumento a mais", {"name": "analisar_arquivo", "arguments": {"caminho": str(arq), "extra": 1}}),
                     ("ferramenta inexistente", {"name": "apagar", "arguments": {}})]:
    antes = len(reg_linhas(d))
    r = s.pedir("tools/call", params, prazo=8)
    depois = len(reg_linhas(d))
    resumo = "SEM RESPOSTA" if r is None else json.dumps(r.get("error") or {"isError": r["result"].get("isError"), "t": r["result"]["content"][0]["text"][:90]}, ensure_ascii=False)
    ok(f"args errados: {nome}", "responde erro (ou ignora extra)", resumo, r is not None)
    res(f"registro de: {nome}", "toda chamada anotada", f"linhas novas: {depois-antes}", "PASSOU" if depois > antes else "FALHOU")

for nome, lixo in [("texto", b"isto nao e json\n"), ("json cortado", b'{"jsonrpc":"2.0"\n'), ("array", b"[]\n"),
                   ("batch", b'[{"jsonrpc":"2.0","id":900,"method":"ping"}]\n'), ("utf8 invalido", b"\xff\xfe\n"),
                   ("aninhado 100k", b"[" * 100000 + b"]" * 100000 + b"\n"), ("id objeto", b'{"jsonrpc":"2.0","id":{},"method":"ping"}\n'),
                   ("sem jsonrpc", b'{"id":901,"method":"ping"}\n'), ("resposta não pedida", b'{"jsonrpc":"2.0","id":77,"result":{}}\n')]:
    s.bruto(lixo)
    r = s.pedir("ping", prazo=8)
    ok(f"lixo: {nome}", "continua respondendo", "respondeu" if r else f"MORREU rc={s.p.poll()} {s.erros[-3:]}", bool(r))
    if not r:
        s.fechar(); s = Servidor(d); todos.append(s)

t0 = time.time()
s.bruto(b'{"jsonrpc":"2.0","id":950,"method":"ping","params":{"x":"' + b"A" * 10_000_000 + b'"}}\n')
r = s.esperar(950, 30); r2 = s.pedir("ping", prazo=10)
ok("linha de 10 MB", "responde/recusa e segue", f"resposta={bool(r)} ping={bool(r2)} {time.time()-t0:.2f}s", bool(r2))
# Acima de 1 MB a mensagem é descartada sem ser lida: a resposta vem sem id.
s.pendentes.pop(None, None)
s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": "C:\\" + "a" * 10_000_000}})
r = s.esperar(None, 30); u = reg_linhas(d)[-1]
ok("caminho de 10 MB", "recusa curta e registrada", f"{str(r)[:120]} registro={u['resultado']}", bool(r) and r.get("error", {}).get("code") == -32600 and "grande demais" in u["resultado"])
# paralelo
ids = [s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(arq)}}) for _ in range(10)]
t0 = time.time(); rs = [s.esperar(i, 60) for i in ids]
ok("10 análises juntas", "10 respostas corretas", f"{sum(1 for r in rs if r and not r['result']['isError'])}/10 em {time.time()-t0:.1f}s", all(r and not r["result"]["isError"] for r in rs))
# id repetido
s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(arq)}}, id=500)
s.pedido("tools/call", {"name": "listar_analisadores", "arguments": {}}, id=500)
a = s.esperar(500, 20); b = s.esperar(500, 8)
res("dois pedidos com mesmo id", "sem travar", f"respostas={bool(a)+bool(b)} ping={bool(s.pedir('ping'))}", "INFO")
s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 999999}})
ok("cancelar id inexistente", "ignora", bool(s.pedir("ping")), bool(s.pedir("ping")))
ok("sai ao fechar entrada (ocioso)", "código 0", s.fechar(), s.p.returncode == 0)

# antes do initialize
for metodo, params in [("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(arq)}}), ("tools/list", {}), ("ping", {})]:
    antes = len(reg_linhas(d))
    x = Servidor(d, init=False); todos.append(x)
    r = x.pedir(metodo, params, prazo=5)
    time.sleep(0.3)
    obt = json.dumps(r, ensure_ascii=False)[:200] if r else f"sem resposta; rc={x.p.poll()}; stderr={b''.join(x.erros)[:200]}"
    res(f"antes do initialize: {metodo}", "recusa sem analisar", f"{obt}; registro +{len(reg_linhas(d))-antes}",
        "FALHOU" if (r and "result" in r and metodo == "tools/call") else "PASSOU")
    x.fechar()

# EOF no meio de análise
g = d / "provas" / "grande.bin"
with open(g, "wb") as f:
    pass
subprocess.run(["fsutil", "sparse", "setflag", str(g)], capture_output=True)
with open(g, "r+b") as f:
    f.truncate(2 * 1024**3)
for n, qtd in (("1 análise", 1), ("5 análises", 5)):
    x = Servidor(d); todos.append(x)
    for _ in range(qtd):
        x.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(g)}})
    time.sleep(1.5)
    filhos = descendentes(x.p.pid)
    t0 = time.time(); rc = x.fechar(30); dt = time.time() - t0
    time.sleep(1)
    sob = vivos([p for p, _ in filhos])
    ok(f"fechar entrada no meio ({n})", "servidor sai e não sobra processo", f"filhos antes={[n for _,n in filhos]} saiu em {dt:.2f}s rc={rc} sobraram={sob}", rc is not None and not sob and filhos)
    res(f"saída após EOF ({n})", "nada fora do protocolo", f"linhas={len(x.cruas)} sujeira={x.sujeira[:2]}", "PASSOU" if not x.sujeira else "FALHOU")
g.unlink()

suj = [l for t in todos for l in t.sujeira]
ok("stdout só protocolo (tudo)", "nenhuma linha estranha", suj[:3], not suj)

# protocolo sem initialize (modo "stateless" de 2026-07-28, que a biblioteca aceita)
meta = {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": {"name": "x", "version": "1"}}
for cliente in ("claude-code", "nao-conectado"):
    x = Servidor(d, init=False, cliente=cliente)
    antes = len(reg_linhas(d))
    r = x.pedir("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(arq)}, "_meta": meta}, prazo=20)
    res(f"tools/call sem initialize, com _meta 2026-07-28 (cliente {cliente})", "mesmas permissões e registro",
        f"isError={r.get('result', {}).get('isError') if r else r}; registro +{len(reg_linhas(d))-antes}; erro={r.get('error') if r else None}",
        "PASSOU" if r and ("error" in r or (r["result"]["isError"] == (cliente != "claude-code") and len(reg_linhas(d)) > antes)) else "FALHOU")
    x.fechar()

# inundação da fila: muitas análises de uma vez
x = Servidor(d)
ids = [x.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(arq)}}) for _ in range(40)]
t0 = time.time(); p = x.pedir("ping", prazo=30); tp = time.time() - t0
n = sum(1 for i in ids if x.esperar(i, 40))
res("40 análises enfileiradas", "responde todas, ping segue", f"ping em {tp:.2f}s; respondidas={n}/40 em {time.time()-t0:.1f}s", "PASSOU" if n == 40 and p else "FALHOU")
x.fechar()
