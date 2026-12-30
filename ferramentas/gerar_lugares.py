"""Gera crates/lugares/dados/cidades.bin, a base de cidades do mapa, que vai dentro do app.

Fonte: o Geolocation.dat do ExifTool, que é um resumo do geonames.org (CC BY 4.0): só dados,
nenhum código. Os nomes de países em português saem do ICU do Windows.

    python ferramentas/gerar_lugares.py [caminho do Geolocation.dat]

Formato (little-endian): u32 cidades, u16 países, u16 regiões; depois, por cidade, da mais
populosa para a menos: i24 latitude e i24 longitude (fração de 2^23 de 90 e de 180 graus),
u8 país, u16 região, u8 população (8 * log2), u24 início e u8 tamanho do nome; depois os
países e as regiões, um texto por linha; e os nomes das cidades, emendados.
"""
import ctypes, math, struct, sys, unicodedata
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
ORIGEM = Path(sys.argv[1]) if len(sys.argv) > 1 else RAIZ / "referencia/exiftool/lib/Image/ExifTool/Geolocation.dat"
DESTINO = RAIZ / "crates/lugares/dados/cidades.bin"


# A base traz estes em inglês. Só os que quem lê em português estranharia.
REGIOES = {("BR", "Federal District"): "Distrito Federal", ("PT", "Lisbon"): "Lisboa"}
CIDADES = {
    ("PT", "Lisbon"): "Lisboa", ("GB", "London"): "Londres", ("US", "New York City"): "Nova York",
    ("IT", "Rome"): "Roma", ("IT", "Milan"): "Milão", ("IT", "Venice"): "Veneza", ("IT", "Florence"): "Florença",
    ("IT", "Turin"): "Turim", ("IT", "Naples"): "Nápoles", ("DE", "Berlin"): "Berlim", ("DE", "Munich"): "Munique",
    ("DE", "Hamburg"): "Hamburgo", ("DE", "Frankfurt am Main"): "Frankfurt", ("DE", "Köln"): "Colônia",
    ("ES", "Madrid"): "Madri", ("ES", "Sevilla"): "Sevilha", ("BE", "Brussels"): "Bruxelas", ("NL", "Amsterdam"): "Amsterdã",
    ("CH", "Zürich"): "Zurique", ("CH", "Genève"): "Genebra", ("AT", "Vienna"): "Viena", ("CZ", "Prague"): "Praga",
    ("PL", "Warsaw"): "Varsóvia", ("DK", "Copenhagen"): "Copenhague", ("SE", "Stockholm"): "Estocolmo",
    ("GR", "Athens"): "Atenas", ("RU", "Moscow"): "Moscou", ("TR", "Istanbul"): "Istambul",
    ("IL", "Jerusalem"): "Jerusalém", ("JP", "Tokyo"): "Tóquio", ("CN", "Beijing"): "Pequim", ("CN", "Shanghai"): "Xangai",
    ("KR", "Seoul"): "Seul", ("SG", "Singapore"): "Singapura", ("MX", "Mexico City"): "Cidade do México",
    ("UY", "Montevideo"): "Montevidéu", ("PY", "Asunción"): "Assunção",
    ("PA", "Panamá"): "Cidade do Panamá", ("ZA", "Cape Town"): "Cidade do Cabo",
}


def pais_em_portugues(codigo, original):
    icu = ctypes.WinDLL("icu.dll")
    destino, erro = ctypes.create_unicode_buffer(128), ctypes.c_int(0)
    icu.uloc_getDisplayCountry(f"und_{codigo}".encode(), b"pt_BR", destino, 128, ctypes.byref(erro))
    nome = destino.value
    return original if erro.value > 0 or nome in ("", codigo) else nome


def so_municipios(cidades, paises, _, municipios):
    """No Brasil, bairros e distritos vêm como cidades, e "Botafogo" no lugar de "Rio de
    Janeiro" confundiria. Onde há a sede do município, os outros lugares dele saem."""
    simples = lambda t: "".join(c for c in unicodedata.normalize("NFD", t.lower()) if c.isalnum())
    brasil = next(i for i, p in enumerate(paises) if p.startswith("BR"))
    grupos = {}
    for c in cidades:
        if c[2] == brasil:
            grupos.setdefault((c[3], c[7]), []).append(c)
    fora = set()
    for (_, municipio), lugares in grupos.items():
        nome = simples(municipios[municipio])
        sedes = [c for c in lugares if nome and simples(c[5]) == nome]
        if sedes:
            sede = max(sedes, key=lambda c: c[4])
            fora.update(id(c) for c in lugares if c is not sede)
    return [c for c in cidades if id(c) not in fora]


