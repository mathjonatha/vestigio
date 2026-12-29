"""Gera os bindings Rust do CUI a partir de vendor/cui/api.json.

Saídas (não editar à mão):
  crates/cui-sys/src/gerado.rs    tipos, constantes e funções
  crates/cui-sys/src/layout.c     tamanho e offsets medidos pelo compilador C
  crates/cui-sys/tests/layout.rs  confere que o Rust enxerga os mesmos números

Uso: python ferramentas/gerar_ffi.py
"""
import json
import pathlib
import re

RAIZ = pathlib.Path(__file__).resolve().parent.parent
CUI = RAIZ / "vendor/cui"
SYS = RAIZ / "crates/cui-sys"
API = json.loads((CUI / "api.json").read_text(encoding="utf-8"))
HEADERS = ["cui.h", "cui_app.h", "cui_render.h"]
TEXTO_H = "\n".join((CUI / "include/cui" / h).read_text(encoding="utf-8") for h in HEADERS)

PRIMITIVOS = {
    "void": "c_void", "bool": "bool", "char": "c_char", "int": "c_int", "unsigned": "c_uint", "unsigned char": "u8",
    "unsigned long": "c_ulong", "float": "f32", "double": "f64", "size_t": "usize",
    "int64_t": "i64", "uint64_t": "u64", "uint32_t": "u32", "uint16_t": "u16", "uint8_t": "u8",
    "uintptr_t": "usize",
}
RESERVADAS = {"type", "move", "loop", "ref", "in", "match", "where", "use", "box", "fn", "mod", "self", "final", "priv", "impl", "as"}
AVISO = "GERADO por ferramentas/gerar_ffi.py a partir de vendor/cui/api.json. NÃO EDITAR."

constantes = {k: v["value"] for k, v in API["constants"].items()}
for e in list(API["enums"].values()) + API["unnamed_enums"]:
    for v in e["values"]:
        constantes[v["name"]] = v["value"]


def nome(n):
    return f"r#{n}" if n in RESERVADAS else n


def separar(params):
    """Separa os parâmetros nas vírgulas de fora dos parênteses."""
    partes, nivel, atual = [], 0, ""
    for c in params:
        nivel += (c == "(") - (c == ")")
        if c == "," and nivel == 0:
            partes.append(atual)
            atual = ""
        else:
            atual += c
    return [p.strip() for p in partes + [atual] if p.strip() and p.strip() != "void"]


def tipo_param(p):
    """Tipo de 'const char *utf8': tira o nome do parâmetro."""
    m = re.fullmatch(r"(.*?[\s*])([a-z_]\w*)", p)
    base = m[1].strip() if m and m[1].strip() not in ("const", "unsigned", "struct") else p
    return tipo(base)


def tipo(t):
    t = t.strip()
    if t.startswith("unsigned flag"):  # o exportador inclui o nome do parâmetro neste caso
        return "c_uint"
    if m := re.fullmatch(r"(.+?)\s*\(\*\)\((.*)\)", t):
        ret, args = tipo(m[1]) if m[1].strip() != "void" else None, separar(m[2])
        seta = f" -> {ret}" if ret else ""
        return f"Option<unsafe extern \"C\" fn({', '.join(map(tipo_param, args))}){seta}>"
    if m := re.fullmatch(r"([^\[]+)((?:\[\w+\])+)", t):
        r = tipo(m[1])
        for dim in reversed(re.findall(r"\[(\w+)\]", m[2])):
            r = f"[{r}; {dim if dim.isdigit() else constantes[dim]}]"
        return r
    if t.endswith("*const"):
        return "*mut " + tipo(t[:-6]) if not t.startswith("const") else "*const " + tipo(t[:-6])
    if t.endswith("*"):
        dentro = t[:-1].strip()
        const = dentro.endswith("*const") or (dentro.startswith("const ") and "*" not in dentro)
        return ("*const " if const else "*mut ") + tipo(dentro)
    t = re.sub(r"\bconst\b", "", t).strip()
    if t in PRIMITIVOS:
        return PRIMITIVOS[t]
    if not t.startswith("cui_"):
        raise SystemExit(f"tipo desconhecido: {t!r}")
    return t


def tem_reserva(struct):
    """As structs de opções começam com 'int _', que o JSON omite."""
    return re.search(r"typedef struct " + struct + r"\s*\{\s*(?:/\*.*?\*/\s*)?int _;", TEXTO_H, re.S) is not None


rs = [f"// {AVISO}", f"// CUI {API['cui_version']} (MIT, ver vendor/cui/LICENSE)", "",
      "use core::ffi::{c_char, c_int, c_uint, c_ulong, c_void};", ""]

