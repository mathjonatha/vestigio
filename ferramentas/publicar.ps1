# Publica no GitHub a versão que está no Cargo.toml.
#   pwsh ferramentas/publicar.ps1 'Frase curta do que mudou' 'Outra frase'
param([Parameter(Mandatory, ValueFromRemainingArguments)][string[]]$Novidades)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
$chave = Join-Path $HOME '.vestigio/chave-de-atualizacao.key'
if (-not (Test-Path $chave)) { throw "Falta a chave de assinatura em $chave" }
if (git status --porcelain) { throw 'Há mudanças sem commit.' }

$alvo = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
$versao = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).packages.Where({ $_.name -eq 'app' })[0].version
if (gh release view "v$versao" 2>$null) { throw "A versão $versao já foi publicada: suba o número no Cargo.toml." }

cargo build --release -p app -p atualizacao
if ($LASTEXITCODE) { throw 'A compilação falhou.' }
$pasta = Join-Path $alvo "publicar-$versao"
New-Item -ItemType Directory -Force $pasta | Out-Null
Copy-Item (Join-Path $alvo 'release/vestigio.exe') $pasta -Force
& (Join-Path $alvo 'release/assinar.exe') versao $chave (Join-Path $pasta 'vestigio.exe') $pasta @Novidades
if ($LASTEXITCODE) { throw 'A assinatura falhou.' }

# O instalador é o próprio app com outro nome (ver crates/instalacao).
Copy-Item (Join-Path $pasta 'vestigio.exe') (Join-Path $pasta 'Vestigio-instalador.exe') -Force

$notas = ($Novidades | ForEach-Object { "- $_" }) -join "`n"
# O manifesto vai por último: antes dele, ninguém procura esta versão.
gh release create "v$versao" --title "Vestígio $versao" --notes $notas --draft (Join-Path $pasta 'Vestigio-instalador.exe') (Join-Path $pasta 'vestigio.exe') (Join-Path $pasta 'versao.json') (Join-Path $pasta 'versao.json.sig')
if ($LASTEXITCODE) { throw 'O envio falhou.' }
gh release edit "v$versao" --draft=false --latest
