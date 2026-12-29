"""Geradores de figuras para os testes: QR (versões 1 a 4, nível L), Code39, PNG e texto desenhado pelo Windows."""
import struct, zlib, subprocess
def png(linhas):  # lista de listas de 0..255 (cinza)
    def chunk(t, c): return struct.pack(">I", len(c)) + t + c + struct.pack(">I", zlib.crc32(t + c))
    h, w = len(linhas), len(linhas[0])
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 0, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(b"".join(b"\0" + bytes(l) for l in linhas))) + chunk(b"IEND", b"")
EXP = [1] * 512; LOG = [0] * 256; x = 1
for i in range(255):
    EXP[i] = x; LOG[x] = i; x <<= 1
    if x & 256: x ^= 0x11D
for i in range(255, 512): EXP[i] = EXP[i - 255]
def rs(dados, n):
    g = [1]
    for i in range(n):
        novo = [0] * (len(g) + 1)
        for j, c in enumerate(g):
            novo[j] ^= c
            if c: novo[j + 1] ^= EXP[LOG[c] + i]
        g = novo
    r = list(dados) + [0] * n
    for i in range(len(dados)):
        f = r[i]
        if f:
            for j, c in enumerate(g):
                if c: r[i + j] ^= EXP[LOG[c] + LOG[f]]
    return r[len(dados):]
def qr(texto):
    b = texto.encode()
    for v, (cap, ecc) in enumerate([(19, 7), (34, 10), (55, 15), (80, 20)], 1):
        if len(b) + 2 <= cap: break
    else: raise ValueError("grande demais")
    bits = "0100" + format(len(b), "08b") + "".join(format(x, "08b") for x in b) + "0000"
    bits = bits[:cap * 8]; bits += "0" * (-len(bits) % 8)
    d = [int(bits[i:i + 8], 2) for i in range(0, len(bits), 8)]; i = 0
    while len(d) < cap: d.append((236, 17)[i % 2]); i += 1
    cw = d + rs(d, ecc); n = 17 + 4 * v
    m = [[None] * n for _ in range(n)]
    def set_(r, c, val):
        if 0 <= r < n and 0 <= c < n: m[r][c] = val
    for r0, c0 in ((0, 0), (0, n - 7), (n - 7, 0)):
        for r in range(-1, 8):
            for c in range(-1, 8):
                set_(r0 + r, c0 + c, int(0 <= r <= 6 and 0 <= c <= 6 and (r in (0, 6) or c in (0, 6) or (2 <= r <= 4 and 2 <= c <= 4))))
    if v > 1:
        a = n - 7
        for r in range(-2, 3):
            for c in range(-2, 3): set_(a + r, a + c, int(max(abs(r), abs(c)) != 1))
    for i in range(8, n - 8): m[6][i] = m[i][6] = int(i % 2 == 0)
    fmt = "111011111000100"
    p1 = [(8, 0), (8, 1), (8, 2), (8, 3), (8, 4), (8, 5), (8, 7), (8, 8), (7, 8), (5, 8), (4, 8), (3, 8), (2, 8), (1, 8), (0, 8)]
    p2 = [(n - 1, 8), (n - 2, 8), (n - 3, 8), (n - 4, 8), (n - 5, 8), (n - 6, 8), (n - 7, 8), (8, n - 8), (8, n - 7), (8, n - 6), (8, n - 5), (8, n - 4), (8, n - 3), (8, n - 2), (8, n - 1)]
    for k, ch in enumerate(fmt):
        for r, c in (p1[k], p2[k]): m[r][c] = int(ch)
    m[n - 8][8] = 1
    fluxo = "".join(format(x, "08b") for x in cw); k = 0; col = n - 1; sobe = True
    while col > 0:
        if col == 6: col -= 1
        for r in (range(n - 1, -1, -1) if sobe else range(n)):
            for c in (col, col - 1):
                if m[r][c] is None:
                    bit = int(fluxo[k]) if k < len(fluxo) else 0; k += 1
                    m[r][c] = bit ^ int((r + c) % 2 == 0)
        col -= 2; sobe = not sobe
    return m
def qr_png(texto, escala=8):
    m = qr(texto); n = len(m); q = 4
    return png([[0 if (q <= y // escala < n + q and q <= x // escala < n + q and m[y // escala - q][x // escala - q]) else 255 for x in range((n + 2 * q) * escala)] for y in range((n + 2 * q) * escala)])
C39 = {"*": "010010100", "A": "100001001", "B": "001001001", "K": "100000011", "Q": "000000111", "Z": "011010000", "R": "100000110", "C": "101001000", "O": "100010010", "D": "000011001"}
def code39_png(texto):
    linha = [255] * 40
    for ch in "*" + texto + "*":
        for i, w in enumerate(C39[ch]):
            linha += [0 if i % 2 == 0 else 255] * (9 if w == "1" else 3)
        linha += [255] * 3
    linha += [255] * 40
    return png([linha] * 120)
def texto_png(destino, linhas, formato="Png"):
    esc = "; ".join(f"$g.DrawString('{t}', $f, [System.Drawing.Brushes]::Black, 40, {40 + i * 90})" for i, t in enumerate(linhas))
    ps = (f"Add-Type -AssemblyName System.Drawing; $b = New-Object System.Drawing.Bitmap 1400,{100 + 90 * len(linhas)}; $g = [System.Drawing.Graphics]::FromImage($b); $g.Clear([System.Drawing.Color]::White); "
          f"$f = New-Object System.Drawing.Font 'Arial',40; {esc}; $b.Save('{destino}', [System.Drawing.Imaging.ImageFormat]::{formato}); $g.Dispose(); $b.Dispose()")
    subprocess.run(["powershell", "-NoProfile", "-Command", ps], check=True, capture_output=True)
