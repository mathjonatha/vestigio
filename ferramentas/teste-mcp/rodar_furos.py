"""Ataques novos (depois da correção):  python -I -B rodar_furos.py --exe <vestigio.exe> [--claude]"""
import sys, os, subprocess, tempfile
from pathlib import Path
AQUI = Path(__file__).resolve().parent
BASE = Path(os.environ.get("MCP_TESTE_DIR", Path(tempfile.gettempdir()) / "teste-mcp"))
env = dict(os.environ, MCP_TESTE_DIR=str(BASE))
env["MCP_EXE"] = str(Path(sys.argv[sys.argv.index("--exe") + 1]).resolve())
nomes = ["a1_vaz", "a2_teto", "a3_fila", "a4_reg", "a6_mem"]
if not (BASE / "work" / "t8_resistencia" / "provas" / "fundo.pdf").exists():
    nomes.append("t8_resistencia")
nomes.append("a5_lentos")
if "--claude" in sys.argv:
    nomes.append("a7_claude")
for n in nomes:
    print("=====", n, flush=True)
    subprocess.run([sys.executable, "-I", "-B", "-u", str(AQUI / f"{n}.py")], env=env, timeout=600)
