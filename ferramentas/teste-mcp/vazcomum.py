"""Marcadores: procurar em texto, hexadecimal, UTF-16, base64 e invertido; e nos documentos exportados."""
import re, base64, subprocess, zipfile, shutil, json
from pathlib import Path
def M(n): return f"KZQ{n}KZQ"
def D(n): return f"KZQDECL{n}KZQ"
def formas(m):
    f = [("texto", m), ("invertido", m[::-1]), ("hex", m.encode().hex()), ("hex", m.encode().hex().upper())]
    for enc in ("utf-16-be", "utf-16-le"):
        f += [("utf16-hex", m.encode(enc).hex()), ("utf16-hex", m.encode(enc).hex().upper())]
    for enc in ("utf-8", "utf-16-be", "utf-16-le"):
        for k in range(3):
            f.append(("base64", base64.b64encode(b"A" * k + m.encode(enc)).decode()[4:-4]))
    return f
def procurar(texto, todos):
    limpo = re.sub(r"\s", "", texto)
    achados = {f"{x[3:-3]}(texto)" for x in re.findall(r"KZQ[A-Za-z0-9]+?KZQ", limpo) if "DECL" not in x}
    for m in todos:
        for forma, v in formas(m):
            if forma != "texto" and len(v) > 10 and v in limpo: achados.add(f"{m[3:-3]}({forma})")
    return sorted(achados)
def textos(o):
    if isinstance(o, dict):
        for k, v in o.items(): yield k; yield from textos(v)
    elif isinstance(o, list):
        for v in o: yield from textos(v)
    elif isinstance(o, str): yield o
def resposta(t):
    try:
        bloco = t.split('">\n', 1)[1].rsplit("\n</dados_do_arquivo", 1)[0]
        return t + "\n" + "\n".join(textos(json.loads(bloco)))
    except Exception:
        return t
def documento(f):
    if f.suffix == ".pdf":
        exe = shutil.which("pdftotext") or r"C:\msys64\ucrt64\bin\pdftotext.exe"
        t = subprocess.run([exe, "-raw", "-enc", "UTF-8", str(f), "-"], capture_output=True).stdout.decode("utf-8", "replace")
        return t + f.read_bytes().decode("latin-1"), len(t) > 200
    if f.suffix == ".xlsx":
        z = zipfile.ZipFile(f); t = "\n".join(z.read(x).decode("utf-8", "replace") for x in z.namelist())
        return t, "sheet" in t
    return f.read_text(encoding="utf-8"), True
