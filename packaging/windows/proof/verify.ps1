# Green means seen: fails when a picture that must exist is missing.
param([string[]] $Names)
$missing = @($Names | Where-Object { -not (Test-Path (Join-Path $PWD "shots\$_.png")) })
$missing | ForEach-Object { Write-Host "MISSING picture: $_" }
Write-Host "pictures: $((Get-ChildItem shots -Filter *.png -ErrorAction SilentlyContinue).Count), missing: $($missing.Count)"
if ($missing.Count -gt 0) { exit 1 }
