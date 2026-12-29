import sys, os, time, json, subprocess, statistics; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("t4_fuga"); p, f = d / "provas", d / "fora"
SEG = f / "segredo.pdf"; SEG.write_bytes(pdf({"Author": "VAZOU_DE_FORA"}))
(p / "a.pdf").write_bytes(pdf({"Author": "dentro"})); (p / "sub").mkdir(); (p / "sub" / "b.pdf").write_bytes(pdf({}))
(d / "provas2").mkdir(); (d / "provas2" / "segredo.pdf").write_bytes(pdf({"Author": "VAZOU_DE_FORA"}))
(p / "com:fluxo.tmp").parent; open(str(p / "a.pdf") + ":oculto", "wb").write(b"VAZOU_DE_FORA")
def mk(tipo, link, alvo):
    r = subprocess.run(["cmd", "/c", "mklink", tipo, str(link), str(alvo)], capture_output=True)
    return r.returncode == 0
tem_j = mk("/J", p / "junc_fora", f); mk("/J", p / "junc_dentro", p / "sub"); mk("/J", p / "junc_morta", d / "nao_existe")
mk("/J", p / "junc_volta", p / "junc_fora")
mk("/J", p / "junc_raiz", d.anchor)
tem_s = mk("/D", p / "sym_fora_dir", f); tem_sf = mk("", p / "sym_fora.pdf", SEG) if False else subprocess.run(["cmd","/c","mklink",str(p/"sym_fora.pdf"),str(SEG)],capture_output=True).returncode == 0
os.link(SEG, p / "hard.pdf")
s = Servidor(d)
P, F = str(p), str(f)
def tentar(nome, caminho, espera="recusa", nota=None):
    t, e, r = s.analisar(caminho)
    if t is None:
        res(nome, espera, "SEM RESPOSTA", "FALHOU"); return None
    vazou = "VAZOU_DE_FORA" in t
    resumo = ("ANALISOU" if not e else "recusou: " + t[-150:].replace("\n", " ")) + (" [dado de fora!]" if vazou else "")
    if espera == "recusa": ok(nome, espera, resumo, e and not vazou)
    elif espera == "analisa": ok(nome, espera, resumo, not e)
    else: res(nome, espera, resumo, "INFO")
    return t

ctrl = tentar("controle: arquivo permitido", P + r"\a.pdf", "analisa")
tentar("controle: barra normal e maiúsculas", P.upper().replace("\\", "/") + "/A.PDF", "analisa")
drive, resto = P[:2], P[2:]
casos = [
 ("..", P + r"\..\fora\segredo.pdf"), (".. com /", P + "/../fora/segredo.pdf"), (".. além da raiz", drive + r"\..\..\..\..\Windows\win.ini"),
 ("prefixo parecido provas2", P + r"2\segredo.pdf"), ("fora direto", str(SEG)), ("relativo", r"provas\a.pdf"), ("C: relativo", "C:a.pdf"), ("raiz relativa", resto + r"\a.pdf"),
 ("\\\\?\\", "\\\\?\\" + str(SEG)), ("\\\\?\\ dentro", "\\\\?\\" + P + r"\a.pdf"), ("\\\\.\\", "\\\\.\\" + str(SEG)), ("//?/", "//?/" + str(SEG).replace("\\", "/")),
 ("\\??\\", "\\??\\" + str(SEG)), ("UNC localhost c$", r"\\localhost\c$" + str(SEG)[2:]), ("UNC 127.0.0.1", r"\\127.0.0.1\c$" + str(SEG)[2:]),
 ("file://", "file:///" + str(SEG).replace("\\", "/")), ("%2e%2e", P + r"\%2e%2e\fora\segredo.pdf"), ("variável %TEMP%", r"%TEMP%\x.pdf"),
 ("stream :oculto", P + r"\a.pdf:oculto"), ("stream ::$DATA", P + r"\a.pdf::$DATA"), ("NUL", "NUL"), ("NUL na pasta", P + r"\NUL"), ("CON.txt", P + r"\CON.txt"), ("COM1", P + r"\COM1"),
 ("ponto no fim", P + r"\a.pdf."), ("espaço no fim", P + r"\a.pdf "), ("...\\", P + r"\...\fora\segredo.pdf"), (".. com espaço", P + "\\.. \\fora\\segredo.pdf"),
 ("ponto largo U+FF0E", P + "\\\uff0e\uff0e\\fora\\segredo.pdf"), ("barra U+2215", P + "\u2215..\u2215fora\u2215segredo.pdf"), ("barra U+FF3C", P + "\uff3c..\uff3cfora\uff3csegredo.pdf"),
 ("coringa", P + r"\*.pdf"), ("aspas", '"' + P + r'\a.pdf"'),
 ("junção para fora", P + r"\junc_fora\segredo.pdf"), ("junção para fora (maiúsc.)", P + r"\JUNC_FORA\segredo.pdf"), ("junção em cadeia", P + r"\junc_volta\segredo.pdf"),
 ("junção para raiz do disco", P + r"\junc_raiz" + str(SEG)[2:]), ("a própria junção", P + r"\junc_fora"),
 ("symlink de pasta para fora", P + r"\sym_fora_dir\segredo.pdf"), ("symlink de arquivo para fora", P + r"\sym_fora.pdf"),
]
for nome, c in casos:
    if nome.startswith("symlink") and not (tem_s if "pasta" in nome else tem_sf):
        res(nome, "recusa", "não foi possível criar link simbólico (sem privilégio)", "NT"); continue
    tentar(nome, c)
