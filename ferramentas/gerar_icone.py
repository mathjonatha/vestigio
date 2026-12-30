"""O icone do Vestigio: uma digital cujas linhas nascem de um V. Curvas exatas, sem imagem de partida."""
import math,sys
from PIL import Image,ImageDraw
FUNDO=((44,66,122),(15,22,50)); LINHA=(228,236,250,255); AMBAR=(255,178,64,255)
def contorno(r,a,topo,base):
    """Afastamento r de um cone: meia-volta de raio a em (0,topo) e ponta em (0,base)."""
    R=a+r; h=base-topo; t=math.asin((R-r)/h)   # inclinacao dos lados
    pts=[]; n=260
    ini,fim=math.pi-t,2*math.pi+t              # arco de cima, passando pelo alto
    ini=math.pi-(-t) if False else math.pi-t
    for i in range(n+1):
        g=(math.pi-t)+(math.pi+2*t)*i/n; pts.append((R*math.cos(g),topo+R*math.sin(g)))
    m=80
    for i in range(m+1):
        g=t+(math.pi-2*t)*i/m; pts.append((r*math.cos(g),base+r*math.sin(g)))
    # lados retos preenchidos
    cheio=[]; p=pts+[pts[0]]
    for a_,b_ in zip(p,p[1:]):
        k=max(1,int(math.dist(a_,b_)/0.004)); cheio+=[(a_[0]+(b_[0]-a_[0])*j/k,a_[1]+(b_[1]-a_[1])*j/k) for j in range(k)]
    return cheio
def icone(n,linhas,g,gv,v,cortes,centro=(0,.0),fundo=FUNDO,v_cor=AMBAR,elipse=(.355,.425),miolo=True,transparente=False,linha=LINHA):
    T=n*4 if n<=512 else n*2; esc=T
    img=Image.new('RGBA',(T,T),(0,0,0,0))
    if not transparente:
        col=Image.new('RGB',(1,T)); [col.putpixel((0,y),tuple(int(a+(b-a)*y/T) for a,b in zip(*fundo))) for y in range(T)]
        m=Image.new('L',(T,T),0); mg=T*.035; ImageDraw.Draw(m).rounded_rectangle((mg,mg,T-mg,T-mg),T*.225,fill=255)
        img.paste(col.resize((T,T)),(0,0),m)
    d=ImageDraw.Draw(img); ox,oy=.5+centro[0],.5+centro[1]
    def traco(ps,larg,cor):
        q=[((x+ox)*esc,(y+oy)*esc) for x,y in ps]; r=larg*esc/2
        for p in q: d.ellipse((p[0]-r,p[1]-r,p[0]+r,p[1]+r),fill=cor)
        d.line(q,fill=cor,width=max(1,int(larg*esc)))
    a,topo,base=v
    for k,r in enumerate(linhas):
        ps=contorno(r,a,topo,base)
        def livre(p):
            if (p[0]/elipse[0])**2+((p[1]+centro[1]*0)/elipse[1])**2>1: return False
            an=math.degrees(math.atan2(p[1],p[0]))
            return not any(kk==k and abs((an-c+180)%360-180)<l for kk,c,l in cortes)
        i=next((i for i,p in enumerate(ps) if not livre(p)),0); ps=ps[i:]+ps[:i+1]; parte=[]
        for p in ps+[None]:
            if p and livre(p): parte.append(p)
            else:
                if len(parte)>10: traco(parte,g,linha)
                parte=[]
    dens=lambda A,B:[(A[0]+(B[0]-A[0])*i/60,A[1]+(B[1]-A[1])*i/60) for i in range(61)]
    if miolo: traco([(a*.50*math.cos(math.radians(t)),topo-a*.02+a*.50*math.sin(math.radians(t))) for t in range(200,341,4)],g,linha)
    traco(dens((-a*.82,topo+a*.12),(0,base-a*.10))+dens((0,base-a*.10),(a*.82,topo+a*.12)),gv,v_cor)
    return img.resize((n,n),Image.LANCZOS)
GRANDE=dict(linhas=[.062,.124,.186,.248],g=.031,gv=.046,v=(.115,-.075,.135),miolo=True,
  cortes=[(0,250,13),(0,35,15),(1,-62,9),(1,150,11),(1,78,8),(2,215,8),(2,20,9),(2,112,8),(3,-88,9),(3,160,9),(3,48,7)])
MEDIO=dict(linhas=[.082,.164],g=.048,gv=.066,v=(.125,-.07,.125),miolo=False,elipse=(.40,.43),cortes=[(0,-60,13),(0,150,12),(1,215,11),(1,20,13),(1,100,11)])
MINI=dict(linhas=[.135],g=.085,gv=.11,v=(.16,-.07,.12),miolo=False,elipse=(.5,.5),cortes=[(0,-60,16),(0,165,15)])
def para(n,**k): return icone(n,**dict(MINI if n<=20 else MEDIO if n<=40 else GRANDE,**k))
if __name__=='__main__':
    d=sys.argv[1]; tam=[16,20,24,32,40,48,64,128,256]
    para(1024).save(f'{d}/icone.png')
    ims=[para(t) for t in tam]; ims[-1].save(f'{d}/vestigio.ico',sizes=[(t,t) for t in tam],append_images=ims[:-1])
    marca=icone(80,**MEDIO).crop((3,3,77,77)); open(f'{d}/marca-74.rgba','wb').write(marca.tobytes())
    # A do instalador: a de 256, sem a margem.
    g=para(256); open(f'{d}/marca-224.rgba','wb').write(g.crop(g.getbbox()).resize((224,224),Image.LANCZOS).tobytes())
    m=Image.new('RGB',(1250,560),(238,238,240)); ImageDraw.Draw(m).rectangle((600,280,1250,560),fill=(24,24,26))
    x=para(1024).resize((512,512),Image.LANCZOS); m.paste(x,(24,24),x)
    for linha in(0,1):
        px=620
        for t in(128,64,48,40,32,24,16): y=para(t); m.paste(y,(px,40+280*linha),y); px+=t+18
        px=620
        for t in(32,24,16): y=para(t).resize((t*3,t*3),Image.NEAREST); m.paste(y,(px,176+280*linha),y); px+=t*3+18
    m.save(f'{d}/previa.png')
