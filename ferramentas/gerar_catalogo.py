"""Gera docs/design-system/catalogo.md e icones.md.

Os nomes em português vêm de ferramentas/catalogo_pt.txt e o resto de vendor/cui/api.json.
"Em Rust" é lido do código: um componente está pronto quando crates/design-system chama
uma função da página dele.

Uso: python ferramentas/gerar_catalogo.py [--verificar]
"""
import json
import pathlib
import re
import sys

RAIZ = pathlib.Path(__file__).resolve().parent.parent
API = json.loads((RAIZ / "vendor/cui/api.json").read_text(encoding="utf-8"))
SRC = RAIZ / "crates/design-system/src"
DOCS = RAIZ / "docs/design-system"
AVISO = "<!-- GERADO por ferramentas/gerar_catalogo.py. NÃO EDITAR. -->"
CATEGORIAS = {
    "basics": "Básicos", "actions": "Ações", "inputs": "Entrada", "selection": "Escolha", "pickers": "Seletores",
    "navigation": "Navegação", "overlays": "Sobreposição", "feedback": "Retorno", "data": "Dados", "charts": "Gráficos",
    "planning": "Planejamento", "social": "Conversa e mídia", "motion": "Movimento", "ai": "Interfaces de IA",
    "devtools": "Ferramentas de desenvolvimento", "instruments": "Instrumentos", "canvas": "Tela livre e barras",
}

pt = {}
for linha in (RAIZ / "ferramentas/catalogo_pt.txt").read_text(encoding="utf-8").splitlines():
    if linha and not linha.startswith("#"):
        pid, nome, uso = linha.split("|")
        pt[pid] = (nome, uso)
if pt.keys() != API["pages"].keys():
    sys.exit(f"catalogo_pt.txt fora de dia: faltam {sorted(API['pages'].keys() - pt.keys())}, sobram {sorted(pt.keys() - API['pages'].keys())}")

# Compartilha cui_spinner com "Progresso e espera", mas o estilo pontilhado não foi trazido.
SEM_VERSAO = {"dither-spinners"}

usadas = {}
for arq in sorted((SRC / "componentes").glob("*.rs")):
    for f in re.findall(r"sys::(cui_[a-z0-9_]+)\(", arq.read_text(encoding="utf-8")):
        usadas.setdefault(f, arq.relative_to(SRC).as_posix())


def ancora(titulo):
    return re.sub(r"[^\w\- ]", "", titulo.lower()).replace(" ", "-")


titulos = {}
for doc in ("components.md", "components-more.md", "icons.md"):
    for t in re.findall(r"^#+ (.+)$", (RAIZ / "vendor/cui/docs" / doc).read_text(encoding="utf-8"), re.M):
        titulos.setdefault(t.lower(), f"../../vendor/cui/docs/{doc}#{ancora(t)}")

linhas, prontos = [], 0
for cat in API["categories"]:
    linhas += ["", f"## {CATEGORIAS[cat['id']]}", "", "| Componente | Para que serve | Em Rust | Funções do CUI |", "|---|---|---|---|"]
    for pid, (nome, uso) in pt.items():
        pagina = API["pages"][pid]
        if pagina["category"] != cat["id"]:
            continue
        chamadas = [(n, c) for n, c in API["calls"].items() if c["page"] == pid and not c["deprecated"]]
        arqs = sorted({usadas[s] for _, c in chamadas for s in c["symbols"] if s in usadas and pid not in SEM_VERSAO})
        prontos += bool(arqs)
        rust = ", ".join(f"`{a}`" for a in arqs) or "não"
        # Uma linha legível: as primeiras funções bastam para achar o resto em cui.h.
        nomes = [n for n, _ in chamadas if not n.endswith(("_begin", "_end"))] or [n for n, _ in chamadas]
        funcs = ", ".join(f"`{n}`" for n in nomes[:4]) + (f" e mais {len(nomes) - 4}" if len(nomes) > 4 else "")
        link = titulos.get(pagina["title"].lower())
        linhas.append(f"| {f'[{nome}]({link})' if link else nome} | {uso} | {rust} | {funcs} |")

catalogo = [AVISO, "", "# Catálogo de componentes", "",
            f"Todas as {len(pt)} páginas de componentes do CUI {API['cui_version']}. **{prontos} já têm versão em Rust**, em `crates/design-system/src/`.", "",
            "- **Em Rust com arquivo:** use o que está em `design_system::prelude`. O arquivo pode cobrir só parte da página.",
            "- **Em Rust \"não\":** existe em C e já compila com o projeto. Traga para o Rust seguindo [novo-componente.md](novo-componente.md). Não recrie.",
            "- O link abre a documentação original, em inglês. As imagens estão em `referencia/CUI/docs/images/components/`.",
            *linhas, ""]

consts = dict(re.findall(r"(\w+) = (CUI_ICON_\w+)", (SRC / "tokens/icone.rs").read_text(encoding="utf-8")))
em_uso = {v: k for k, v in consts.items()}
icones = [AVISO, "", "# Ícones", "",
          f"Os {len(API['icons'])} ícones Lucide embutidos. Os que têm nome em `Icone::` já têm um significado no app: use para ele e só para ele.",
          "Para um conceito novo, escolha um livre e acrescente em `crates/design-system/src/tokens/icone.rs`.", "",
          "| Ícone (Lucide) | No app |", "|---|---|",
          *[f"| `{i['lucide']}` | {'`Icone::' + em_uso[i['name']] + '`' if i['name'] in em_uso else 'livre'} |" for i in API["icons"]], ""]

velhos = []
for arq, texto in ((DOCS / "catalogo.md", "\n".join(catalogo)), (DOCS / "icones.md", "\n".join(icones))):
    if "--verificar" in sys.argv:
        if not arq.exists() or arq.read_text(encoding="utf-8") != texto:
            velhos.append(arq.name)
    else:
        arq.write_text(texto, encoding="utf-8", newline="\n")
if velhos:
    sys.exit(f"desatualizado: {', '.join(velhos)}. Rode python ferramentas/gerar_catalogo.py")
print(f"{len(pt)} componentes, {prontos} em Rust")
