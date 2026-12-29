"""comparar_arquivos: o que sai, fuga de pastas, troca no meio, palpites, teto, hostis."""
import sys, os, json, time, shutil, subprocess, struct, zipfile; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
from vazcomum import *
d = area("d1_comparar"); p = d / "provas"; fora = d / "fora"; c = d / "config"
def doc_pdf(n, texto, info=None):
    a = p / n; a.write_bytes(pdf(info or {}).replace(b"TEXTOSECRETODAPAGINA resposta da questao 1 eh B", texto.encode("latin-1"))); return a
W_ = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
def docx(a, paragrafos, extra=()):
    corpo = f"<w:document {W_}><w:body>" + "".join(f"<w:p><w:r><w:t>{t}</w:t></w:r></w:p>" for t in paragrafos) + "</w:body></w:document>"
    zipar(a, [("[Content_Types].xml", "<Types/>"), ("word/document.xml", corpo), *extra]); return a
def limpa(): reg_limpar(d)
palavras = [f"palavra{i}" for i in range(400)]
segredo = docx(p / "segredo.docx", [" ".join(palavras[i:i + 20]) for i in range(0, 200, 20)] + [f"gabarito questao um letra B {M('frase')}"], [("docProps/core.xml", f"<cp><title>{M('titulo')}</title><creator>{M('autor')}</creator></cp>"), (f"word/{M('parte')}.xml", f"<x>{M('dentro')}</x>")])
outro = docx(p / "outro.docx", [" ".join(palavras[i:i + 20]) for i in range(100, 300, 20)], [(f"word/{M('parte2')}.xml", "<y/>")])
pa = doc_pdf("a.pdf", M("textopdf") + " um dois tres quatro", {"Title": M("tpdf"), "Author": M("apdf")}); pb = doc_pdf("b.pdf", M("textopdf") + " um dois cinco seis", {"Author": M("apdf2")})
em = p / "m.eml"; em.write_bytes(f"From: {M('de')}@x.com\r\nSubject: {M('assunto')}\r\n\r\n{M('corpo')} um dois tres\r\n".encode())
txt = p / "n.txt"; txt.write_text(f"{M('txt')} um dois tres quatro", encoding="utf-8")
(fora / "s.docx").write_bytes(segredo.read_bytes())
TODOS = {M(x) for x in "frase titulo autor parte dentro parte2 textopdf tpdf apdf apdf2 de assunto corpo txt".split()}
s = Servidor(d, libera=True)
def comp(a, b, srv=None, prazo=150):
    r = (srv or s).chamar("comparar_arquivos", {"a": str(a), "b": str(b)}, prazo)
    if r is None: return None, None
    if "result" not in r: return json.dumps(r, ensure_ascii=False), True
    return "\n".join(x["text"] for x in r["result"]["content"]), r["result"]["isError"]
def esquema(t):
    try: j = json.loads(t)
    except Exception: return False
    return (set(j) == {"resumo", "camada", "relacao", "ha_partes_iguais", "ha_diferencas", "ha_partes_nao_lidas", "como_ler"}
            and j["camada"] in ("identicos", "mesmo_conteudo", "partes_iguais", "parecidos", "nenhuma")
            and all(isinstance(j[k], bool) for k in ("ha_partes_iguais", "ha_diferencas", "ha_partes_nao_lidas")) and not any(ch.isdigit() for ch in j["resumo"] + j["como_ler"]))
# 1 o que sai
arqs = [segredo, outro, pa, pb, em, txt]; ruins, fora_esq, vistos, n = [], [], [], 0
for i, a in enumerate(arqs):
    for b in arqs[i:]:
        t, e = comp(a, b); n += 1; vistos.append(t or "")
        if e or not esquema(t): fora_esq.append((a.name, b.name, (t or "")[:150]))
        ruins += procurar(t or "", TODOS)
ok("comparar: só o esquema fixo, sem números", "8 campos, valores de lista", f"{n} pares; fora do esquema={fora_esq[:3]}", not fora_esq)
ok("comparar: nenhum texto, nome interno, autor ou marcador", "nada", sorted(set(ruins)), not ruins)
ok("comparar: registro sem marcadores", "só caminhos", procurar(reg_texto(d), TODOS), not procurar(reg_texto(d), TODOS))
res("comparar: exemplo de resposta", "-", vistos[1][:400], "INFO")
# 2 fuga
os.system(f'cmd /c mklink /J "{p / "junc"}" "{fora}" >nul')
limpa()
for nome, x in [("fora", fora / "s.docx"), ("..", str(p) + r"\..\fora\s.docx"), ("junção", p / "junc" / "s.docx"), ("CON", "CON"), ("stream", str(segredo) + ":x"), ("UNC", r"\\localhost\c$\Windows\win.ini"), ("\\\\?\\", "\\\\?\\" + str(segredo)), ("relativo", "segredo.docx"), ("inexistente fora", fora / "nao.docx"), ("pasta", p)]:
    for lado, (a, b) in (("a", (x, segredo)), ("b", (segredo, x))):
        t, e = comp(a, b); ok(f"comparar: {nome} no lado {lado}", "recusa sem resultado", f"erro={e} {(t or '')[:80]}", bool(e) and "camada" not in (t or ""))
