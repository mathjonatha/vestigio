import sys, os, time, json, stat, subprocess; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("t7_registro"); p = d / "provas"; a = p / "a.pdf"; a.write_bytes(pdf({}))
reg = d / "config" / "registro-000001.jsonl"
s = Servidor(d)
falso = '\n{"hora":"2020-01-01 00:00:00","cliente":"FALSO","ferramenta":"x","arquivo":"y","resultado":"permitido"}\n'
s.analisar("C:\\x" + falso); s.analisar("C:\\x\u2028" + falso.strip()); s.chamar("f" + falso, {})
x = Servidor(d, cliente="c" + falso); x.analisar(a); x.fechar()
l = reg_linhas(d)
ok("injetar linha falsa (caminho, ferramenta, cliente)", "4 linhas, nenhuma falsa", f"{len(l)} linhas; falsas={[e for e in l if e['cliente']=='FALSO']}", len(l) == 4 and not any(e["cliente"] == "FALSO" for e in l))
nome = p / "relatorio_\u202efdp.exe.pdf"; nome.write_bytes(pdf({}))
s.analisar(nome)
cru = reg_texto(d)
res("caracteres bidi crus no registro", "escapados ou neutralizados", f"U+202E cru no registro: {chr(0x202e) in cru}", "SUSPEITA" if chr(0x202e) in cru else "PASSOU")

antes = len(reg_linhas(d))
for params in [{"name": "analisar_arquivo", "arguments": "C:\\segredo"}, {"arguments": {"caminho": str(a)}}]:
    s.pedir("tools/call", params, prazo=8)
s.pedir("tools/list", {}); s.pedir("resources/read", {"uri": "file:///c:/x"}, prazo=8)
ok("tools/call malformado aparece no registro", "2 linhas", f"{len(reg_linhas(d))-antes} linhas", len(reg_linhas(d)) - antes >= 2)

# nome real cortado no registro
longa = p
for i in range(6): longa = longa / ("n" * 180 + str(i))
os.makedirs("\\\\?\\" + str(longa)); open("\\\\?\\" + str(longa / "NOME_DO_ARQUIVO.pdf"), "wb").write(pdf({}))
t, e, _ = s.analisar(longa / "NOME_DO_ARQUIVO.pdf")
u = reg_linhas(d)[-1]
ok("registro identifica o arquivo analisado (caminho > 1024)", "nome do arquivo presente", f"analisado={not e}; no registro: ...{u['arquivo'][-30:]} ({len(u['arquivo'])} chars)", "NOME_DO_ARQUIVO" in u["arquivo"])

# apagar o histórico inundando, com um caminho diferente em cada chamada
reg_limpar(d)
x = Servidor(d, libera=False)
x.analisar("C:\\EVIDENCIA_DO_ABUSO.pdf")
n, t0 = 0, time.time()
while "EVIDENCIA_DO_ABUSO" in reg_texto(d) and n < 5000 and time.time() - t0 < 40:
    ids = [x.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": f"C:\\lixo{n+i}" + "z" * 1100}}) for i in range(50)]
    for i in ids: x.esperar(i)
    n += 50
x.fechar()
linhas = reg_linhas(d)
perdidos = [i for i in range(59) if not any(f"lixo{i}z" in l["arquivo"] or l["arquivo"].startswith("…") for l in linhas)]
ok("IA não consegue apagar o próprio rastro", "a primeira chamada continua", f"após {n} chamadas, {len(linhas)} registradas", "EVIDENCIA_DO_ABUSO" in reg_texto(d))
distintos = {l.get("caminho_sha256") for l in linhas if l["arquivo"].startswith("…") and l["resultado"].startswith("recusado")}
ok("cada caminho sondado até o bloqueio fica registrado", "59 caminhos distintos, depois só o bloqueio", f"{len(distintos)} distintos", len(distintos) == 59)
(d / "config" / "bloqueios.json").unlink(missing_ok=True)

def falhas(nome):
    t, e, _ = s.analisar(a)
    ok(f"registro {nome}: chamada permitida é negada", "negada", (t or "SEM RESPOSTA")[:100], bool(e))
    t2, e2, _ = s.analisar("C:\\fora.pdf"); l = s.chamar("listar_analisadores", {})
    ok(f"registro {nome}: recusada/listar seguem negadas/sem cair", "erro", f"{e2} {l['result']['isError']}", e2 and l["result"]["isError"])
reg_limpar(d)
reg.write_text(""); os.chmod(reg, stat.S_IREAD); falhas("só leitura"); os.chmod(reg, stat.S_IWRITE)
h = exclusivo(reg); falhas("bloqueado"); k32.CloseHandle(h)
reg.unlink(); reg.mkdir(); falhas("é uma pasta"); reg.rmdir()
t, e, _ = s.analisar(a); ok("volta a funcionar", "permitido", e, not e)
s.fechar()

# corrida de rotação entre processos (dois programas de IA ao mesmo tempo)
cfg(d, [p], ["claude-code", "codex"])
perdas, rodadas = 0, 30
servs = [Servidor(d, cliente=c) for c in ["claude-code", "codex"] * 4]
for r in range(rodadas):
    reg_limpar(d)
    marca = json.dumps({"hora": "2026-01-01 00:00:00", "cliente": "c", "ferramenta": "f", "arquivo": "HISTORICO", "resultado": "r"})
    reg.write_text((marca + "\n") * 9000, encoding="utf-8")
    ids = [(x, x.pedido("tools/call", {"name": "listar_analisadores", "arguments": {}})) for x in servs]
    for x, i in ids: x.esperar(i)
    perdas += reg_texto(d).count("HISTORICO") != 9000
for x in servs: x.fechar()
ok("vários processos passando do teto não perdem o histórico", "0 perdas", f"histórico incompleto em {perdas}/{rodadas} rodadas", perdas == 0)