for n, t in API["typedefs"].items():
    if t["kind"] == "opaque":
        rs += ["#[repr(C)]", f"pub struct {n} {{", "    _privado: [u8; 0],", "}"]
    elif t["kind"] == "alias":
        rs.append(f"pub type {n} = {tipo(t['type'])};")
    else:
        rs.append(f"pub type {n} = {tipo(t['type'])};")
rs.append("")

for n, e in API["enums"].items():
    rs.append(f"pub type {n} = c_int;")
    rs += [f"pub const {v['name']}: {n} = {v['value']};" for v in e["values"]]
for e in API["unnamed_enums"]:
    rs += [f"pub const {v['name']}: c_int = {v['value']};" for v in e["values"]]
rs += [f"pub const {n}: c_int = {c['value']};" for n, c in API["constants"].items()]
rs.append("")

for i in API["icons"]:
    rs.append(f"pub const {i['name']}: &core::ffi::CStr = c\"\\u{{{i['codepoint']:x}}}\";")
rs.append("")

structs = {**API["opts_structs"], **API["data_structs"]}
for n, s in structs.items():
    rs += ["#[repr(C)]", "#[derive(Clone, Copy)]", f"pub struct {n} {{"]
    if tem_reserva(n):
        rs.append("    pub _reservado: c_int,")
    rs += [f"    pub {nome(f['name'])}: {tipo(f['type'])}," for f in s["fields"]]
    # Todo campo é número, ponteiro, bool ou Option<fn>: zero é válido em todos.
    rs += ["}", f"impl Default for {n} {{", "    fn default() -> Self {",
           "        // SAFETY: todos os campos aceitam o padrão de bits zero.",
           "        unsafe { core::mem::zeroed() }", "    }", "}"]
rs.append("")

rs.append('unsafe extern "C" {')
omitidas = []
for n, f in API["functions"].items():
    if any("va_list" in p["type"] for p in f["params"]):
        omitidas.append(n)
        continue
    args = [f"{nome(p['name'])}: {tipo(p['type'])}" for p in f["params"]]
    if f["variadic"]:
        args.append("...")
    ret = "" if f["returns"] == "void" else f" -> {tipo(f['returns'])}"
    rs.append(f"    pub fn {n}({', '.join(args)}){ret};")
rs += ["}", ""]
(SYS / "src/gerado.rs").write_text("\n".join(rs), encoding="utf-8", newline="\n")

c = [f"/* {AVISO} */", "#include <stddef.h>", '#include "cui/cui.h"', '#include "cui/cui_app.h"', '#include "cui/cui_render.h"', "",
     "const size_t cui_rs_layout[] = {"]
linhas = []
for n, s in structs.items():
    c.append(f"    sizeof({n}),")
    linhas.append(f'    ("{n}", size_of::<{n}>()),')
    for f in s["fields"]:
        c.append(f"    offsetof({n}, {f['name']}),")
        linhas.append(f'    ("{n}.{f["name"]}", offset_of!({n}, {nome(f["name"])})),')
c += ["};", "const size_t cui_rs_layout_total = sizeof cui_rs_layout / sizeof cui_rs_layout[0];", ""]
(SYS / "src/layout.c").write_text("\n".join(c), encoding="utf-8", newline="\n")

teste = [f"// {AVISO}", "// Compara tamanho e offsets de cada struct com os medidos pelo compilador C.", "",
         "#![cfg_attr(rustfmt, rustfmt_skip)]", "", "use core::mem::{offset_of, size_of};", "use cui_sys::*;", "", 'unsafe extern "C" {',
         "    static cui_rs_layout: [usize; 0];", "    static cui_rs_layout_total: usize;", "}", "",
         f"static RUST: [(&str, usize); {len(linhas)}] = [", *linhas, "];", "",
         "#[test]", "fn structs_iguais_as_do_c() {",
         "    // SAFETY: os símbolos vêm de src/layout.c, gerado junto com este teste.",
         "    let c = unsafe { core::slice::from_raw_parts((&raw const cui_rs_layout).cast::<usize>(), cui_rs_layout_total) };",
         "    assert_eq!(c.len(), RUST.len());",
         "    let erros: Vec<_> = RUST.iter().zip(c).filter(|((_, r), c)| r != *c).collect();",
         '    assert!(erros.is_empty(), "layout diferente: {erros:?}");', "}", ""]
(SYS / "tests/layout.rs").write_text("\n".join(teste), encoding="utf-8", newline="\n")

print(f"{len(API['functions']) - len(omitidas)} funções, {len(structs)} structs, {len(API['icons'])} ícones; "
      f"omitidas (va_list): {', '.join(omitidas)}")
