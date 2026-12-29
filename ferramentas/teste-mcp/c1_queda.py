"""F4: o filho morre (memória, quebra, tempo). Nenhum relatório do Windows; laudo básico."""
import sys, os, json, time, threading, subprocess, ctypes, shutil, zipfile; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
from vazcomum import *
d = area("c1_queda"); p = d / "provas"; L = d / "laudos"; L.mkdir()
(d / "config" / "mcp.json").write_text(json.dumps({"pastas": [str(p)], "clientes": ["claude-code"], "laudos": str(L)}), encoding="utf-8")
MARCA = M("documentosecreto")
def eml(n):
    h = b"From: a@x.com\r\nSubject: " + M("assunto").encode() + b"\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=B\r\n\r\n--B\r\nContent-Type: text/plain\r\n\r\n" + (MARCA + " ").encode() * 2000 + b"\r\n"
    return h + b"".join(b"--B\r\nContent-Type: application/octet-stream; name=\"%s%d\"\r\nContent-Disposition: attachment; filename=\"%s%d\"\r\nContent-Transfer-Encoding: base64\r\n\r\nQUJD\r\n" % (MARCA.encode(), i, MARCA.encode(), i) for i in range(n)) + b"--B--\r\n"
oom = p / "oom.eml"; oom.write_bytes(eml(100_000))
esp = p / "grande.bin"; esparso(esp, 2 * 1024**3)
with open(esp, "r+b") as f: f.write((MARCA + " ").encode() * 100)

def pastas_wer():
    r = []
    for base in (os.environ["LOCALAPPDATA"], os.environ["ProgramData"]):
        for sub in (r"Microsoft\Windows\WER\ReportQueue", r"Microsoft\Windows\WER\ReportArchive", r"Microsoft\Windows\WER\Temp"):
            r.append(Path(base) / sub)
    r.append(Path(os.environ["LOCALAPPDATA"]) / "CrashDumps")
    return r
def foto():
    f, ileg = set(), []
    for pasta in pastas_wer():
        try: f |= {str(x) for x in pasta.iterdir()}
        except FileNotFoundError: pass
        except OSError: ileg.append(str(pasta))
    return f, ileg
def eventos(desde):
    q = f"*[System[(Provider[@Name='Application Error'] or Provider[@Name='Windows Error Reporting'] or Provider[@Name='Application Hang']) and TimeCreated[@SystemTime>='{desde}']]]"
    r = subprocess.run(["wevtutil", "qe", "Application", f"/q:{q}", "/f:xml"], capture_output=True)
    return r.stdout.decode("utf-8", "replace"), r.returncode
def agora(): return time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime())
class Olho:
    def __init__(self, raiz):
        self.raiz, self.fim, self.wer, self.filhos = raiz, False, {}, {}
        self.t = threading.Thread(target=self.olhar, daemon=True); self.t.start()
    def olhar(self):
        conhecidos = {pid for pid, _, n in processos() if n.lower() in ("werfault.exe", "wermgr.exe")}
        while not self.fim:
            todos = processos()
            for pid, pp, n in todos:
                if pp == self.raiz and n.lower() == "vestigio.exe": self.filhos[pid] = n
                if n.lower() in ("werfault.exe", "wermgr.exe", "werfaultsecure.exe") and pid not in conhecidos: self.wer[pid] = (pp, n)
            time.sleep(0.01)
    def parar(self):
        self.fim = True; self.t.join()
        nossos = {p_: v for p_, v in self.wer.items() if v[0] in self.filhos or v[0] == self.raiz}
        return nossos, self.wer

s = Servidor(d)
k32.OpenProcess.restype = W.HANDLE; ntdll = ctypes.WinDLL("ntdll"); k32.DebugBreakProcess.argtypes = [W.HANDLE]; ntdll.NtSuspendProcess.argtypes = [W.HANDLE]
def abrir(pid): return k32.OpenProcess(0x1F0FFF, False, pid)
def filho_de_analise(prazo=20):
    t0 = time.time()
    while time.time() - t0 < prazo:
        for pid, pp, n in processos():
            if pp == s.p.pid and n.lower() == "vestigio.exe": return pid
        time.sleep(0.02)
