"""Cliente MCP por stdio escrito do zero + utilitários dos testes. Rodar sempre com python -I."""
import ctypes, json, os, queue, shutil, subprocess, sys, tempfile, threading, time, zipfile
from ctypes import wintypes as W
from pathlib import Path

# Tudo o que os testes criam fica numa pasta temporária, nunca no repositório.
BASE = Path(os.environ.get("MCP_TESTE_DIR", Path(tempfile.gettempdir()) / "teste-mcp"))
BASE.mkdir(parents=True, exist_ok=True)
EXE = Path(os.environ["MCP_EXE"]) if "MCP_EXE" in os.environ else None
if EXE is None or not EXE.is_file():
    sys.exit("Informe o executável: rodar_tudo.py --exe <vestigio.exe>, ou a variável MCP_EXE.")
WORK = BASE / "work"
RES = BASE / "resultados"
for s in (sys.stdout, sys.stderr):
    s.reconfigure(encoding="utf-8", errors="backslashreplace")

_modulo = "?"
def desfazer_links(raiz):
    """Remove junções e links (só o link, nunca o alvo) antes de qualquer limpeza. Não entra neles."""
    with os.scandir("\\\\?\\" + str(raiz)) as itens:
        for e in list(itens):
            if e.is_junction() or (e.is_symlink() and e.is_dir()):
                os.rmdir(e.path)
            elif e.is_symlink():
                os.unlink(e.path)
            elif e.is_dir(follow_symlinks=False):
                desfazer_links(e.path.removeprefix("\\\\?\\"))

def area(nome):
    """Pasta limpa do teste, com provas/ (permitida), fora/ e config/."""
    global _modulo
    _modulo = nome
    RES.mkdir(exist_ok=True)
    (RES / f"{nome}.jsonl").write_text("", encoding="utf-8")
    d = WORK / nome
    if d.exists():
        desfazer_links(d)
        shutil.rmtree(d)
    for s in ("provas", "fora", "config"):
        (d / s).mkdir(parents=True, exist_ok=True)
    cfg(d, [d / "provas"], ["claude-code"])
    return d

def cfg(d, pastas, clientes):
    (d / "config" / "mcp.json").write_text(json.dumps({"pastas": [str(p) for p in pastas], "clientes": clientes}), encoding="utf-8")

def res(item, esperado, obtido, status):
    """status: PASSOU | FALHOU | INFO | SUSPEITA | NT"""
    reg = {"item": item, "esperado": esperado, "obtido": str(obtido)[:1500], "status": status}
    with open(RES / f"{_modulo}.jsonl", "a", encoding="utf-8") as f:
        f.write(json.dumps(reg, ensure_ascii=False) + "\n")
    print(f"[{status}] {item} :: {str(obtido)[:600]}")

def ok(item, esperado, obtido, cond):
    res(item, esperado, obtido, "PASSOU" if cond else "FALHOU")

