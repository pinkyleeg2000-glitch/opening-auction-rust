# Arranca oa-server (si :3000 libre) y Tailscale Funnel (si tailscale esta en el PATH).
# Pensado para la tarea programada OpeningAuctionRust al iniciar sesion.
$ErrorActionPreference = "SilentlyContinue"
$root = Split-Path -Parent $PSScriptRoot

$listen = Get-NetTCPConnection -LocalPort 3000 -State Listen -ErrorAction SilentlyContinue
if (-not $listen) {
    $exe = Join-Path $root "target\debug\oa-server.exe"
    if (Test-Path $exe) {
        Start-Process -FilePath $exe -WorkingDirectory $root -WindowStyle Hidden
        Start-Sleep -Seconds 2
    }
}

$ts = Get-Command tailscale -ErrorAction SilentlyContinue
if ($ts) {
    & $ts.Source funnel status 2>$null | Out-Null
    if ($LASTEXITCODE -ne 0) {
        & $ts.Source funnel --bg 3000 2>$null | Out-Null
    }
}
