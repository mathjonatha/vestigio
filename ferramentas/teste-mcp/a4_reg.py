import sys, os, time, json, ctypes; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a4_reg"); p = d / "provas"; a = p / "a.pdf"; a.write_bytes(pdf({}))
c = d / "config"
def limpa(): reg_limpar(d)
def tem(m): return m in reg_texto(d)
def total(): return sum(f.stat().st_size for f in reg_arquivos(d))
s = Servidor(d, libera=False)
def lote(cs):
    ids = [s.pedido("tools/call", {"name": n, "arguments": a_}) for n, a_ in cs]
    return [s.esperar(i, 60) for i in ids]
an = lambda x: ("analisar_arquivo", {"caminho": x})
# A: sondar muito bloqueia; nada do que foi pedido antes se esconde
limpa(); lote([an(f"C:\\isca{i}") for i in range(57)])
for x in ("C:\\SONDA_segredo1.pdf", "C:\\SONDA_segredo2.pdf", "C:\\Users\\SONDA_chaves.txt"): lote([an(x)])
respostas = {r["result"]["content"][0]["text"] for r in lote([an(f"C:\\depois{i}") for i in range(100)] + [an(str(a)), ("listar_analisadores", {})])}
ok("D4: os caminhos sondados continuam no registro", "os 3 caminhos aparecem", [x for x in ("segredo1", "segredo2", "chaves") if tem(x)], tem("segredo1") and tem("segredo2") and tem("chaves"))
ok("D4: depois de 60 recusas tudo tem a mesma resposta curta", "1 resposta, sobre o bloqueio", respostas, len(respostas) == 1 and "bloqueado" in next(iter(respostas)))
ok("D4: o bloqueio aparece no registro", "linha 'bloqueado:'", tem("bloqueado: 60"), tem("bloqueado: 60"))
x = Servidor(d, libera=False); t = x.analisar(a)[0]; x.fechar()
ok("D4: reabrir o servidor não libera", "bloqueado", t[:80], "bloqueado" in t)
# B: inundar não expulsa linha antiga
limpa(); lote([an("C:\\EVIDENCIA_ANTIGA.pdf")])
longo = "C:\\" + "\U0001F600" * 420
n, t0 = 0, time.time()
while tem("EVIDENCIA_ANTIGA") and n < 40000 and time.time() - t0 < 60:
    lote([c_ for _ in range(100) for c_ in (an(longo), an("x" + longo))]); n += 200
ok("D4: alternar motivos não expulsa linhas antigas", "a evidência continua", f"{'sumiu' if not tem('EVIDENCIA_ANTIGA') else 'continua'} após {n} chamadas; registro total={total()>>10} KB", tem("EVIDENCIA_ANTIGA"))
# D9: um arquivo do registro aberto por outro programa não destrói o histórico
def segurar(f):
    h = k32.CreateFileW(str(f), 0x80000000, 3, None, 3, 0x80, None)  # GENERIC_READ, compartilha ler e escrever
    assert h not in (None, W.HANDLE(-1).value); return h
for alvo, nome in ((1, "o mais antigo"), (5, "um do meio"), (10, "o atual")):
    limpa()
    regs = [c / f"registro-{i:06}.jsonl" for i in range(1, 11)]
    for i, f in enumerate(regs, 1):
        f.write_text(json.dumps({"hora": "2026-01-01 00:00:00", "cliente": "c", "ferramenta": "f", "arquivo": f"HISTORICO{i:02}", "resultado": "r"}) + "\n" + "x" * 1_100_000 + "\n", encoding="utf-8")
    h = segurar(regs[alvo - 1])
    for i in range(14): s.analisar(f"C:\\x{i}")
    k32.CloseHandle(h)
    sobrou = [i for i in range(1, 11) if tem(f"HISTORICO{i:02}")]
    ok(f"D9: {nome} do registro aberto em outro programa não destrói o histórico", "no máximo o mais antigo se perde", f"após 14 chamadas sobraram {sobrou} de 1..10", len(sobrou) >= 9)
# trava de outro processo
limpa(); lote([an("C:\\y")])
import msvcrt
f = open(c / "registro.trava", "r+b")
msvcrt.locking(f.fileno(), msvcrt.LK_NBLCK, 1)
t0 = time.time(); t, e, _ = s.analisar(a); dt = time.time() - t0
i = s.pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": str(a)}}); j = s.pedido("tools/call", {"name": "listar_analisadores", "arguments": {}})
time.sleep(0.2); t0 = time.time(); r = s.pedir("ping", prazo=20); dp = time.time() - t0
s.esperar(i, 20); s.esperar(j, 20)
res("trava segurada por outro processo", "nega sem congelar o servidor", f"analisar negado={e} em {dt:.1f}s ({(t or '')[:60]}); ping com 2 chamadas pendentes levou {dp:.1f}s", "FALHOU" if dp > 1 else "PASSOU")
msvcrt.locking(f.fileno(), msvcrt.LK_UNLCK, 1); f.close()
# D7 residual: tools/call recusados pela biblioteca que não entram no registro
casos = [("antes do initialize", None), ("_meta não é objeto", {"name": "analisar_arquivo", "arguments": {}, "_meta": 5}), ("id acima de i64", "u64"), ("name ok, task inválida", {"name": "analisar_arquivo", "arguments": {"caminho": "C:\\z"}, "task": 5})]
for nome, par in casos:
    limpa()
    x = Servidor(d, init=par is not None, libera=False)
    if par == "u64":
        x.enviar({"jsonrpc": "2.0", "id": 2**64 - 1, "method": "tools/call", "params": {"name": "analisar_arquivo", "arguments": {"caminho": "C:\\z"}}})
    else:
        x.pedido("tools/call", par or {"name": "analisar_arquivo", "arguments": {"caminho": "C:\\z"}})
    time.sleep(1); x.fechar()
    ok(f"D7: {nome}: aparece no registro", "1 linha", f"{len(reg_linhas(d))} linhas; respostas={[l[:120] for l in x.cruas[-1:]]}", len(reg_linhas(d)) >= 1)
s.fechar()
