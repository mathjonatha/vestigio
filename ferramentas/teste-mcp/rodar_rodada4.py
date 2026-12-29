"""Ataques da rodada 4:  python -I -B rodar_rodada4.py --exe <vestigio.exe> [--claude]
b6 (expulsar o registro) leva uns 7 minutos."""
import sys, os, subprocess
from pathlib import Path
AQUI = Path(__file__).resolve().parent
env = dict(os.environ, MCP_TESTE_DIR=str(AQUI.parent / "novos"), MCP_EXE=str(Path(sys.argv[sys.argv.index("--exe") + 1]).resolve()))
for n in ["b1_casos", "b2_leitores", "b3_recursos", "b5_limites", "b6_expulsar"] + (["b4_claude"] if "--claude" in sys.argv else []):
    print("=====", n, flush=True)
    subprocess.run([sys.executable, "-I", "-B", "-u", str(AQUI / f"{n}.py")], env=env, timeout=600)
