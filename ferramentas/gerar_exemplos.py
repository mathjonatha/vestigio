import os,sys,zipfile,io,base64,struct
from PIL import Image,ImageDraw,ImageFilter,ImageFont
d=sys.argv[1]+'/'
F='C:/Windows/Fonts/segoeui.ttf'
def pdfs(objs,info=None):
    s=b"%PDF-1.5\n";of={}
    for n,x in objs.items(): of[n]=len(s); s+=b"%d 0 obj\n"%n+x+b"\nendobj\n"
    p=len(s);m=max(objs)+1
    s+=b"xref\n0 %d\n0000000000 65535 f \n"%m+b"".join(b"%010d 00000 n \n"%of[i] for i in range(1,m))
    s+=b"trailer<</Size %d/Root 1 0 R%s>>\nstartxref\n%d\n%%%%EOF\n"%(m,b"/Info 6 0 R" if info else b"",p); return s,p
t=lambda x,y,s,z=12:("BT /F1 %d Tf %d %d Td (%s) Tj ET\n"%(z,x,y,s)).encode('cp1252')
def base(c,info=None):
    o={1:b"<</Type/Catalog/Pages 2 0 R>>",2:b"<</Type/Pages/Kids[3 0 R]/Count 1>>",3:b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>",4:b"<</Length %d>>stream\n"%len(c)+c+b"\nendstream",5:b"<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>"}
    if info: o[6]=info
    return o
# 1 texto sob tarja, branco, fora da pagina
c=b"0 g\n"+t(60,780,"Proposta comercial",20)+t(60,740,"Cliente: Oficina Horizonte")+t(60,718,"Servi\xe7o: reforma do telhado do galp\xe3o".encode('latin1').decode('latin1'))+t(60,696,"Prazo: 30 dias")+t(60,660,"Custo real do material: 3.150 reais")+b"0 g 55 654 240 18 re f\n"+t(60,630,"Valor da proposta: 9.800 reais")+b"1 g\n"+t(60,600,"Rascunho de Ana, n\xe3o enviar ao cliente".encode('latin1').decode('latin1'))+b"0 g\n"+t(60,900,"vers\xe3o interna 3".encode('latin1').decode('latin1'))
open(d+'proposta-com-tarja.pdf','wb').write(pdfs(base(c))[0])
# 2 versao antiga dentro
i1=b"<</Title(Contrato de aluguel)/Author(Ana Lima)/Producer(Editor de exemplo)/CreationDate(D:20261103100000-03'00')>>"
c1=b"0 g\n"+t(60,780,"Contrato de aluguel",20)+t(60,740,"Im\xf3vel: sala 12, Edif\xedcio Aurora".encode('latin1').decode('latin1'))+t(60,718,"Valor mensal: 1.200 reais")+t(60,696,"Multa por atraso: 2 por cento")
s,p0=pdfs(base(c1,i1),True)
c2=b"0 g\n"+t(60,780,"Contrato de aluguel",20)+t(60,740,"Im\xf3vel: sala 12, Edif\xedcio Aurora".encode('latin1').decode('latin1'))+t(60,718,"Valor mensal: 1.900 reais")+t(60,696,"Multa por atraso: 10 por cento")
i2=b"<</Title(Contrato de aluguel)/Author(Bruno Reis)/Producer(Editor de exemplo)/CreationDate(D:20261103100000-03'00')/ModDate(D:20261118173000-03'00')>>"
a=len(s); s+=b"4 0 obj\n<</Length %d>>stream\n"%len(c2)+c2+b"\nendstream\nendobj\n"; b=len(s); s+=b"6 0 obj\n"+i2+b"\nendobj\n"; x=len(s)
s+=b"xref\n4 1\n%010d 00000 n \n6 1\n%010d 00000 n \ntrailer<</Size 7/Root 1 0 R/Info 6 0 R/Prev %d>>\nstartxref\n%d\n%%%%EOF\n"%(a,b,p0,x)
open(d+'contrato-alterado.pdf','wb').write(s)
# 3 e 4 relatorios
W='xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
def docx(nome,corpo,autor,ed,data,com=None,img=None):
    z=zipfile.ZipFile(d+nome,'w',zipfile.ZIP_DEFLATED)
    ov='<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>'
    rels='<Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/><Relationship Id="r2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>'
    if com: ov+='<Override PartName="/word/comments.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml"/>'
    z.writestr('[Content_Types].xml',f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>{ov}</Types>')
    z.writestr('_rels/.rels',f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>')
    z.writestr('word/document.xml',f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document {W}><w:body>{corpo}</w:body></w:document>')
    if com:
        z.writestr('word/_rels/document.xml.rels','<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="c1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="comments.xml"/></Relationships>')
        z.writestr('word/comments.xml',f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:comments {W}>{com}</w:comments>')
    z.writestr('docProps/core.xml',f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:creator>{autor}</dc:creator><cp:lastModifiedBy>{ed}</cp:lastModifiedBy><dcterms:created xsi:type="dcterms:W3CDTF">2026-11-03T09:00:00Z</dcterms:created><dcterms:modified xsi:type="dcterms:W3CDTF">{data}</dcterms:modified></cp:coreProperties>'); z.close()
P=lambda x:f'<w:p><w:r><w:t xml:space="preserve">{x}</w:t></w:r></w:p>'
txt=["Relatório de visita técnica","A equipe chegou ao local às nove horas e foi recebida pelo responsável do setor.","Foram vistoriadas as salas do primeiro andar, o depósito e a área externa do prédio.","O valor combinado para o reparo é de 4.200 reais, com prazo de trinta dias.","As fotografias anexas mostram o estado do telhado antes da intervenção prevista.","Assinam este relatório os dois técnicos presentes e o responsável pelo prédio."]
docx('relatorio-original.docx',''.join(map(P,txt)),'Ana Lima','Ana Lima','2026-11-03T10:00:00Z')
t2=list(txt); t2[3]=t2[3].replace('4.200','7.900'); docx('relatorio-modificado.docx',''.join(map(P,t2)),'Ana Lima','Bruno Reis','2026-11-18T18:30:00Z')
corpo=P("Ata da reunião de condomínio")+P("Presentes: oito moradores e o síndico.")+f'<w:p><w:del w:id="1" w:author="Carla Dias" w:date="2026-11-05T14:20:00Z"><w:r><w:delText xml:space="preserve">O conselho reprovou as contas de outubro.</w:delText></w:r></w:del><w:ins w:id="2" w:author="Carla Dias" w:date="2026-11-05T14:21:00Z"><w:r><w:t xml:space="preserve">As contas de outubro foram aprovadas.</w:t></w:r></w:ins></w:p>'+'<w:p><w:r><w:rPr><w:vanish/></w:rPr><w:t>Falta a nota fiscal da pintura.</w:t></w:r></w:p>'+'<w:p><w:commentRangeStart w:id="0"/><w:r><w:t>Nada mais havendo a tratar, a reunião foi encerrada.</w:t></w:r><w:commentRangeEnd w:id="0"/><w:r><w:commentReference w:id="0"/></w:r></w:p>'
com='<w:comment w:id="0" w:author="Diego Alves" w:date="2026-11-06T09:00:00Z" w:initials="DA"><w:p><w:r><w:t>Tirar a parte da reprovação antes de mandar aos moradores.</w:t></w:r></w:p></w:comment>'
docx('ata-com-texto-apagado.docx',corpo,'Carla Dias','Carla Dias','2026-11-06T09:30:00Z',com)
# fotos
def cena(tarja):
    w,h=1600,1200; im=Image.new('RGB',(w,h)); g=ImageDraw.Draw(im)
    for y in range(h): k=y/h; g.line((0,y,w,y),fill=(int(250-70*k),int(196-60*k),int(150+10*k)) if y<720 else (58,66,80))
    g.ellipse((1130,190,1330,390),fill=(255,236,190))
    for x0,pts in ((0,[(-100,720),(330,330),(760,720)]),(0,[(480,720),(930,260),(1420,720)]),(0,[(1080,720),(1440,420),(1800,720)])): g.polygon(pts,fill=(92,96,128) if pts[1][1]!=260 else (74,78,110))
    g.rectangle((0,720,w,h),fill=(70,76,88)); g.polygon([(620,h),(980,h),(830,720),(790,720)],fill=(52,56,66))
    for y in range(740,h,70): z=(y-700)/500; g.polygon([(800-9*z,y),(800+9*z,y),(800+12*z,y+34*z+6),(800-12*z,y+34*z+6)],fill=(226,220,196))
    g.rounded_rectangle((480,690,1120,980),40,fill=(178,58,52)); g.rounded_rectangle((590,560,1010,740),48,fill=(150,46,42)); g.rounded_rectangle((620,590,980,720),30,fill=(168,204,222))
    for x in(560,960): g.rounded_rectangle((x,930,x+90,1030),20,fill=(26,28,32))
    for x in(510,1010): g.ellipse((x,770,x+80,840),fill=(255,226,150))
    g.rounded_rectangle((660,850,940,930),12,fill=(246,246,242)); g.text((800,890),'VST 2026',font=ImageFont.truetype('C:/Windows/Fonts/arialbd.ttf',52),fill=(30,34,44),anchor='mm')
    if tarja: g.rectangle((648,840,952,940),fill=(0,0,0))
    return im
def exif(th):
    mk=b'EXEMPLO\0'; md=b'Camera 1\0'+b'\0'; b=b'II*\0'+struct.pack('<I',8); e=8+2+2*12+4
    i0=struct.pack('<H',2)+struct.pack('<HHII',0x10f,2,len(mk),e)+struct.pack('<HHII',0x110,2,9,e+len(mk))+struct.pack('<I',e+len(mk)+len(md)); p=e+len(mk)+len(md); q=p+2+36+4
    i1=struct.pack('<H',3)+struct.pack('<HHIHH',0x103,3,1,6,0)+struct.pack('<HHII',0x201,4,1,q)+struct.pack('<HHII',0x202,4,1,len(th))+struct.pack('<I',0)
    return b'Exif\0\0'+b+i0+mk+md+i1+th
th=io.BytesIO(); cena(False).resize((320,240),Image.LANCZOS).save(th,'JPEG',quality=88)
cena(True).save(d+'foto-com-tarja.jpg',quality=90,exif=exif(th.getvalue())); cena(False).save(d+'foto-original.jpg',quality=90,exif=exif(th.getvalue()))
# foto com câmera, ajustes e lugar (o Parque Ibirapuera, em São Paulo)
from PIL.TiffImagePlugin import IFDRational as R
x=Image.Exif(); x[0x10f]='EXEMPLO'; x[0x110]='Camera 1'; x[0x132]='2026:11:14 17:42:10'
s=x.get_ifd(0x8769); s.update({0x829a:R(1,250),0x829d:R(18,10),0x8827:64,0x9003:'2026:11:14 17:42:10',0x9011:'-03:00',0x9204:R(0,1),0x9207:5,0x9209:16,0x920a:R(69,10),0xa403:0,0xa405:26,0xa434:'Lente de exemplo 6.9mm f/1.8'})
g=x.get_ifd(0x8825); g.update({0:b'\x02\x03\x00\x00',1:'S',2:(R(23),R(35),R(1464,100)),3:'W',4:(R(46),R(39),R(2736,100)),5:b'\x00',6:R(742),7:(R(20),R(42),R(8)),0x10:'T',0x11:R(252),0x1d:'2026:11:14',0x1f:R(48,10)})
cena(False).save(d+'foto-com-local.jpg',quality=90,exif=x)
# email com anexo
e=('Received: from saida.exemplo.example (saida.exemplo.example [203.0.113.9]) by entrada.destino.example with ESMTPS id 7; Fri, 6 Nov 2026 12:40:05 +0000\r\nReceived: from notebook (unknown [198.51.100.7]) by saida.exemplo.example with ESMTPA id 3; Fri, 6 Nov 2026 09:40:01 -0300\r\nFrom: Carla Dias <carla@exemplo.example>\r\nTo: Moradores <moradores@destino.example>\r\nSubject: =?utf-8?B?'+base64.b64encode('Ata da reunião'.encode()).decode()+'?=\r\nDate: Fri, 6 Nov 2026 09:40:00 -0300\r\nX-Mailer: Correio de exemplo 2.0\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary="parte"\r\n\r\n--parte\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nSegue a ata.\r\n--parte\r\nContent-Type: application/vnd.openxmlformats-officedocument.wordprocessingml.document; name="ata.docx"\r\nContent-Disposition: attachment; filename="ata.docx"\r\nContent-Transfer-Encoding: base64\r\n\r\n')
e+=base64.encodebytes(open(d+'ata-com-texto-apagado.docx','rb').read()).decode().replace('\n','\r\n')+'--parte--\r\n'
open(d+'email-com-anexo.eml','w',newline='',encoding='ascii').write(e)