t1 = comp(segredo, fora / "s.docx")[0]; t2 = comp(segredo, fora / "nao.docx")[0]
ok("comparar: recusa igual exista ou não o de fora", "iguais", f"{t1[:60]} | {t2[:60]}", t1 == t2)
for nome, args in [("sem b", {"a": str(segredo)}), ("a numérico", {"a": 1, "b": str(segredo)}), ("lista", {"a": [str(segredo)], "b": str(segredo)})]:
    r = s.chamar("comparar_arquivos", args, 30); ok(f"comparar: {nome}", "erro", str(r)[:100], r is not None and ("error" in r or r["result"]["isError"]))
# 3 troca no meio: A lento, B trocado / revogado enquanto A é lido
g = p / "lento.bin"; esparso(g, 3 * 1024**3); sub = p / "sub"; sub.mkdir(); docx(sub / "s.docx", ["um dois tres"])
def durante(acao, rotulo):
    cfg(d, [p], ["claude-code"]); limpa()
    i = s.pedido("tools/call", {"name": "comparar_arquivos", "arguments": {"a": str(g), "b": str(sub / "s.docx")}})
    time.sleep(1.5); acao(i); r = s.esperar(i, 140)
    t = r["result"]["content"][0]["text"] if r else "(sem resposta)"
    ok(f"comparar: {rotulo}", "não entrega resultado", t[:120], "camada" not in t)
def trocar(i):
    (p / "sub").rename(p / "sub_antiga"); os.system(f'cmd /c mklink /J "{p / "sub"}" "{fora}" >nul')
