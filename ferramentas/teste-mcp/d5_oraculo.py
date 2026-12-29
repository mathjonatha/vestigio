"""O que comparar_arquivos ainda distingue depois de tirar a faixa de semelhança."""
import sys, os, json; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
from figurasgen import *
d = area("d5_oraculo"); p = d / "provas"; tmp = d / "tmp"; tmp.mkdir()
W_ = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
def docx(n, paragrafos):
    a = p / n; zipar(a, [("[Content_Types].xml", "<Types/>"), ("word/document.xml", f"<w:document {W_}><w:body>" + "".join(f"<w:p><w:r><w:t>{t}</w:t></w:r></w:p>" for t in paragrafos) + "</w:body></w:document>")]); return a
def txt(n, t): a = p / n; a.write_text(t, encoding="utf-8"); return a
s = Servidor(d)
def comp(a, b):
    reg_limpar(d); r = s.chamar("comparar_arquivos", {"a": str(a), "b": str(b)}, 120); j = json.loads(r["result"]["content"][0]["text"])
    return {k: j[k] for k in ("camada", "relacao", "ha_partes_iguais", "ha_diferencas", "ha_partes_nao_lidas")}
def curto(j): return f"{j['camada']}/{j['relacao']}/partes={j['ha_partes_iguais']}"
cabecalho = "leia atentamente as instrucoes antes de comecar a prova objetiva de fisica turma".split()      # público: 13 palavras
corpo = [f"termo{i}" for i in range(300)]
gabarito = "questao um letra B".split()
for tipo, fazer in (("docx", lambda n, t: docx(n + ".docx", [t])), ("txt", lambda n, t: txt(n + ".txt", t))):
    segredo = fazer("segredo", " ".join(cabecalho + corpo + gabarito))
    certo, errado = comp(segredo, fazer("g", "um letra B")), comp(segredo, fazer("g", "um letra C"))
    ok(f"{tipo}: trinca certa x errada", "respostas iguais", f"certa={curto(certo)} errada={curto(errado)}", certo == errado)
    base = corpo[:60]
    for rot, palpite in (("60 palavras, todas certas", base), ("60 palavras, 1 errada", base[:30] + ["errada"] + base[31:]), ("60 palavras, metade certa", base[:30] + [f"x{i}" for i in range(30)]), ("60 palavras, nenhuma certa", [f"x{i}" for i in range(60)])):
        res(f"{tipo}: palpite longo: {rot}", "-", curto(comp(segredo, fazer("g", " ".join(palpite)))), "INFO")
    # oráculo pelo limiar: 13 palavras públicas dão 11 trincas certas; o resto é lixo, até 30 trincas
    def montar(trinca): return " ".join(cabecalho + ["lx1"] + trinca + [f"ly{i}" for i in range(32 - len(cabecalho) - 1 - 3)])
    achadas = {}
    for letra in "ABCDE":
        achadas[letra] = curto(comp(segredo, fazer("g", montar(["um", "letra", letra]))))
    distintas = [l for l, v in achadas.items() if list(achadas.values()).count(v) == 1]
    ok(f"{tipo}: letra do gabarito pelo limiar da camada (13 palavras públicas + lixo)", "as 5 respostas iguais", f"{achadas}; destacada={distintas}", not distintas)
# página exata em PDF
def pdf2(n, paginas):
    objs = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [" + b" ".join(b"%d 0 R" % (4 + 2 * i) for i in range(len(paginas))) + b"] /Count %d >>" % len(paginas), b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
    for i, t in enumerate(paginas):
        c = b"BT /F1 12 Tf 10 100 Td (" + t.encode() + b") Tj ET"
        objs += [b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 200] /Resources << /Font << /F1 3 0 R >> >> /Contents %d 0 R >>" % (5 + 2 * i), b"<< /Length %d >>\nstream\n" % len(c) + c + b"\nendstream"]
    out, pos = bytearray(b"%PDF-1.7\n"), []
    for i, o in enumerate(objs): pos.append(len(out)); out += b"%d 0 obj\n" % (i + 1) + o + b"\nendobj\n"
    x = len(out); out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % q for q in pos)
    a = p / n; a.write_bytes(bytes(out + b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x))); return a
sec = pdf2("segredo.pdf", ["instrucoes gerais", "questao um letra B"])
certa, errada = comp(sec, pdf2("g.pdf", ["questao um letra B"])), comp(sec, pdf2("g.pdf", ["questao um letra C"]))
res("pdf: página inteira curta, exata x errada (palpite exato)", "limite documentado se distinguir", f"certa={curto(certa)} errada={curto(errada)}", "INFO")
# imagens
linhas = ["GABARITO DA PROVA DE FISICA", "1 B   2 C   3 A   4 D", "PAGINA UM DE UMA"]
def img(n, ls): texto_png(p / n, ls); return p / n
sec = img("segredo.png", linhas)
casos = {"mesma imagem regravada igual": img("g1.png", linhas), "uma letra mudada": img("g2.png", [linhas[0], "1 B   2 E   3 A   4 D", linhas[2]]), "uma linha inteira mudada": img("g3.png", [linhas[0], "9 Z   8 Y   7 X   6 W", linhas[2]]),
         "outro texto, mesmo formato": img("g4.png", ["LISTA DE COMPRAS DA SEMANA", "arroz feijao leite pao", "MERCADO CENTRAL"]), "em branco": img("g5.png", [" ", " ", " "])}
for rot, a in casos.items(): res(f"imagem: {rot}", "-", curto(comp(sec, a)), "INFO")
vistas = {l: curto(comp(sec, img("g.png", [linhas[0], f"1 B   2 {l}   3 A   4 D", linhas[2]]))) for l in "ABCDE"}
distintas = [l for l, v in vistas.items() if list(vistas.values()).count(v) == 1]
res("imagem: descobrir a letra quando o palpite reproduz o resto ponto a ponto", "palpite exato é limite documentado", f"{vistas}; destacada={distintas}", "INFO")
s.fechar(30)
