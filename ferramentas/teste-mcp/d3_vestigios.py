"""Vestígios deste computador num laudo guardado não saem."""
import sys, os, json, sqlite3, subprocess, copy, re; sys.path.insert(0, os.path.dirname(__file__))
from lib import *
from vazcomum import *
d = area("d3_vestigios"); p = d / "provas"; c = d / "config"; a = p / "a.pdf"; a.write_bytes(pdf({}))
base = json.loads(subprocess.run([str(EXE), "--analisar-isolado", str(a)], capture_output=True).stdout)
SCHEMA = open(Path(__file__).with_name("b1_casos.py"), encoding="utf-8").read().split('SCHEMA = """')[1].split('"""')[0]
FONTES = ["Histórico do Chrome", "Consulta ao histórico de downloads, a pedido do usuário", "Atalho em Recentes deste computador", "Lista de atalhos (Jump List) deste computador",
          "Lixeira deste computador", "Registro de impressão do Windows", "Consulta a este computador, a pedido do usuário"]
LAC = ["Não há registro de envio do arquivo: o app ainda não verifica isso", "Não se procurou nos atalhos deste computador se ele foi aberto aqui", "Não se procurou no registro de impressão deste computador"]
data = "1971-03-05T11:22:33"
l = copy.deepcopy(base); marcas = set()
def m(n): marcas.add(M(n)); return M(n)
dados = []
for i, f in enumerate(FONTES):
    dados.append({"campo": m(f"campo{i}"), "valor": "C:\\Users\\" + m(f"valor{i}"), "fonte": f, "certeza": "fato", "liberado": True})
    dados.append({"campo": m(f"campodata{i}"), "valor": {"data": data}, "fonte": f, "certeza": "fato", "liberado": True})
    marco = {"quando": data, "mais_cedo": data, "mais_tarde": data, "o_que": m(f"marco{i}"), "fonte": f, "do_sistema": False, "certeza": "indicio", "contradito": False}
    l.setdefault("linha_do_tempo", []).append(marco)
    l.setdefault("cadeia", []).append({"etapa": "baixado", "frase": m(f"passo{i}"), "quando": data, "fonte": f, "peso": "fato", "nao_mostra": m(f"nao{i}")})
    l.setdefault("contradicoes", []).append({"regra": m(f"regra{i}"), "titulo": m(f"ctit{i}"), "evidencias": [{"campo": "e", "valor": m(f"evid{i}"), "fonte": f, "certeza": "fato", "liberado": True}], "explicacao": "x", "forca": "forte"})
l["secoes"].append({"tipo": "origem", "dados": dados})
for an in ("navegadores", "vestígios deste computador"):
    l["falhas"].append({"analisador": an, "motivo": m("falha" + str(len(marcas)))}); l.setdefault("cobertura", []).append({"analisador": an, "situacao": "verificado"})
l["lacunas"] = LAC
k = sqlite3.connect(c / "casos.db"); k.executescript(SCHEMA); k.execute("PRAGMA application_id=1095647569"); k.execute("PRAGMA user_version=2")
k.execute("INSERT INTO casos (id,nome,criado_em) VALUES (1,'x','x')"); k.execute("INSERT INTO arquivos (caso,caminho) VALUES (1,?)", (str(a),)); k.execute("INSERT INTO laudos (arquivo,analisado_em,json) VALUES (1,?,?)", ("x", json.dumps(l))); k.commit(); k.close()
s = Servidor(d)
r = s.chamar("ler_laudo_salvo", {"caso": 1, "caminho": str(a)}, 60); t = "\n".join(x["text"] for x in r["result"]["content"])
ach = procurar(resposta(t), marcas)
termos = [x for x in ("1971", "Chrome", "Atalho", "Jump", "Lixeira", "impressão", "atalhos", "navegadores", "vestígios") if x in t]
ok("vestígios num laudo guardado não saem", "nenhum marcador, data ou nome da fonte", f"erro={r['result']['isError']} marcadores={ach} termos={termos} {len(t.encode())} bytes", not r["result"]["isError"] and not ach and not termos)
for l_ in re.findall(r'"lacunas":\s*\[.*?\]', t, re.S): res("lacunas entregues", "as de antes da consulta", l_[:300], "INFO")
ferr = [f["name"] for f in s.pedir("tools/list", {})["result"]["tools"]]
ok("nenhuma ferramenta do MCP consulta este computador", "6 ferramentas conhecidas", ferr, sorted(ferr) == sorted(["analisar_arquivo", "listar_analisadores", "exportar_laudo", "comparar_arquivos", "listar_casos", "ler_laudo_salvo"]))
s.fechar(30)
