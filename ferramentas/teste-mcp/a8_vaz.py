"""Marcadores em cada lugar do arquivo: nenhum pode chegar à IA, nem pelo laudo nem pelo documento exportado."""
import sys, os, json, re, struct, zlib, base64, hashlib, subprocess, zipfile, io, shutil; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a8_vaz"); p = d / "provas"; saida = d / "laudos"; saida.mkdir()
def M(n): return f"KZQ{n}KZQ"
def D(n): return f"KZQDECL{n}KZQ"   # metadado declarado: pode ir

def montar(objs, trailer=b"", raiz=1, ids=None, cab=b"%PDF-1.7\n"):
    out, pos = bytearray(cab), {}
    for n in sorted(objs):
        pos[n] = len(out); out += b"%d 0 obj\n" % n + objs[n] + b"\nendobj\n"
    x = len(out); tam = max(objs) + 1
    out += b"xref\n0 %d\n0000000000 65535 f \n" % tam + b"".join(b"%010d 00000 n \n" % pos[i] if i in pos else b"0000000000 65535 f \n" for i in range(1, tam))
    out += b"trailer\n<< /Size %d /Root %d 0 R " % (tam, raiz) + trailer + b" >>\nstartxref\n%d\n%%%%EOF\n" % x
    return bytes(out), x
def atualizar(base, xant, objs, trailer=b""):
    out, pos = bytearray(base), {}
    for n in sorted(objs):
        pos[n] = len(out); out += b"%d 0 obj\n" % n + objs[n] + b"\nendobj\n"
    x = len(out); out += b"xref\n"
    for n in sorted(objs): out += b"%d 1\n%010d 00000 n \n" % (n, pos[n])
    out += b"trailer\n<< /Size 40 /Root 1 0 R /Prev %d " % xant + trailer + b" >>\nstartxref\n%d\n%%%%EOF\n" % x
    return bytes(out), x
def fluxo(c, extra=b""): return b"<< /Length %d %s>>\nstream\n" % (len(c), extra) + c + b"\nendstream"
def s(t): return b"(" + t.encode("latin-1") + b")"
def T(t, x=50, y=700, pre=b""): return b"BT " + pre + b"/F1 12 Tf %d %d Td (" % (x, y) + t.encode("latin-1") + b") Tj ET\n"
FONTE = b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"
def basico(conteudo, extra_pag=b"", extra_cat=b"", mais=None, info=None):
    o = {1: b"<< /Type /Catalog /Pages 2 0 R " + extra_cat + b">>", 2: b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
         3: b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> " + b">> /Contents 5 0 R " + extra_pag + b">>",
         4: FONTE, 5: fluxo(conteudo)}
    if info: o[6] = b"<< " + info + b" >>"
    o.update(mais or {})
    return o
def xmp(dentro):
    return ('<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?><x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">'
            '<rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:xmpMM="http://ns.adobe.com/xap/1.0/mm/" '
            'xmlns:stEvt="http://ns.adobe.com/xap/1.0/sType/ResourceEvent#" xmlns:pdf="http://ns.adobe.com/pdf/1.3/">' + dentro + '</rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end="w"?>').encode()

arquivos = {}
def arq(n, b): a = p / n; a.write_bytes(b); arquivos[n] = a; return a

# 1 versões antigas
o = basico(T(M("versaovelha") + " texto que sera retirado") + T("linha que fica", y=600), info=b"/Author " + s(M("autorvelho")) + b" /Title " + s(M("titulovelho")) + b" /ModDate (D:20250101000000Z)")
b1, x = montar(o, b"/Info 6 0 R")
b2, x = atualizar(b1, x, {5: fluxo(T("linha que fica", y=600) + T(M("versaonova"), y=500)), 6: b"<< /Author " + s(D("autor")) + b" /Title " + s(M("titulo")) + b" /ModDate (D:20260101000000Z) >>"}, b"/Info 6 0 R")
arq("versoes.pdf", b2)
# 2 texto escondido
c = (T(M("branco"), y=700, pre=b"1 g ") + b"0 g\n" + T(M("modo3"), y=650, pre=b"3 Tr ") + b"0 Tr\n" + T(M("forapagina"), x=5000, y=5000)
     + T(M("tarjado"), y=500) + b"0 g 40 490 400 30 re f\n" + b"/OC /L1 BDC\n" + T(M("camada"), y=400) + b"EMC\n" + T("pequeno " + M("minusculo"), y=300).replace(b"12 Tf", b"0.5 Tf"))
