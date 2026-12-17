# The program itself on Windows: does it open its window and stay open, and can it draw its own picture.
param([string] $Msi)
. "$PSScriptRoot\lib.ps1"
$failed = $false
function Check([bool] $Condition, [string] $What) {
    if ($Condition) { Write-Host "OK: $What" } else { Write-Host "FAILED: $What"; $script:failed = $true }
}

$code = Msi "/i `"$Msi`" /qn" 'app-install.log'
Check ($code -eq 0 -or $code -eq 3010) 'installed'
$program = "$env:ProgramFiles\OpenStentor\OpenStentor.exe"
$command = "$env:ProgramFiles\OpenStentor\bin\openstentor.exe"

& $command --version | Tee-Object (Join-Path $Logs 'version-app.txt')
Check ($LASTEXITCODE -eq 0) 'openstentor --version'

$picture = Join-Path $Shots 'app-own-picture.png'
$process = Start-Process $command -ArgumentList '--demo', '--page', 'console', '--size', '1280x800', '--screenshot', "`"$picture`"" -PassThru -Wait -RedirectStandardError (Join-Path $Logs 'app-own-picture-stderr.txt') -RedirectStandardOutput (Join-Path $Logs 'app-own-picture-stdout.txt')
Write-Host "openstentor --demo --screenshot: exit code $($process.ExitCode)"
Check ($process.ExitCode -eq 0) 'the program draws its own picture'
Check ((Test-Path $picture) -and (Get-Item $picture).Length -gt 5000) 'the picture exists'

try { Run-Demo $program 'app-window-demo' } catch { Write-Host "FAILED: $_"; $failed = $true }
try { Run-Demo $command 'app-window-demo-console' } catch { Write-Host "FAILED: $_"; $failed = $true }
Msi "/x `"$Msi`" /qn" 'app-remove.log' | Out-Null
if ($failed) { exit 1 }
