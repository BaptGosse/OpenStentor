# The portable program: opened from a folder of its own, it makes OpenStentor-data beside itself and
# leaves nothing new in %APPDATA%, %LOCALAPPDATA% and the registry of the user.
param([string] $Portable)
. "$PSScriptRoot\lib.ps1"
$failed = $false
function Check([bool] $Condition, [string] $What) {
    if ($Condition) { Write-Host "OK: $What" } else { Write-Host "FAILED: $What"; $script:failed = $true }
}

function Traces() {
    $found = @()
    foreach ($root in $env:APPDATA, $env:LOCALAPPDATA) {
        $found += Get-ChildItem -LiteralPath $root -Recurse -Depth 3 -Force -ErrorAction SilentlyContinue |
            Where-Object { $_.Name -like '*openstentor*' } | ForEach-Object { $_.FullName }
    }
    $keys = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run', 'HKCU:\Software\Classes\AppUserModelId'
    foreach ($key in $keys) {
        $found += Get-ChildItem -LiteralPath $key -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -like '*OpenStentor*' } | ForEach-Object { $_.Name }
        $found += (Get-ItemProperty -LiteralPath $key -ErrorAction SilentlyContinue).PSObject.Properties | Where-Object { $_.Name -like '*OpenStentor*' } | ForEach-Object { "$key $($_.Name)" }
    }
    $found | Sort-Object -Unique
}

$folder = Join-Path $PWD 'portable-proof\stick'
New-Item -ItemType Directory -Force -Path $folder | Out-Null
$program = Join-Path $folder (Split-Path $Portable -Leaf)
Copy-Item -LiteralPath $Portable -Destination $program
Check (-not (Test-Path (Join-Path $folder 'OpenStentor-data'))) 'nothing is beside the program before it starts'
$before = @(Traces)
Write-Host "traces before: $($before.Count)"

try { Run-Demo $program 'portable-window-demo' } catch { Write-Host "FAILED: $_"; $failed = $true }

$data = Join-Path $folder 'OpenStentor-data'
Check (Test-Path -LiteralPath $data -PathType Container) 'OpenStentor-data appears beside the program'
Get-ChildItem -LiteralPath $data -Recurse -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "  data: $($_.FullName.Substring($folder.Length))" }
$after = @(Traces)
$new = @($after | Where-Object { $_ -notin $before })
$new | ForEach-Object { Write-Host "NEW trace: $_" }
Check ($new.Count -eq 0) 'nothing new in %APPDATA%, %LOCALAPPDATA% or the registry of the user'

Start-Process explorer.exe -ArgumentList "`"$folder`""
$window = Find-Window 'stick' 20
Start-Sleep -Seconds 2
Take-Shot 'portable-01-folder-beside' $window
Get-ChildItem -LiteralPath $folder | Format-Table Name, Length | Out-String | Write-Host
if ($failed) { exit 1 }