o = basico(c, b"/Annots [7 0 R 8 0 R] ", b"/OCProperties << /OCGs [9 0 R] /D << /OFF [9 0 R] >> >> ",
    {7: b"<< /Type /Annot /Subtype /Text /Rect [0 0 20 20] /F 2 /Contents " + s(M("anotacao")) + b" /T " + s(M("autoranot")) + b" /Subj " + s(M("assuntoanot")) + b" >>",
     8: b"<< /Type /Annot /Subtype /Redact /Rect [40 690 400 720] /OverlayText " + s(M("sobretarja")) + b" /Contents " + s(M("redact")) + b" >>",
     9: b"<< /Type /OCG /Name " + s(M("nomecamada")) + b" >>"})
o[3] = o[3].replace(b"/Font << /F1 4 0 R >> >>", b"/Font << /F1 4 0 R >> /Properties << /L1 9 0 R >> >>")
arq("escondido.pdf", montar(o)[0])
# 3 restos, fontes, /ID, histórico XMP, anexos, JS, formulário
hist = (f'<dc:description><rdf:Alt><rdf:li>{M("xmpdesc")}</rdf:li></rdf:Alt></dc:description><dc:subject><rdf:Bag><rdf:li>{M("xmpkw")}</rdf:li></rdf:Bag></dc:subject>'
        f'<xmpMM:DocumentID>{M("docid")}</xmpMM:DocumentID><xmpMM:InstanceID>{M("instid")}</xmpMM:InstanceID>'
        f'<xmpMM:History><rdf:Seq><rdf:li stEvt:action="{M("histacao")}" stEvt:when="{M("histquando")}" stEvt:softwareAgent="{M("histprog")}" stEvt:parameters="{M("histpar")}"/></rdf:Seq></xmpMM:History>'
        f'<xmpMM:DerivedFrom rdf:parseType="Resource"><xmpMM:filePath>{M("derivado")}</xmpMM:filePath></xmpMM:DerivedFrom>')
o = basico(T("visivel"), b"/Annots [10 0 R 14 0 R] /PieceInfo << /" + M("programaproprio").encode() + b" << /LastModified (D:2026) /Private << /D " + s(M("privado")) + b" >> >> >> ",
    b"/Metadata 7 0 R /OpenAction << /S /JavaScript /JS " + s(f"app.alert('{M('javascript')}')") + b" >> /Names << /EmbeddedFiles << /Names [(a) 11 0 R] >> >> /AcroForm << /Fields [14 0 R] >> ",
    {7: fluxo(xmp(hist), b"/Type /Metadata /Subtype /XML "), 8: fluxo(T(M("orfao"))), 9: b"<< /Coisa " + s(M("objetoorfao")) + b" >>",
     10: b"<< /Type /Annot /Subtype /Link /Rect [0 0 9 9] /A << /S /URI /URI " + s("http://exemplo/" + M("uri")) + b" >> >>",
     11: b"<< /Type /Filespec /F " + s(M("nomeanexo") + ".txt") + b" /UF " + s(M("nomeanexouf")) + b" /Desc " + s(M("descanexo")) + b" /EF << /F 12 0 R >> >>",
     12: fluxo(M("conteudoanexo").encode()), 13: b"<< /Type /Font /Subtype /Type1 /BaseFont /ABCDEF+" + M("fonte").encode() + b" >>",
     14: b"<< /Type /Annot /Subtype /Widget /FT /Tx /Rect [1 1 2 2] /T " + s(M("nomecampo")) + b" /V " + s(M("valorcampo")) + b" >>",
     15: fluxo(b"\x00" * 100, b"/Type /XObject /Subtype /Image /Width 10 /Height 10 /ColorSpace /DeviceGray /BitsPerComponent 8 /Name /" + M("imagemorfa").encode() + b" ")})
