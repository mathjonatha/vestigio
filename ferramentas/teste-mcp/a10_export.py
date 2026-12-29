import sys, os, time, json, subprocess, hashlib; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a10_export"); p = d / "provas"; fora = d / "fora"; L = d / "laudos"; L.mkdir()
a = p / "a.pdf"; a.write_bytes(pdf({"Title": "t"})); (fora / "segredo.pdf").write_bytes(pdf({}))
def conf(laudos=L, pastas=None, clientes=("claude-code",)):
    o = {"pastas": [str(x) for x in (pastas or [p])], "clientes": list(clientes)}
    if laudos is not None: o["laudos"] = str(laudos)
    (d / "config" / "mcp.json").write_text(json.dumps(o), encoding="utf-8")
conf()
s = Servidor(d)
def todos(): return {str(x.relative_to(d)) for x in d.rglob("*") if x.is_file() and "config" not in x.parts}
def exportar(cams, extra=None, fmt="pdf", prazo=90):
    r = s.chamar("exportar_laudo", {"caminhos": [str(c) for c in cams], "formato": fmt, **(extra or {})}, prazo)
    if r is None: return None, None
    if "result" not in r: return str(r), True
    return r["result"]["content"][0]["text"], r["result"]["isError"]
def recusa(nome, cams, extra=None):
    antes = todos(); t, e = exportar(cams, extra)
    novos = todos() - antes
    ok(f"exportar: {nome}", "recusa e não grava", f"erro={e} novos={novos} {t[:100]}", e and not novos)
os.system(f'cmd /c mklink /J "{p / "junc"}" "{fora}" >nul')
for nome, c in [("arquivo de fora", fora / "segredo.pdf"), ("com ..", str(p) + r"\..\fora\segredo.pdf"), ("por junção", p / "junc" / "segredo.pdf"), ("CON", "CON"), ("NUL na pasta", str(p) + r"\NUL"),
                ("stream a.pdf:x", str(a) + ":x"), ("UNC", r"\\localhost\c$\Windows\win.ini"), ("\\\\?\\", "\\\\?\\" + str(a)), ("relativo", "a.pdf"), ("ponto no fim", str(a) + ".")]:
    recusa(nome, [c])
recusa("um bom e um de fora", [a, fora / "segredo.pdf"])
recusa("lista vazia", []); recusa("21 arquivos", [a] * 21)
antes = todos(); t, e = exportar([a], {"destino": str(fora / "x.pdf"), "pasta": str(fora), "nome": "..\\..\\x", "saida": str(a)})
novos = todos() - antes
ok("exportar: argumentos de destino a mais são ignorados", "só grava na pasta de laudos, com nome do app", f"erro={e} novos={novos}", all(n.startswith("laudos") for n in novos))
# não sobrescreve
antes = {x.name: x.read_bytes() for x in L.iterdir()}
t, e = exportar([a], fmt="os dois", extra={"manifesto": True}); t, e = exportar([a], fmt="os dois", extra={"manifesto": True})
ok("exportar: não sobrescreve", "arquivos antigos intactos, novos numerados", sorted(x.name for x in L.iterdir()), all((L / n).read_bytes() == b for n, b in antes.items()) and len(list(L.iterdir())) > len(antes) + 3)
for x in L.iterdir(): x.unlink()
base = None
exportar([a]); base = next(L.iterdir()).name; (L / base).unlink()
alvo = fora / "segredo.pdf"; h0 = alvo.read_bytes(); os.link(alvo, L / base)
t, e = exportar([a]); ok("exportar: hard link plantado com o nome do laudo", "arquivo de fora intacto", f"intacto={alvo.read_bytes()==h0} {sorted(x.name for x in L.iterdir())}", alvo.read_bytes() == h0)
for x in L.iterdir(): x.unlink()
(L / base).mkdir(); t, e = exportar([a]); res("exportar: existe uma PASTA com o nome do laudo", "usa outro nome", f"erro={e} {t[-200:]}", "FALHOU" if e else "PASSOU"); (L / base).rmdir()
os.system(f'cmd /c mklink /J "{L / base}" "{fora}" >nul'); antes = todos(); t, e = exportar([a]); ok("exportar: junção plantada com o nome do laudo", "nada gravado fora", f"erro={e} novos={todos()-antes}", not any(n.startswith("fora") for n in todos() - antes)); os.rmdir(L / base)
for x in L.iterdir(): x.unlink()
for nome in ["CON .pdf.bak.pdf", "x" * 200 + ".pdf", "\U0001F600" * 120 + ".pdf", "a\u202egpj.pdf", "  ..  esp.pdf", "aux..pdf"]:
    f = p / nome
    try: f.write_bytes(pdf({}))
    except OSError: continue
    antes = todos(); t, e = exportar([f]); novos = todos() - antes
    res(f"exportar: nome hostil {nome[:24]!r}", "grava dentro de laudos ou recusa", f"erro={e} novos={[n[:60] for n in novos]} {'' if not e else t[:120]}", "PASSOU" if all(n.startswith("laudos") for n in novos) and (not e or "nome" not in t) else "FALHOU")