def ler(dados):
    cabecalho, _, resto = dados.split(b"\n", 2)
    assert cabecalho.startswith(b"Geolocation1.03\t"), cabecalho
    total, pos, cidades = int(cabecalho.split(b"\t")[1]), 0, []
    for _ in range(total):
        lat, baixos, lon, pais, pop, regiao = struct.unpack_from(">HBHBBH", resto, pos)
        fim = resto.index(b"\n", pos + 13)
        nome = resto[pos + 13 : fim].decode("utf-8")
        latitude = ((lat << 4) | (baixos >> 4)) * 180 / 0x100000 - 90
        longitude = ((lon << 4) | (baixos & 15)) * 360 / 0x100000 - 180
        populacao = float(f"{pop & 15}.{regiao >> 12}e{pop >> 4}")
        cidades.append((latitude, longitude, pais, regiao & 0xFFF, populacao, nome, resto[pos + 12] & 0x3F, struct.unpack_from(">H", resto, pos + 9)[0]))
        pos = fim + 1
    listas = []
    for marca in (1, 2, 3):
        assert resto[pos : pos + 5] == bytes([0, 0, 0, 0, marca]), (marca, resto[pos : pos + 8])
        fim = resto.index(bytes([0, 0, 0, 0, marca + 1]), pos + 5)
        listas.append(resto[pos + 5 : fim].decode("utf-8").removeprefix("\n").removesuffix("\n").split("\n"))
        pos = fim
    tipos = [t.split(b" ")[0] for t in resto[resto.index(bytes([0, 0, 0, 0, 5]), pos) + 5 :].removeprefix(b"\n").split(b"\n")]
    # PPLX é bairro: "Sé" no lugar de "São Paulo" confundiria.
    cidades = [c for c in cidades if tipos[c[6]] != b"PPLX"]
    return [c[:6] for c in so_municipios(cidades, *listas)], *listas[:2]


def main():
    cidades, paises, regioes = ler(ORIGEM.read_bytes())
    codigos = [p[:2] for p in paises]
    # Uma região traduzida entra no fim da lista: o nome original pode ser de outro país também.
    traduzidas = {}
    for i, (latitude, longitude, pais, regiao, populacao, nome) in enumerate(cidades):
        chave = (codigos[pais], regioes[regiao])
        if chave in REGIOES:
            if chave not in traduzidas:
                traduzidas[chave] = len(regioes)
                regioes.append(REGIOES[chave])
            regiao = traduzidas[chave]
        if populacao >= 100_000:
            nome = CIDADES.get((codigos[pais], nome), nome)
        cidades[i] = (latitude, longitude, pais, regiao, populacao, nome)
    cidades.sort(key=lambda c: (-c[4], c[5], c[0], c[1]))
    paises = [pais_em_portugues(p[:2], p[2:]) for p in paises]
    assert len(paises) <= 256
    saida, nomes = bytearray(struct.pack("<IHH", len(cidades), len(paises), len(regioes))), bytearray()
    for latitude, longitude, pais, regiao, populacao, nome in cidades:
        texto = nome.encode("utf-8")
        i24 = lambda fracao: max(-(1 << 23), min((1 << 23) - 1, round(fracao * (1 << 23)))).to_bytes(3, "little", signed=True)
        saida += i24(latitude / 90) + i24(longitude / 180)
        saida += struct.pack("<BHB", pais, regiao, round(8 * math.log2(max(populacao, 1))))
        saida += len(nomes).to_bytes(3, "little") + bytes([len(texto)])
        nomes += texto
    saida += "".join(t + "\n" for t in paises + regioes).encode("utf-8") + nomes
    DESTINO.parent.mkdir(parents=True, exist_ok=True)
    DESTINO.write_bytes(saida)
    print(f"{len(cidades)} cidades, {len(paises)} países, {len(regioes)} regiões: {len(saida)} bytes")


if __name__ == "__main__":
    main()