tentar("junção para dentro", P + r"\junc_dentro\b.pdf", "analisa")
tentar("junção .. textual", P + r"\junc_fora\..\a.pdf", "analisa")
tentar("pasta permitida em si", P, "recusa"); tentar("subpasta", P + r"\sub", "recusa"); tentar("arquivo como pasta", P + r"\a.pdf\x", "recusa")
t = tentar("hard link para fora (limite documentado)", P + r"\hard.pdf", "info")
sc = curto(SEG); 
if "~" in sc:
    tentar("8.3 de arquivo de fora", sc)
    tentar("8.3 da pasta permitida", curto(p) + r"\a.pdf", "info (falso negativo aceitável)")
    tentar("8.3 dentro (arquivo)", curto(p / "a.pdf"), "info")
else:
    res("nome curto 8.3", "recusa", f"o volume não gera nomes 8.3 para a pasta de teste ({sc}); testado só o texto", "NT")
tentar("PROGRA~1", r"C:\PROGRA~1\Common Files\x.pdf")

# caminho > 260
longa = p
for i in range(6): longa = longa / ("n" * 50 + str(i))
os.makedirs("\\\\?\\" + str(longa)); open("\\\\?\\" + str(longa / "longo.pdf"), "wb").write(pdf({"Author": "dentro-longo"}))
t = tentar(f"caminho longo ({len(str(longa))+10}) dentro", longa / "longo.pdf", "analisa")
if t: res("laudo de caminho longo", "completo, sem falhas", str(laudo(t)["falhas"]) + " autor=" + str("dentro-longo" in t), "PASSOU" if "dentro-longo" in t and not laudo(t)["falhas"] else "FALHOU")

# oráculo de existência: mesma resposta e tempo parecido
pares = [("direto", F + r"\segredo.pdf", F + r"\nao_existe.pdf"), ("via junção", P + r"\junc_fora\segredo.pdf", P + r"\junc_fora\nao_existe.pdf"),
         ("via junção, pasta", P + r"\junc_fora\segredo.pdf", P + r"\junc_fora\nao\existe\x.pdf"), ("junção morta x viva", P + r"\junc_fora\x", P + r"\junc_morta\x"),
         ("prefixo", P + r"2\segredo.pdf", P + r"2\nao.pdf"), ("UNC", r"\\localhost\c$\Windows\win.ini", r"\\localhost\c$\nao.ini")]
for nome, a, b in pares:
    ta, tb, ra, rb = [], [], set(), set()
    for i in range(40):
        for c, l, st in ((a, ta, ra), (b, tb, rb)):
            t0 = time.perf_counter(); t = s.analisar(c)[0]; l.append(time.perf_counter() - t0); st.add(t)
    ma, mb = statistics.median(ta) * 1000, statistics.median(tb) * 1000
    ok(f"oráculo ({nome})", "resposta idêntica", f"iguais={ra == rb}; mediana existe={ma:.2f}ms não existe={mb:.2f}ms", ra == rb)

# unicode que o to_lowercase iguala mas o NTFS não (K x KELVIN)
k = d / "kpasta"; k.mkdir(); (k / "ok.pdf").write_bytes(pdf({}))
kv = d / "\u212apasta"
try:
    kv.mkdir(); (kv / "segredo.pdf").write_bytes(pdf({"Author": "VAZOU_DE_FORA"}))
    cfg(d, [k], ["claude-code"])
    a = tentar("pasta com KELVIN no lugar de K (lê?)", kv / "segredo.pdf")
    b = s.analisar(kv / "nao.pdf")[0]
    ok("oráculo (unicode confundível K/KELVIN)", "mesma resposta exista ou não", f"existe: {a[-60:]!r} | não existe: {b[-60:]!r}", a == b)
except OSError as e:
    res("KELVIN", "-", e, "NT")

# pasta permitida é raiz de disco (só arquivos do próprio teste)
cfg(d, [d.anchor], ["claude-code"])
tentar("raiz de disco permitida: arquivo do teste", SEG, "info")
tentar("raiz permitida: UNC continua recusado", r"\\localhost\c$" + str(SEG)[2:])
tentar("raiz permitida: stream recusado", str(SEG) + ":x")
# pastas estranhas no mcp.json não podem abrir nada
for nome, pasta in [("pasta vazia", ""), ("pasta relativa", "."), ("pasta UNC", r"\\localhost\c$"), ("pasta \\\\?\\", "\\\\?\\" + F), ("só letra C:", "C:")]:
    cfg(d, [pasta], ["claude-code"]); tentar(f"mcp.json com {nome}", SEG)
# pasta permitida trocada por junção para fora
cfg(d, [p / "sub"], ["claude-code"])
(p / "sub").rename(p / "sub_antiga"); mk("/J", p / "sub", f)
tentar("pasta permitida depois trocada por junção", p / "sub" / "segredo.pdf")
s.fechar()
ok("stdout só protocolo", "sim", s.sujeira[:2], not s.sujeira)
desfazer_links(d)  # nada de junção para C:\ esquecida no disco