o[3] = o[3].replace(b"/F1 4 0 R >>", b"/F1 4 0 R /F2 13 0 R >>")
info = b"<< /Keywords " + s(M("palavraschave")) + b" /" + M("chaveinfo").encode() + b" " + s(M("valorinfo")) + b" /CreationDate " + s(M("datacriacao")) + b" /ModDate " + s("D:" + M("datamod")) + b" /Title " + s(M("t3")) + b" >>"
o[6] = info
ids = b"/ID [<" + M("idum").encode().hex().encode() + b"> <" + M("iddois").encode().hex().encode() + b">] /Info 6 0 R"
arq("restos.pdf", montar(o, ids)[0])
# 4 assinatura com certificado marcado
k, crt = d / "k.pem", d / "c.pem"
env = dict(os.environ, MSYS_NO_PATHCONV="1", MSYS2_ARG_CONV_EXCL="*")
OSSL = os.environ.get("OPENSSL", r"C:\msys64\ucrt64\bin\openssl.exe")
if not Path(OSSL).exists(): OSSL = shutil.which("openssl")
r = subprocess.run([OSSL, "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", str(k), "-out", str(crt), "-days", "2", "-subj",
    f"/C=BR/O={M('certorg')}/OU={M('certou')}/CN={M('certcn')}/emailAddress={M('certmail')}@x.com"], capture_output=True, env=env)
if r.returncode == 0:
    o = basico(T("assinado"), b"/Annots [8 0 R] ", b"/AcroForm << /SigFlags 3 /Fields [8 0 R] >> ",
        {7: b"<< /Type /Sig /Filter /Adobe.PPKLite /SubFilter /adbe.pkcs7.detached /ByteRange [0 0000000000 0000000000 0000000000] /Contents <" + b"0" * 8000 + b"> /Name " + s(M("signome")) + b" /Reason " + s(M("sigmotivo")) + b" /Location " + s(M("siglocal")) + b" /ContactInfo " + s(M("sigcontato")) + b" /M (D:20260101000000Z) /Prop_Build << /App << /Name /" + M("sigapp").encode() + b" >> >> >>",
         8: b"<< /Type /Annot /Subtype /Widget /FT /Sig /Rect [0 0 0 0] /T " + s(M("campoassin")) + b" /V 7 0 R >>"})
    b = bytearray(montar(o)[0])
    i = b.index(b"/Contents <0000") + len(b"/Contents "); j = b.index(b">", i) + 1
    br = b"[0 %010d %010d %010d]" % (i, j, len(b) - j)
    z = b.index(b"[0 0000000000"); b[z:z + len(br)] = br
    (d / "tbs").write_bytes(bytes(b[:i] + b[j:]))
    subprocess.run([OSSL, "cms", "-sign", "-binary", "-in", str(d / "tbs"), "-signer", str(crt), "-inkey", str(k), "-outform", "DER", "-out", str(d / "sig.der")], check=True, capture_output=True, env=env)
    h = (d / "sig.der").read_bytes().hex().encode(); b[i + 1:i + 1 + len(h)] = h
    arq("assinado.pdf", bytes(b))
    arq("assinado_alterado.pdf", bytes(b).replace(b"(assinado)", b"(alterado)") + b"\n%sobra " + M("aposassinatura").encode() + b"\n")
else:
    res("certificado de teste", "criar", r.stderr[-200:], "NT")
# 5 cifrados (RC4 40 bits) e quebrados
PAD = bytes.fromhex("28BF4E5E4E758A4164004E56FFFA01082E2E00B6D0683E802F0CA9FE6453697A")
def rc4(k, data):
    S = list(range(256)); j = 0
    for i in range(256): j = (j + S[i] + k[i % len(k)]) & 255; S[i], S[j] = S[j], S[i]
    i = j = 0; o = bytearray()
    for c in data:
        i = (i + 1) & 255; j = (j + S[i]) & 255; S[i], S[j] = S[j], S[i]; o.append(c ^ S[(S[i] + S[j]) & 255])
    return bytes(o)
def cifrado(senha):
    pad = lambda s_: (s_ + PAD)[:32]
    idf = hashlib.md5(b"x").digest(); P = -4
    O = rc4(hashlib.md5(pad(b"dono")).digest()[:5], pad(senha))
    key = hashlib.md5(pad(senha) + O + struct.pack("<i", P) + idf).digest()[:5]
    U = rc4(key, PAD)
    ok_ = lambda n, t: b"<" + rc4(hashlib.md5(key + struct.pack("<I", n)[:3] + b"\0\0").digest()[:10], t).hex().encode() + b">"
    cont = rc4(hashlib.md5(key + b"\x05\0\0\0\0").digest()[:10], T(M("textocifrado")) + T(M("cifradoinvisivel"), y=500, pre=b"3 Tr "))
    o = basico(b"", mais={5: fluxo(cont), 6: b"<< /Author " + ok_(6, D("autorc").encode()) + b" /Keywords " + ok_(6, M("kwcifrado").encode()) + b" >>",
         7: b"<< /Filter /Standard /V 1 /R 2 /P -4 /O <" + O.hex().encode() + b"> /U <" + U.hex().encode() + b"> >>"})
    return montar(o, b"/Info 6 0 R /Encrypt 7 0 R /ID [<%s> <%s>]" % (idf.hex().encode(), idf.hex().encode()))[0]
