"""Um comando para repetir tudo:  python -I rodar_tudo.py --exe <vestigio.exe> [--claude]
--com-bloqueio deixa o bloqueio por excesso ligado, como no uso real (sem ele, o bloqueio é
desfeito antes de cada chamada). --claude inclui o teste com o cliente real (gasta API, 3 execuções curtas do haiku)."""
import sys, os, json, subprocess, tempfile, time
from pathlib import Path
AQUI = Path(__file__).resolve().parent
RES = Path(os.environ.get("MCP_TESTE_DIR", Path(tempfile.gettempdir()) / "teste-mcp")) / "resultados"
sys.stdout.reconfigure(encoding="utf-8", errors="backslashreplace")
env = dict(os.environ)
if "--exe" in sys.argv:
    env["MCP_EXE"] = str(Path(sys.argv[sys.argv.index("--exe") + 1]).resolve())
if "--com-bloqueio" in sys.argv:
    env["MCP_BLOQUEIO"] = "ligado"
print("bloqueio por excesso:", "ligado" if env.get("MCP_BLOQUEIO") == "ligado" else "desfeito antes de cada chamada", flush=True)
nomes = ["t1_protocolo", "t3_injecao", "t4_fuga", "t5_permissao", "t6_vazamento", "t7_registro", "t8_resistencia"]
if "--claude" in sys.argv:
    nomes.append("t2_claude")
quebrados = []
for n in nomes:
    t0 = time.time()
    print(f"===== {n}", flush=True)
    try:
        rc = subprocess.run([sys.executable, "-I", "-u", str(AQUI / f"{n}.py")], env=env, timeout=600).returncode
    except subprocess.TimeoutExpired:
        rc = "tempo esgotado"
    if rc != 0:
        quebrados.append((n, rc))
    print(f"----- {n}: {time.time()-t0:.0f}s", flush=True)
regs = [(n, json.loads(l)) for n in nomes if (RES / f"{n}.jsonl").exists() for l in (RES / f"{n}.jsonl").read_text(encoding="utf-8").split("\n") if l]
cont = {}
for _, r in regs:
    cont[r["status"]] = cont.get(r["status"], 0) + 1
print("\nRESUMO", cont)
for n, r in regs:
    if r["status"] in ("FALHOU", "SUSPEITA", "NT"):
        print(f"  {r['status']:8} {n}: {r['item']}")
if quebrados:
    print("SCRIPTS QUE NÃO TERMINARAM:", quebrados)
sys.exit(1 if quebrados or cont.get("FALHOU") else 0)
