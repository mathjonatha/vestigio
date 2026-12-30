"""Gera crates/exiftool/dados/exiftool.zip, o ExifTool que vai dentro do app.

Fonte: a instalação do pacote para Windows de Oliver Betz (https://oliverbetz.de), que junta
o ExifTool, o Perl do Strawberry Perl e um lançador. Para trocar de versão, instale a nova,
rode isto e depois os testes.

    python ferramentas/embutir_exiftool.py [pasta do ExifTool]

Só entra o que a leitura de metadados usa. Ficam de fora: traduções, base de cidades (o app
tem a dele), exemplos, testes do Perl e o desinstalador. As licenças vão todas.
"""
import os, re, subprocess, sys, zipfile
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
ORIGEM = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(os.environ["LOCALAPPDATA"]) / "Programs/ExifTool"
DESTINO = RAIZ / "crates/exiftool/dados/exiftool.zip"
FORA = re.compile(
    r"exiftool_files/(unins\d+\..*|Changes|\.pre-commit.*|build_geolocation|exiftool|selftest\.pl|windows_exiftool.*"
    r"|(arg|config|fmt)_files/.*|lib/(TAP|Test)/.*|lib/Image/ExifTool/(Lang/.*|Geolocation\.dat)|lib/.*\.pod)$"
)


def main():
    nomes = sorted(p.relative_to(ORIGEM).as_posix() for p in ORIGEM.rglob("*") if p.is_file())
    nomes = [n for n in nomes if not FORA.match(n)]
    for obrigatorio in ("ExifTool.exe", "exiftool_files/perl.exe", "exiftool_files/LICENSE", "exiftool_files/Licenses_Strawberry_Perl.zip"):
        assert obrigatorio in nomes, f"falta {obrigatorio} em {ORIGEM}"
    texto = (ORIGEM / "exiftool_files/exiftool.pl").read_text(encoding="latin-1")
    versao = re.search(r"\$version = '([\d.]+)'", texto).group(1)
    DESTINO.parent.mkdir(parents=True, exist_ok=True)
    total = 0
    with zipfile.ZipFile(DESTINO, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as pacote:
        for nome in nomes:
            # Sem a data do disco: os mesmos arquivos dão sempre o mesmo pacote.
            item = zipfile.ZipInfo(nome, (2000, 1, 1, 0, 0, 0))
            item.compress_type = zipfile.ZIP_DEFLATED
            dados = (ORIGEM / nome).read_bytes()
            total += len(dados)
            pacote.writestr(item, dados, compresslevel=9)
    (DESTINO.parent / "versao.txt").write_text(versao, encoding="ascii", newline="")
    print(f"ExifTool {versao}: {len(nomes)} arquivos, {total / 1e6:.1f} MB, {DESTINO.stat().st_size / 1e6:.1f} MB no pacote")


if __name__ == "__main__":
    main()
