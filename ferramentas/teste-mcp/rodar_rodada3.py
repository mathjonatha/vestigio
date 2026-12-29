"""Ataques da rodada 3 (a8 a a12):  python -I -B rodar_rodada3.py --exe <vestigio.exe> [--claude]"""
import sys, os, subprocess
from pathlib import Path
AQUI = Path(__file__).resolve().parent
env = dict(os.environ, MCP_TESTE_DIR=str(AQUI.parent), MCP_EXE=str(Path(sys.argv[sys.argv.index("--exe") + 1]).resolve()))
nomes = ["a8_vaz", "a9_bloqueio", "a9b_corrida"]
if not (AQUI.parent / "work" / "t8_resistencia" / "provas" / "fundo.pdf").exists():
    nomes.append("t8_resistencia")
nomes += ["a10_export", "a11_recursos", "a12_lento_pdf"] + (["a13_claude"] if "--claude" in sys.argv else [])
for n in nomes:
    print("=====", n, flush=True)
    subprocess.run([sys.executable, "-I", "-B", "-u", str(AQUI / f"{n}.py")], env=env, timeout=600)