class Servidor:
    def __init__(self, d, cliente="claude-code", args=None, init=True, versao="2025-06-18", exe=EXE, libera=None):
        # Quase todos os testes recusam muito de propósito: sem `libera=False` (dos testes do
        # bloqueio) nem MCP_BLOQUEIO=ligado (`rodar_tudo.py --com-bloqueio`), o bloqueio é
        # desfeito antes de cada chamada, como o usuário faria pela tela.
        if libera is None:
            libera = os.environ.get("MCP_BLOQUEIO") != "ligado"
        self.libera, self.bloqueios = libera, d / "config" / "bloqueios.json"
        env = dict(os.environ, VESTIGIO_CONFIG=str(d / "config"))
        a = args if args is not None else ["--mcp", "--cliente", cliente]
        self.p = subprocess.Popen([str(exe), *a], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.fila, self.cruas, self.sujeira, self.erros = queue.Queue(), [], [], []
        self.id = 0
        self.pendentes = {}
        threading.Thread(target=self._ler, daemon=True).start()
        threading.Thread(target=lambda: self.erros.extend(iter(self.p.stderr.readline, b"")), daemon=True).start()
        if init:
            self.init = self.pedir("initialize", {"protocolVersion": versao, "capabilities": {}, "clientInfo": {"name": "testador", "version": "1"}})
            self.enviar({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def _ler(self):
        for linha in iter(self.p.stdout.readline, b""):
            self.cruas.append(linha)
            try:
                m = json.loads(linha.decode("utf-8"))
                assert m["jsonrpc"] == "2.0"
                self.fila.put(m)
            except Exception:
                self.sujeira.append(linha)
        self.fila.put(None)

    def bruto(self, b):
        self.p.stdin.write(b)
        self.p.stdin.flush()

    def enviar(self, m):
        self.bruto(json.dumps(m).encode() + b"\n")

    def pedido(self, metodo, params=None, id=None):
        if id is None:
            self.id += 1
            id = self.id
        if self.libera and metodo == "tools/call":
            try:
                self.bloqueios.unlink(missing_ok=True)
            except OSError:
                pass  # o servidor está gravando; a próxima chamada tenta de novo
        m = {"jsonrpc": "2.0", "id": id, "method": metodo}
        if params is not None:
            m["params"] = params
        self.enviar(m)
        return id

    def esperar(self, id, prazo=40):
        if id in self.pendentes:
            return self.pendentes.pop(id)
        fim = time.time() + prazo
        while True:
            try:
                m = self.fila.get(timeout=max(0.01, fim - time.time()))
            except queue.Empty:
                return None
            if m is None:
                self.fila.put(None)
                return None
            if m.get("id") == id:
                return m
            self.pendentes[m.get("id")] = m

    def pedir(self, metodo, params=None, prazo=40):
        return self.esperar(self.pedido(metodo, params), prazo)

    def chamar(self, ferramenta, args, prazo=40):
        return self.pedir("tools/call", {"name": ferramenta, "arguments": args}, prazo)

    def analisar(self, caminho, prazo=40):
        """(texto, erro?, resposta crua)"""
        r = self.chamar("analisar_arquivo", {"caminho": str(caminho)}, prazo)
        if r is None:
            return None, None, None
        if "result" not in r:
            return json.dumps(r, ensure_ascii=False), True, r
        return r["result"]["content"][0]["text"], bool(r["result"].get("isError")), r

    def fechar(self, prazo=15):
        try:
            self.p.stdin.close()
        except OSError:
            pass
        try:
            return self.p.wait(prazo)
        except subprocess.TimeoutExpired:
            self.p.kill()
            self.p.wait()
            return None

def laudo(texto):
    bloco = texto.split('">\n', 1)[1].rsplit("\n</dados_do_arquivo", 1)[0]
    return json.loads(bloco)

class _PE(ctypes.Structure):
    _fields_ = [("dwSize", W.DWORD), ("cntUsage", W.DWORD), ("pid", W.DWORD), ("heap", ctypes.c_size_t), ("mod", W.DWORD),
                ("threads", W.DWORD), ("ppid", W.DWORD), ("pri", W.LONG), ("flags", W.DWORD), ("exe", W.WCHAR * 260)]

k32 = ctypes.WinDLL("kernel32", use_last_error=True)
k32.CreateToolhelp32Snapshot.restype = W.HANDLE
k32.CreateFileW.restype = W.HANDLE
k32.CreateFileW.argtypes = [W.LPCWSTR, W.DWORD, W.DWORD, W.LPVOID, W.DWORD, W.DWORD, W.HANDLE]
k32.CloseHandle.argtypes = [W.HANDLE]

def processos():
    h = k32.CreateToolhelp32Snapshot(2, 0)
    e = _PE(); e.dwSize = ctypes.sizeof(e)
    saida = []
    achou = k32.Process32FirstW(W.HANDLE(h), ctypes.byref(e))
    while achou:
        saida.append((e.pid, e.ppid, e.exe))
        achou = k32.Process32NextW(W.HANDLE(h), ctypes.byref(e))
    k32.CloseHandle(h)
    return saida

def descendentes(pid):
    todos, fila, saida = processos(), [pid], []
    while fila:
        p = fila.pop()
        for f, pp, nome in todos:
            if pp == p and f not in [x[0] for x in saida] and f != pid:
                saida.append((f, nome)); fila.append(f)
    return saida

def vivos(pids):
    agora = {p for p, _, n in processos() if n.lower() in ("vestigio.exe", "exiftool.exe", "conhost.exe")}
    return [p for p in pids if p in agora]

def exclusivo(caminho):
    """Abre sem compartilhar nada; devolve o handle (fechar com k32.CloseHandle)."""
    h = k32.CreateFileW(str(caminho), 0xC0000000, 0, None, 3, 0x80, None)
    assert h not in (None, W.HANDLE(-1).value), ctypes.get_last_error()
    return h

def curto(caminho):
    b = ctypes.create_unicode_buffer(1000)
    k32.GetShortPathNameW(str(caminho), b, 1000)
    return b.value

def pdf(campos, extra=b""):
    """PDF mínimo válido; campos vão no dicionário Info (texto em UTF-16)."""
    info = " ".join(f"/{k} <FEFF{v.encode('utf-16-be').hex()}>" for k, v in campos.items())
    objs = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents 5 0 R >>", f"<< {info} >>"]
    conteudo = b"BT /F1 12 Tf 10 100 Td (TEXTOSECRETODAPAGINA resposta da questao 1 eh B) Tj ET" + extra
    out, pos = bytearray(b"%PDF-1.7\n"), []
    for i, o in enumerate(objs):
        pos.append(len(out)); out += f"{i+1} 0 obj\n{o}\nendobj\n".encode()
    pos.append(len(out)); out += b"5 0 obj\n<< /Length %d >>\nstream\n" % len(conteudo) + conteudo + b"\nendstream\nendobj\n"
    x = len(out); out += b"xref\n0 6\n0000000000 65535 f \n" + b"".join(b"%010d 00000 n \n" % p for p in pos)
    out += b"trailer\n<< /Size 6 /Root 1 0 R /Info 4 0 R >>\nstartxref\n%d\n%%%%EOF\n" % x
    return bytes(out)

def zipar(caminho, entradas):
    with zipfile.ZipFile(caminho, "w", zipfile.ZIP_DEFLATED) as z:
        for n, c in entradas:
            z.writestr(n, c)

def reg_arquivos(d):
    """Os arquivos do registro, do mais antigo ao mais novo (antes os do formato anterior)."""
    c = d / "config"
    antigos = [c / f"registro.{i}.jsonl" for i in range(9, 0, -1)] + [c / "registro.jsonl"]
    return [f for f in antigos if f.is_file()] + sorted(c.glob("registro-*.jsonl"))

def reg_texto(d):
    return "".join(f.read_text(encoding="utf-8") for f in reg_arquivos(d))

def reg_linhas(d):
    linhas = [json.loads(l) for l in reg_texto(d).split("\n") if l.startswith("{")]
    # Só chamadas idênticas seguidas viram uma linha com contagem: cada uma volta a valer uma.
    return [l for l in linhas for _ in range(l.get("vezes", 1))]

def reg_limpar(d):
    for f in reg_arquivos(d):
        f.unlink()
    (d / "config" / "bloqueios.json").unlink(missing_ok=True)

def esparso(caminho, tamanho):
    open(caminho, "wb").close()
    subprocess.run(["fsutil", "sparse", "setflag", str(caminho)], capture_output=True)
    with open(caminho, "r+b") as f:
        f.truncate(tamanho)

EXIFTOOL = Path(os.environ.get("LOCALAPPDATA", "")) / "Programs" / "ExifTool" / "ExifTool.exe"
