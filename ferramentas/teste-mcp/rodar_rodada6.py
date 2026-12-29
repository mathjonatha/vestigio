"""Ataques da rodada 6:  python -I -B rodar_rodada6.py --exe <vestigio.exe> [--claude]"""
import sys, os, subprocess
from pathlib import Path
AQUI = Path(__file__).resolve().parent
env = dict(os.environ, MCP_TESTE_DIR=str(AQUI.parent / "novos"), MCP_EXE=str(Path(sys.argv[sys.argv.index("--exe") + 1]).resolve()))
for n in ["d1_comparar", "d2_novos", "d3_vestigios"] + (["d4_claude"] if "--claude" in sys.argv else []):
    print("=====", n, flush=True)
    subprocess.run([sys.executable, "-I", "-B", "-u", str(AQUI / f"{n}.py")], env=env, timeout=600)