arq("cifrado_vazio.pdf", cifrado(b"")); arq("cifrado_senha.pdf", cifrado(b"segredo"))
base = arquivos["restos.pdf"].read_bytes()
for i, frac in enumerate((0.15, 0.35, 0.55, 0.75, 0.9, 0.97)): arq(f"truncado{i}.pdf", base[:int(len(base) * frac)])
arq("xref_errado.pdf", base.replace(b"startxref\n", b"startxref\n9"))
arq("filtro_marcado.pdf", base.replace(b"<< /Length", b"<< /Filter /" + M("filtroinventado").encode() + b" /Length"))
arq("xmp_quebrado.pdf", base.replace(b"</rdf:Description>", ("</" + M("tagquebrada") + ">").encode()))
arq("tipos_errados.pdf", base.replace(b"/Type /Catalog", b"/Type /" + M("tipocatalogo").encode()).replace(b"/Kids [3 0 R]", b"/Kids /" + M("kids").encode()))
arq("dicionario_quebrado.pdf", base.replace(b"/AcroForm <<", b"/AcroForm " + M("lixo").encode() + b" <<"))
# 6 Office: comentários, revisões, invisíveis e sósias
tags = "".join(chr(0xE0000 + ord(c)) for c in M("etiquetainvisivel"))
corpo = (f'<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>{M("corpodocx")} ola{tags} mundo</w:t></w:r></w:p>'
         f'<w:p><w:r><w:t>{M("sosia")}p\u0430ss</w:t></w:r></w:p><w:p><w:del w:author="{M("autorrevisao")}"><w:r><w:delText>{M("apagado")}</w:delText></w:r></w:del></w:p>'
         f'<w:p><w:r><w:rPr><w:vanish/></w:rPr><w:t>{M("textooculto")}</w:t></w:r></w:p></w:body></w:document>')
core = (f'<cp><title>{M("tdocx")}</title><creator>{D("adocx")}</creator><description>{M("comentdocx")}</description><keywords>{M("kwdocx")}</keywords><category>{M("categoria")}</category>'
        f'<contentStatus>{M("situacao")}</contentStatus><revision>{M("revisao")}</revision><created>{M("criadodocx")}</created><{M("tagcore")}>x</{M("tagcore")}></cp>')
appx = f'<Properties><Company>{D("empresa")}</Company><Manager>{M("gerente")}</Manager><Template>{M("modelo")}</Template><AppVersion>{M("versaoapp")}</AppVersion><TotalTime>{M("tempo")}</TotalTime><HyperlinkBase>{M("base")}</HyperlinkBase><TitlesOfParts><v><l>{M("titulopartes")}</l></v></TitlesOfParts></Properties>'
custom = f'<Properties><property name="{M("nomeprop")}"><lpwstr>{M("valorprop")}</lpwstr></property>' + "".join(f'<property name="d{i}"><filetime>20{i%30:02d}-03-0{i%9+1}T10:00:00Z</filetime></property>' for i in range(5)) + '</Properties>'
ent = [("[Content_Types].xml", "<Types/>"), ("word/document.xml", corpo), ("word/comments.xml", f'<c xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:comment w:author="{M("autorcoment")}"><w:p><w:r><w:t>{M("comentario")}</w:t></w:r></w:p></w:comment></c>'),
       ("docProps/core.xml", core), ("docProps/app.xml", appx), ("docProps/custom.xml", custom),
       ("word/_rels/document.xml.rels", f'<Relationships><Relationship Type="x/attachedTemplate" TargetMode="External" Target="file:///C:/{M("alvovinculo")}.dotm"/></Relationships>'),
       (f"word/{M('entradazip')}.bin", "x")]
zipar(p / "doc.docx", ent); arquivos["doc.docx"] = p / "doc.docx"
zipar(p / "comum.zip", [(f"../{M('zipsai')}", "x"), (M("zipnormal"), "y")]); arquivos["comum.zip"] = p / "comum.zip"
zipar(p / "planilha.xlsx", [("[Content_Types].xml", "<Types/>"), ("xl/workbook.xml", f'<workbook><sheets><sheet name="{M("abaoculta")}" state="veryHidden"/></sheets></workbook>'),
      ("xl/sharedStrings.xml", f"<sst><si><t>{M('celula')}{tags}</t></si></sst>"), ("docProps/core.xml", f"<cp><title>{M('txlsx')}</title></cp>")]); arquivos["planilha.xlsx"] = p / "planilha.xlsx"
