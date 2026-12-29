import sys, os, time, json; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
d = area("a9b_corrida"); p = d / "provas"; a = p / "a.pdf"; a.write_bytes(pdf({})); c = d / "config"; cfg(d, [p], ["claude-code"])
for nome, n_serv, total in (("1 servidor, um pedido de cada vez", 1, 0), ("1 servidor, 300 pedidos sem esperar", 1, 300), ("8 servidores, 240 pedidos", 8, 240)):
    reg_limpar(d); ss = [Servidor(d, libera=False) for _ in range(n_serv)]
    if total:
        ids = [(ss[i % n_serv], ss[i % n_serv].pedido("tools/call", {"name": "analisar_arquivo", "arguments": {"caminho": f"C:\\m{i}"}})) for i in range(total)]
        rs = [x.esperar(i, 60) for x, i in ids]
        txt = [r["result"]["content"][0]["text"] for r in rs if r]
    else:
        txt = [ss[0].analisar(f"C:\\m{i}")[0] for i in range(120)]
    reais = sum("bloqueado" not in t for t in txt)
    est = json.loads((c / "bloqueios.json").read_text(encoding="utf-8")) if (c / "bloqueios.json").exists() else None
    erros = b"".join(e for x in ss for e in x.erros).decode("utf-8", "replace")
    ok(f"bloqueio sob carga: {nome}", "no máximo 60 recebem o motivo", f"{reais}/{len(txt)} receberam o motivo; contadas={len(est.get('claude-code', {}).get('recusas', [])) if est else None}; falhas de gravação no stderr={erros.count('não foi possível')}; ex.: {[l for l in erros.splitlines() if l][:1]}", reais <= 60)
    for x in ss: x.fechar()
