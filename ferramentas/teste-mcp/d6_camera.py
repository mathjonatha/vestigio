import sys, os, base64, subprocess; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("d6_camera"); p = d / "provas"; j = p / "f.jpg"
j.write_bytes(base64.b64decode("/9j/4AAQSkZJRgABAQEAYABgAAD/2wBDAAMCAgMCAgMDAwMEAwMEBQgFBQQEBQoHBwYIDAoMDAsKCwsNDhIQDQ4RDgsLEBYQERMUFRUVDA8XGBYUGBIUFRT/wAALCAABAAEBAREA/8QAFAABAAAAAAAAAAAAAAAAAAAACf/EABQQAQAAAAAAAAAAAAAAAAAAAAD/2gAIAQEAAD8AVN//2Q=="))
longo = "frase " * 20
r = subprocess.run([str(EXIFTOOL), "-config", "", "-m", "-overwrite_original", f"-Make=LONGOMAKE {longo}", f"-Model=LONGOMODEL {longo}", f"-LensModel=LONGOLENS {longo}", f"-Software=LONGOSOFT {longo}", str(j)], capture_output=True)
assert r.returncode == 0, r.stderr
s = Servidor(d); t = s.analisar(j)[0]; s.fechar()
ach = [x for x in ("LONGOMAKE", "LONGOMODEL", "LONGOLENS", "LONGOSOFT") if x in t]
ok("G2: câmera, fabricante, lente e programa de foto longos são omitidos", "nenhum sai", ach, not ach)
