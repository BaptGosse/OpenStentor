# Silent installs of the MSI: upgrade over the published 0.1.0, removal that keeps the data, options.
param([string] $Msi, [string] $Published)
. "$PSScriptRoot\lib.ps1"
$failed = $false
function Check([bool] $Condition, [string] $What) {
    if ($Condition) { Write-Host "OK: $What" } else { Write-Host "FAILED: $What"; $script:failed = $true }
}

Write-Host '== Published 0.1.0'
Msi "/i `"$Published`" /qn" '01-published.log' | Out-Null
Programs '*OpenStentor*' | Format-List
Check ((Programs '*OpenStentor*').Count -eq 1) 'one entry for 0.1.0'

Write-Host '== Upgrade to the new MSI'
$code = Msi "/i `"$Msi`" /qn" '02-upgrade.log'
Check ($code -eq 0 -or $code -eq 3010) 'the upgrade ends well'
$entries = @(Programs '*OpenStentor*')
$entries | Format-List
Check ($entries.Count -eq 1) 'exactly one entry in Installed apps after the upgrade'
Check ($entries[0].DisplayVersion -ne '0.1.0') "the version changed: $($entries[0].DisplayVersion)"
Check (Test-Path "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\OpenStentor.lnk") 'Start menu shortcut'
$program = "$env:ProgramFiles\OpenStentor\bin\openstentor.exe"
Check (Test-Path $program) 'the command line program is there'
& $program --version | Tee-Object (Join-Path $Logs 'version-msi.txt')
try { Run-Demo "$env:ProgramFiles\OpenStentor\OpenStentor.exe" 'app-demo-msi' } catch { Write-Host "FAILED: $_"; $failed = $true }

Write-Host '== Removal keeps the shows'
$shows = "$env:APPDATA\openstentor\shows"
New-Item -ItemType Directory -Force $shows | Out-Null
Set-Content "$shows\proof.json" '{"name":"A show of the person"}'
$code = Msi "/x `"$Msi`" /qn" '03-remove.log'
Check ($code -eq 0 -or $code -eq 3010) 'the removal ends well'
Leftovers 'the removal'
Check (Test-Path "$shows\proof.json") 'the show of the person is still there'
Check (-not (Test-Path "$env:ProgramFiles\OpenStentor\OpenStentor.exe")) 'the program is gone'
Check ((Programs '*OpenStentor*').Count -eq 0) 'no entry left in Installed apps'

Write-Host '== Options of a silent install'
$code = Msi "/i `"$Msi`" /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER=`"C:\Tools\OpenStentor`"" '04-options.log'
Check (Test-Path 'C:\Tools\OpenStentor\OpenStentor.exe') 'another folder'
Check (Test-Path "$env:PUBLIC\Desktop\OpenStentor.lnk") 'desktop shortcut asked'
Check (-not (Test-Path "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\OpenStentor.lnk")) 'no Start menu shortcut asked'
Check (-not (([Environment]::GetEnvironmentVariable('Path', 'Machine') -split ';') -like '*OpenStentor*')) 'no command in PATH asked'
Write-Host '== Upgrade keeps the desktop shortcut'
Msi "/i `"$Msi`" /qn INSTALLFOLDER=`"C:\Tools\OpenStentor`"" '05-again.log' | Out-Null
Check (Test-Path "$env:PUBLIC\Desktop\OpenStentor.lnk") 'the desktop shortcut survives a second silent install'
Msi "/x `"$Msi`" /qn" '06-remove.log' | Out-Null
Leftovers 'the second removal'
Remove-Item "$shows\proof.json"
if ($failed) { exit 1 }