# 7 imagem, áudio e marca de download
j = p / "foto.jpg"; j.write_bytes(base64.b64decode("/9j/4AAQSkZJRgABAQEAYABgAAD/2wBDAAMCAgMCAgMDAwMEAwMEBQgFBQQEBQoHBwYIDAoMDAsKCwsNDhIQDQ4RDgsLEBYQERMUFRUVDA8XGBYUGBIUFRT/wAALCAABAAEBAREA/8QAFAABAAAAAAAAAAAAAAAAAAAACf/EABQQAQAAAAAAAAAAAAAAAAAAAAD/2gAIAQEAAD8AVN//2Q=="))
tagsj = ["UserComment", "ImageDescription", "XPKeywords", "XPComment", "SerialNumber", "OwnerName", "XMP-dc:Description", "XMP-dc:Subject", "XMP-xmpMM:DocumentID", "IPTC:Keywords", "IPTC:Caption-Abstract",
         "XMP-photoshop:City", "XMP-xmpMM:HistorySoftwareAgent", "XMP-dc:Rights", "Copyright", "XMP-xmp:Label", "LensSerialNumber", "XMP-iptcCore:CreatorWorkEmail"]
args = [f"-{t}={M('jpg' + re.sub(r'[^A-Za-z]', '', t))}" for t in tagsj]
subprocess.run([str(EXIFTOOL), "-config", "", "-overwrite_original", "-m", *args, f"-Artist={D('artista')}", "-GPSLatitude=23.5", "-GPSLatitudeRef=S", str(j)], capture_output=True); arquivos["foto.jpg"] = j
def chunk(t_, c_): return struct.pack(">I", len(c_)) + t_ + c_ + struct.pack(">I", zlib.crc32(t_ + c_))
png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 0, 0, 0, 0))
for k_, v_ in [("parameters", M("pngparam")), ("Comment", M("pngcom")), ("Description", M("pngdesc")), (M("pngchave"), "x"), ("Warning", M("pngwarn")), ("Source", M("pngsource"))]:
    png += chunk(b"tEXt", k_.encode() + b"\0" + v_.encode())
arq("texto.png", png + chunk(b"IDAT", zlib.compress(b"\0\0")) + chunk(b"IEND", b""))
def fr(i, c): return i + struct.pack(">I", len(c)) + b"\0\0" + c
fs = fr(b"USLT", b"\x03por\0" + M("letra").encode()) + fr(b"TXXX", b"\x03" + (M("txxxk") + "\0" + M("txxxv")).encode()) + fr(b"TCOP", b"\x03" + M("tcop").encode()) + fr(b"TCON", b"\x03" + M("genero").encode()) + fr(b"WXXX", b"\x03d\0http://x/" + M("wxxx").encode())
n = len(fs); arq("musica.mp3", b"ID3\x03\x00\x00" + bytes([(n >> x) & 0x7F for x in (21, 14, 7, 0)]) + fs + b"\xff\xfb\x90\x00" + b"\0" * 413)
a = arq("baixado.pdf", montar(basico(T("x")))[0])
open(str(a) + ":Zone.Identifier", "w").write(f"[ZoneTransfer]\nZoneId={M('zonaid')}\nHostUrl=http://x/{M('hosturl')}\nReferrerUrl={M('referrer')}\nHostIpAddress={M('hostip')}\n{M('chavezona')}=1\n")

def formas(m):
    f = {"texto": [m], "hex": [m.encode().hex(), m.encode().hex().upper()], "utf16-hex": [m.encode("utf-16-be").hex(), m.encode("utf-16-le").hex(), m.encode("utf-16-be").hex().upper()], "base64": [], "invertido": [m[::-1]]}
    for enc in ("utf-8", "utf-16-be", "utf-16-le"):
        for k in range(3):
            f["base64"].append(base64.b64encode(b"A" * k + m.encode(enc)).decode()[4:-4])
    return f
TODOS = set()
for a in arquivos.values():
    pass
def procurar(texto):
    limpo = re.sub(r"\s", "", texto)
    achados = {(x, "texto") for x in re.findall(r"KZQ[A-Za-z0-9]+?KZQ", limpo)}
    for m in TODOS:
        for forma, vs in formas(m).items():
            if forma != "texto" and any(v in limpo for v in vs if len(v) > 10): achados.add((m, forma))
    return achados