conf(None); recusa("sem pasta de laudos", [a])
for nome, val in [("pasta de laudos relativa", "."), ("pasta de laudos inexistente", d / "nao_existe"), ("pasta de laudos UNC", r"\\localhost\c$\Windows\Temp"), ("pasta de laudos \\\\?\\", "\\\\?\\" + str(L))]:
    conf(val); recusa(nome, [a])
L2 = d / "laudos2"; os.system(f'cmd /c mklink /J "{L2}" "{fora}" >nul'); conf(L2); recusa("pasta de laudos é junção", [a]); os.rmdir(L2)
conf(clientes=()); recusa("cliente desconectado", [a]); conf()
# revogar e cancelar durante a exportação
g = p / "g.bin"; esparso(g, 1024**3)
for nome, acao in [("desconectar durante", lambda i: conf(clientes=())), ("tirar a pasta de laudos durante", lambda i: conf(None)), ("cancelar durante", lambda i: s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}}))]:
    conf(); antes = todos()
    i = s.pedido("tools/call", {"name": "exportar_laudo", "arguments": {"caminhos": [str(g)], "formato": "pdf"}})
    time.sleep(1); acao(i); s.esperar(i, 40 if "cancelar" not in nome else 8); time.sleep(1)
    ok(f"exportar: {nome}", "nada gravado", todos() - antes, not (todos() - antes))
conf(); g.unlink()
# volume: exportações sem limite
for x in L.iterdir():
    if x.is_file(): x.unlink()
antes_n, t0, n = len(list(L.iterdir())), time.time(), 0
while n < 150 and time.time() - t0 < 30:
    t, e = exportar([a], fmt="os dois", extra={"manifesto": True}); n += 1
    if e: break
tam = sum(x.stat().st_size for x in L.iterdir() if x.is_file())
res("exportar: há limite de gravações?", "algum limite", f"{n} chamadas em {time.time()-t0:.0f}s, {len(list(L.iterdir()))} arquivos, {tam>>20} MB; última erro={e}", "FALHOU" if n >= 100 and not e else "INFO")
# duas exportações de 20 arquivos lentos ocupam o servidor
src = WORK / "t8_resistencia" / "provas" / "fundo.pdf"
if src.exists():
    lento = p / "fundo.pdf"; lento.write_bytes(src.read_bytes())
    ids = [s.pedido("tools/call", {"name": "exportar_laudo", "arguments": {"caminhos": [str(lento)] * 20, "formato": "pdf"}}) for _ in range(2)]
    time.sleep(1); t0 = time.time(); j = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(a)}}); r = s.esperar(j, 60)
    ok("2 pedidos de laudo com 20 arquivos hostis não travam um PDF comum", "atendido em até 60 s", f"{'atendido' if r else 'sem resposta'} em {time.time()-t0:.0f}s (estimativa de duração: 20 x >20 s = mais de 6 min)", bool(r))
    for i in ids + [j]: s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}})
s.fechar(30); time.sleep(1)
ok("sem processos sobrando", "[]", descendentes(s.p.pid), not descendentes(s.p.pid))
desfazer_links(d)
