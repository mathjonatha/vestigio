import sys, os, time, json, ctypes; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a6_mem")
class PMC(ctypes.Structure):
    _fields_ = [("cb", W.DWORD), ("f", W.DWORD)] + [(n, ctypes.c_size_t) for n in ("peak", "ws", "a", "b", "c", "d", "pf", "ppf")]
def mem(pid):
    k32.OpenProcess.restype = W.HANDLE
    h = k32.OpenProcess(0x1000 | 0x10, False, pid); m = PMC(); m.cb = ctypes.sizeof(m)
    ctypes.WinDLL("psapi").GetProcessMemoryInfo(W.HANDLE(h), ctypes.byref(m), m.cb); k32.CloseHandle(h); return m.peak >> 20, m.ws >> 20
for nome, dados in [("400 MB sem fim de linha", b"x" * (400 << 20)), ("linha JSON válida de 60 MB (lista de zeros)", b'{"jsonrpc":"2.0","method":"x","params":[' + b"0," * (30 << 20) + b"0]}")]:
    s = Servidor(d); t0 = time.time(); s.bruto(dados); time.sleep(1); s.bruto(b"\n"); r = s.pedir("ping", prazo=60)
    pk, ws = mem(s.p.pid)
    res(f"memória do servidor: {nome}", "teto por mensagem", f"pico={pk} MB; depois={ws} MB; ping={bool(r)} em {time.time()-t0:.1f}s", "FALHOU" if pk > 200 else "PASSOU")
    s.fechar(30)