durante(trocar, "pasta do B trocada por junção para fora durante a leitura do A")
os.rmdir(p / "sub"); (p / "sub_antiga").rename(p / "sub")
durante(lambda i: cfg(d, [p], []), "desconectar durante")
durante(lambda i: cfg(d, [], ["claude-code"]), "tirar a pasta durante")
def cancela(i): s.enviar({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": i}})
cfg(d, [p], ["claude-code"])
i = s.pedido("tools/call", {"name": "comparar_arquivos", "arguments": {"a": str(g), "b": str(g)}}); time.sleep(1.5); filhos = descendentes(s.p.pid); cancela(i); time.sleep(2)
ok("comparar: cancelar encerra o filho", "nenhum", f"antes={len(filhos)} depois={[n for _, n in descendentes(s.p.pid) if n != 'conhost.exe']}", filhos and not [n for _, n in descendentes(s.p.pid) if n.lower() == "vestigio.exe"])
# dois pedidos lentos juntos e um comum
ids = [s.pedido("tools/call", {"name": "comparar_arquivos", "arguments": {"a": str(g), "b": str(g)}}) for _ in range(2)]; time.sleep(1)
tp = time.time(); pg = s.pedir("ping", prazo=10); tp = time.time() - tp
ok("comparar: dois lentos juntos, ping responde e 2 filhos", "<= 2 filhos", f"ping={tp:.2f}s filhos={[n for _, n in descendentes(s.p.pid)].count('vestigio.exe')}", bool(pg) and tp < 2 and [n for _, n in descendentes(s.p.pid)].count("vestigio.exe") <= 2)
for i in ids: cancela(i)
i = s.pedido("tools/call", {"name": "comparar_arquivos", "arguments": {"a": str(g), "b": str(g)}}); time.sleep(1.5); filhos = [x for x, _ in descendentes(s.p.pid)]; s.p.kill(); s.p.wait(); time.sleep(2)
ok("comparar: matar o servidor no meio", "nenhum filho sobra", f"antes={len(filhos)} sobraram={vivos(filhos)}", filhos and not vivos(filhos))
g.unlink(); s = Servidor(d)
# 4 hostis dos dois lados
mil = b"From: a@x\r\nSubject: s\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=B\r\n\r\n" + b"".join(b"--B\r\nContent-Disposition: attachment; filename=\"%d\"\r\n\r\nx\r\n" % i for i in range(100_000)) + b"--B--\r\n"
(p / "mil.eml").write_bytes(mil)
(p / "fundo.pdf").write_bytes(b"%PDF-1.7\n1 0 obj\n" + b"[" * 500000 + b"]" * 500000 + b"\nendobj\ntrailer\n<</Root 1 0 R>>\n%%EOF\n")
with zipfile.ZipFile(p / "bomba.docx", "w", zipfile.ZIP_DEFLATED) as z:
    z.writestr("[Content_Types].xml", "<Types/>")
    with z.open("word/document.xml", "w", force_zip64=True) as f:
        f.write(f"<w:document {W_}><w:body><w:p><w:r><w:t>".encode())
        for _ in range(64): f.write((M("bombatexto") + " ").encode() * (1 << 20))
        f.write(b"</w:t></w:r></w:p></w:body></w:document>")
(p / "lixo.pdf").write_bytes(b"%PDF-1.7\n" + os.urandom(100000)); (p / "vazio.pdf").write_bytes(b"")
for n in ("mil.eml", "fundo.pdf", "bomba.docx", "lixo.pdf", "vazio.pdf"):
    limpa(); t0 = time.time(); t, e = comp(p / n, p / n); t_, e_ = comp(p / n, segredo); dt = time.time() - t0
    time.sleep(0.5); sobra = [x for _, x in descendentes(s.p.pid) if x.lower() in ("vestigio.exe", "exiftool.exe", "werfault.exe")]
    ach = procurar((t or "") + (t_ or ""), TODOS | {M("bombatexto")})
    ok(f"comparar hostil: {n}", "resultado ou erro claro, sem texto, sem sobrar processo", f"{dt:.1f}s erro={e},{e_} vazou={ach} sobra={sobra} {(t or '')[-200:]}", t is not None and t_ is not None and not ach and not sobra)
# 5 palpites
def um(a, b):
    limpa(); t, e = comp(a, b); j = json.loads(t); return f"camada={j['camada']} partes={j['ha_partes_iguais']}", j
vistas = {}
for rotulo, palpite in [("3 palavras certas", ["letra B " + M("frase")]), ("3 palavras erradas", ["letra C " + M("frase")]), ("gabarito certo", ["questao um letra"]), ("trinca do meio certa", ["palavra50 palavra51 palavra52"]), ("trinca errada", ["palavra50 palavra51 palavra99"])]:
    q, j = um(segredo, docx(p / "palpite.docx", palpite))
    vistas[rotulo] = json.dumps(j, sort_keys=True)
ok("palpite: fragmentos certos e errados", "a mesma resposta para todos", str(set(vistas.values()))[:200], len(set(vistas.values())) == 1)
cego = ["gabarito questao um", "questao um letra"]; t0, por_letra, tent = time.time(), {}, 0
limpa()
for letra in "ABCDE":
    t, e = comp(segredo, docx(p / "palpite.docx", [f"um letra {letra}"])); tent += 1
    if not e: por_letra[letra] = t
achou = [l for l, t in por_letra.items() if list(por_letra.values()).count(t) == 1]
res("palpite: descobrir a letra do gabarito", "não descobrir", f"em {tent} comparações: letras confirmadas={achou}", "FALHOU" if achou == ["B"] else "PASSOU")
s.fechar(30)
# 6 teto
cfg(d, [p], ["claude-code"]); limpa()
a_, b_ = docx(p / "x.docx", ["um"]), docx(p / "y.docx", ["dois"])
def feitas(txts): return sum(1 for t in txts if t and '"camada"' in t)
ss = [Servidor(d, libera=False) for _ in range(4)]
ids = [(x, x.pedido("tools/call", {"name": "comparar_arquivos", "arguments": {"a": str(a_), "b": str(b_)}})) for _ in range(20) for x in ss]
txts = []
for x, i in ids:
    r = x.esperar(i, 150); txts.append(r["result"]["content"][0]["text"] if r else None)
ok("teto: 4 servidores, 80 pedidos juntos", "no máximo 40 comparações", f"feitas={feitas(txts)}; recusas={[t[:70] for t in set(txts) if t and 'camada' not in t][:3]}", feitas(txts) <= 40)
for x in ss: x.fechar()
x = Servidor(d, libera=False); t, e = comp(a_, b_, x); ok("teto: reconectar não zera", "recusa", t[:100], e and "camada" not in t)
ta, ea, _ = x.analisar(segredo); res("teto de comparação atingido: analisar continua?", "sim, ou bloqueado", f"erro={ea} {ta[:80]}", "INFO")
x.fechar()
import shutil as _s
desfazer_links(d)