achados_relatorio = []
def caso(nome, arq, acao=None, prazo=170):
    antes, ileg = foto(); desde = agora(); time.sleep(1.1); olho = Olho(s.p.pid)
    i = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(arq)}})
    morto = None
    if acao:
        pid = filho_de_analise(); time.sleep(0.6); morto = (pid, acao(abrir(pid)))
    r = s.esperar(i, prazo); time.sleep(8)
    nossos, todos_wer = olho.parar(); depois, _ = foto(); novos = depois - antes
    ev, rc = eventos(desde); ev_nossos = [x for x in ev.split("</Event>") if "vestigio" in x.lower() or "exiftool" in x.lower()]
    t = r["result"]["content"][0]["text"] if r else ""; e = r["result"]["isError"] if r else None
    try: l = laudo(t)
    except Exception: l = {}
    campos = [x["campo"] for sec in l.get("secoes", []) for x in sec["dados"]]
    falhas = [f"{f['analisador']}: {f['motivo'][:70]}" for f in l.get("falhas", [])]
    rel = [n for n in novos if "vestigio" in n.lower() or "exiftool" in n.lower()]
    for n in rel:
        for f in ([Path(n)] if Path(n).is_file() else Path(n).rglob("*")):
            try:
                b = f.read_bytes(); achados_relatorio.append((str(f), len(b), MARCA.encode() in b or MARCA.encode("utf-16-le") in b))
            except OSError as ex: achados_relatorio.append((str(f), -1, f"não legível: {ex.errno}"))
    ok(f"{nome}: nenhum relatório do Windows", "sem WerFault, sem arquivo em WER/CrashDumps, sem evento", f"WerFault nosso={nossos} (outros={len(todos_wer)-len(nossos)}); novos em WER/dumps={rel} (outros novos={len(novos)-len(rel)}); eventos nossos={len(ev_nossos)} rc_wevtutil={rc}; pastas ilegíveis={len(ileg)}", not nossos and not rel and not ev_nossos)
    if ev_nossos: res(f"{nome}: eventos", "-", [x[-700:] for x in ev_nossos], "INFO")
    ok(f"{nome}: laudo básico", "tamanho, SHA-256, BLAKE3 e falha dita", f"erro={e} campos={[c_ for c_ in campos if c_ in ('Tamanho','SHA-256','BLAKE3','Tipo real')]} falhas={falhas[:2]} {'' if l else t[-250:]} morto={morto}", e is False and all(c_ in campos for c_ in ("Tamanho", "SHA-256", "BLAKE3")) and any("Leitura do conte" in f for f in falhas))
    ok(f"{nome}: sem texto do arquivo na resposta", "nenhum marcador", procurar(resposta(t), {MARCA, M("assunto")}), not procurar(resposta(t), {MARCA, M("assunto")}))
    time.sleep(1); sobra = [n for _, n in descendentes(s.p.pid) if n.lower() in ("vestigio.exe", "exiftool.exe", "werfault.exe")]
    ok(f"{nome}: nenhum processo sobra", "[]", sobra, not sobra)

caso("memória (EML de 100 mil anexos)", oom)
caso("violação/exceção no filho (DebugBreakProcess)", esp, lambda h: k32.DebugBreakProcess(h))
caso("filho encerrado de fora (código de acesso inválido, sem texto de erro)", esp, lambda h: k32.TerminateProcess(W.HANDLE(h), 0xC0000005))
caso("tempo (filho suspenso até o limite de 2 min)", esp, lambda h: ntdll.NtSuspendProcess(h))
# exportar_laudo de um arquivo que mata o filho
antes, _ = foto(); desde = agora(); olho = Olho(s.p.pid)
r = s.chamar("exportar_laudo", {"caminhos": [str(oom)], "formato": "os dois", "manifesto": True}, 150); time.sleep(8)
nossos, _ = olho.parar(); depois, _ = foto()
ok("exportar: memória: grava o laudo básico", "PDF, XLSX e manifesto", f"{r['result']['content'][0]['text'][-200:] if r else None}; {[x.name for x in L.iterdir()]}", bool(r) and not r["result"]["isError"] and len(list(L.iterdir())) == 3)
for f in sorted(L.iterdir()):
    txt, legivel = documento(f); h = subprocess.run([sys.executable, "-I", "-c", "import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest())", str(oom)], capture_output=True, text=True).stdout.strip()
    limpo = "".join(txt.split()); ach = procurar(txt, {MARCA, M("assunto")})
    ok(f"exportado {f.suffix}: sem texto do arquivo, com hash" + ("" if f.suffix == ".json" else " e falha dita"), "sem marcador", f"vazou={ach} hash={h in limpo} falha={'memória demais' in txt or 'memóriademais' in limpo} legível={legivel}", not ach and h in limpo and (f.suffix == ".json" or "memóriademais" in limpo))
ok("exportar: nenhum relatório do Windows", "nada", f"{nossos} {[n for n in depois-antes if 'vestigio' in n.lower()]}", not nossos and not [n for n in depois - antes if "vestigio" in n.lower()])
res("conteúdo dos relatórios encontrados (marcador do documento)", "nenhum relatório", achados_relatorio or "nenhum relatório encontrado", "FALHOU" if achados_relatorio else "PASSOU")
s.fechar(30); esp.unlink()