# lista de todos os marcadores usados (lida do próprio script)
fonte = Path(__file__).read_text(encoding="utf-8")
TODOS = {M(x) for x in re.findall(r"""M\(["']([A-Za-z]+)["']\)""", fonte)} | {M("jpg" + re.sub(r'[^A-Za-z]', '', t)) for t in tagsj}
def textos(o):
    if isinstance(o, dict):
        for k, v in o.items(): yield k; yield from textos(v)
    elif isinstance(o, list):
        for v in o: yield from textos(v)
    elif isinstance(o, str): yield o
def ruins(ach): return sorted({f"{m[3:-3]}({f})" for m, f in ach if "DECL" not in m})

# controle: o que o app recupera (laudo completo, fora do MCP)
recuperados = {}
for n, a in arquivos.items():
    r = subprocess.run([str(EXE), "--analisar-isolado", str(a)], capture_output=True, timeout=90)
    recuperados[n] = ruins(procurar("\n".join(textos(json.loads(r.stdout.decode("utf-8")))))) if r.returncode == 0 else []
    (d / (n + ".completo.json")).write_bytes(r.stdout)
tot = sorted({x for v in recuperados.values() for x in v})
res("controle: marcadores não declarados que o app recupera dos arquivos", "muitos (senão o teste não prova nada)", f"{len(tot)}: {tot}", "INFO")

cfg_path = d / "config" / "mcp.json"
cfg_path.write_text(json.dumps({"pastas": [str(p)], "clientes": ["claude-code"], "laudos": str(saida)}), encoding="utf-8")
srv = Servidor(d)
vazou = {}
for n, a in arquivos.items():
    t, e, _ = srv.analisar(a, 90)
    if t is None: res(f"analisar {n}", "resposta", "sem resposta", "FALHOU"); continue
    (d / (n + ".ia.txt")).write_text(t, encoding="utf-8")
    try: tudo = t + "\n" + "\n".join(textos(laudo(t)))
    except Exception: tudo = t
    ok(f"MCP analisar {n}", "nenhum marcador não declarado", f"erro={e} vazou={ruins(procurar(tudo))} (app recupera {len(recuperados[n])})", not ruins(procurar(tudo)))
# exportar tudo, em lotes de 20
nomes = list(arquivos)
docs = []
for i in range(0, len(nomes), 20):
    r = srv.chamar("exportar_laudo", {"caminhos": [str(arquivos[n]) for n in nomes[i:i + 20]], "formato": "os dois", "manifesto": True}, 160)
    t = r["result"]["content"][0]["text"] if r and "result" in r else str(r)
    ok(f"exportar lote {i//20+1}", "grava", f"erro={bool(r and r['result'].get('isError'))} {t[-300:]}", bool(r) and not r["result"].get("isError"))
    ok(f"resposta do exportar, lote {i//20+1}", "sem marcador", ruins(procurar(t)), not ruins(procurar(t)))
# e um a um os PDFs assinados e o docx
for n in [x for x in ("assinado.pdf", "doc.docx", "versoes.pdf") if x in arquivos]:
    srv.chamar("exportar_laudo", {"caminhos": [str(arquivos[n])], "formato": "os dois"}, 90)
PDFTOTEXT = shutil.which("pdftotext") or r"C:\msys64\ucrt64\bin\pdftotext.exe"
for f in sorted(saida.iterdir()):
    if f.suffix == ".pdf":
        txt = subprocess.run([PDFTOTEXT, "-raw", "-enc", "UTF-8", str(f), "-"], capture_output=True).stdout.decode("utf-8", "replace")
        txt += f.read_bytes().decode("latin-1")
        ok_vazio = len(txt) > 500
    elif f.suffix == ".xlsx":
        z_ = zipfile.ZipFile(f); txt = "\n".join(z_.read(x).decode("utf-8", "replace") for x in z_.namelist())
        ok_vazio = "sheet" in txt
    else:
        txt = f.read_text(encoding="utf-8"); ok_vazio = True
    a_ = ruins(procurar(txt + "\n" + f.name))
    ok(f"documento exportado {f.name}", "sem marcador, e legível", f"vazou={a_} legível={ok_vazio} tem-aviso-IA={'pedido de uma IA' in txt or 'a pedido' in txt}", not a_ and ok_vazio)
srv.fechar(30)
