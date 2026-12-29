# Roda todas as verificações do projeto, em paralelo. Use antes de dar uma tarefa por concluída.
Set-Location (Join-Path $PSScriptRoot '..')

$passos = [ordered]@{
    'formatação'   = 'cargo fmt --all --check'
    'clippy'       = 'cargo clippy --workspace --all-targets --quiet -- -D warnings'
    'testes'       = 'cargo test --workspace --quiet'
    'catálogo'     = 'python ferramentas/gerar_catalogo.py --verificar'
    'dependências' = 'cargo deny --log-level error check bans licenses sources'
}
$falhas = $passos.GetEnumerator() | ForEach-Object -ThrottleLimit 5 -Parallel {
    $saida = Invoke-Expression "$($_.Value) 2>&1"
    if ($LASTEXITCODE -eq 0) { Write-Host "ok      $($_.Key)" }
    else { Write-Host "FALHOU  $($_.Key)`n$($saida | Out-String)"; $_.Key }
}
exit [int][bool]$falhas
