import sys, os, json; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a2_teto"); p = d / "provas"
s = Servidor(d)
def medir(n, a):
    t, e, _ = s.analisar(a, 90)
    l = laudo(t)
    hashes = [x["campo"] for sec in l.get("secoes", []) for x in sec["dados"] if x["campo"] in ("SHA-256", "BLAKE3")]
    res(f"D3: {n}", "<= 24 mil bytes, com hashes e contagens", f"{len(t.encode())} bytes; hashes={hashes}; alertas={len(l.get('alertas', []))} falhas={len(l.get('falhas', []))} cortes={l.get('cortes')} erro={l.get('erro')}",
        "PASSOU" if len(t.encode()) <= 24000 and len(hashes) == 2 else "FALHOU")
a = p / "zona500.pdf"; a.write_bytes(pdf({}))
open(str(a) + ":Zone.Identifier", "w").write("[ZoneTransfer]\n" + "ZoneId=3\n" * 600)
medir("Zone.Identifier com 600 linhas", a)
inv = "\U000E0041" * 120
zipar(p / "falhas.docx", [("[Content_Types].xml", "<Types/>"), ("word/document.xml", "<d/>")] + [(f"word/_rels/{i}{inv}.rels", "<a>") for i in range(300)]
      + [("docProps/core.xml", "<cp>" + "".join(f"<{t}>{inv*16}</{t}>" for t in ["title","subject","creator","lastModifiedBy","keywords","category","contentStatus"]) + "</cp>")])
medir("DOCX com 300 falhas e textos invisíveis", p / "falhas.docx")
zipar(p / "grande.docx", [("[Content_Types].xml", "<Types/>"), ("word/document.xml", "<d/>"), ("docProps/custom.xml", "<P>" + "".join(f'<property name="{i}{"n"*190}"><v>{"x"*1900}</v></property>' for i in range(600)) + "</P>"),
      ("word/_rels/a.rels", "<R>" + "".join(f'<Relationship TargetMode="External" Type="t" Target="{i}{"y"*1900}"/>' for i in range(600)) + "</R>")])
medir("DOCX com 600 propriedades e 600 vínculos", p / "grande.docx")
s.fechar()
