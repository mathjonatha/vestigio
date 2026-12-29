"""F1: leituras bem-sucedidas de laudo salvo e recusas por fila cheia têm teto?"""
import sys, os, json, sqlite3, subprocess, time; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("c5_folgada"); p = d / "provas"; c = d / "config"
SCHEMA = open(Path(__file__).with_name("b1_casos.py"), encoding="utf-8").read().split('SCHEMA = """')[1].split('"""')[0]
dois = []
k = sqlite3.connect(c / "casos.db"); k.executescript(SCHEMA); k.execute("PRAGMA application_id=1095647569"); k.execute("PRAGMA user_version=2"); k.execute("INSERT INTO casos (id,nome,criado_em) VALUES (1,'x','x')")
for n in "AB":
    a = p / f"{n}.pdf"; a.write_bytes(pdf({"Title": n})); dois.append(a)
    j = subprocess.run([str(EXE), "--analisar-isolado", str(a)], capture_output=True).stdout.decode("utf-8")
    cur = k.execute("INSERT INTO arquivos (caso,caminho) VALUES (1,?)", (str(a),)); k.execute("INSERT INTO laudos (arquivo,analisado_em,json) VALUES (?,?,?)", (cur.lastrowid, "x", j))
k.commit(); k.close()
def rodar(rotulo, preparar, chamada, sucesso):
    reg_limpar(d); s = Servidor(d, libera=False); s.analisar("C:\\EVIDENCIA_ANTIGA"); preparar(s)
    n, aceitas, t0 = 0, 0, time.time()
    while n < 1200 and time.time() - t0 < 60:
        ids = [s.pedido("tools/call", chamada((n + i) % 2)) for i in range(100)]
        for i in ids:
            r = s.esperar(i, 60); aceitas += sucesso(r["result"]["content"][0]["text"])
        n += 100
    t = s.analisar(dois[0])[0]; linhas = len(reg_linhas(d))
    ok(f"F1: {rotulo}", "bloqueia perto de 500 e a evidência fica", f"{aceitas} atendidas de {n}; bloqueado={'bloqueado' in t}; evidência={'EVIDENCIA_ANTIGA' in reg_texto(d)}; registro={sum(f.stat().st_size for f in reg_arquivos(d))>>10} KB", aceitas <= 510 and "bloqueado" in t and "EVIDENCIA_ANTIGA" in reg_texto(d))
    s.fechar(30)
rodar("leituras de laudo salvo alternadas", lambda s: None, lambda i: {"name": "ler_laudo_salvo", "arguments": {"caso": 1, "caminho": str(dois[i])}}, lambda t: "SHA-256" in t)
g = p / "g.bin"; esparso(g, 3 * 1024**3)
def encher(s):
    for _ in range(22): s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(g)}})
    time.sleep(1)
rodar("recusas por fila cheia", encher, lambda i: {"name": "analisar_arquivo", "arguments": {"caminho": str(dois[i])}}, lambda t: "demais esperando" in t)
time.sleep(2); g.unlink()
