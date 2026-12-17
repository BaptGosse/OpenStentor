# The one-file installer: silent, then page by page, then removal through the MSI it installed.
param([string] $Setup)
. "$PSScriptRoot\lib.ps1"
$failed = $false
function Check([bool] $Condition, [string] $What) {
    if ($Condition) { Write-Host "OK: $What" } else { Write-Host "FAILED: $What"; $script:failed = $true }
}
function Page([string] $Name) {
    Start-Sleep -Seconds 2
    $window = Find-Window 'OpenStentor' 40
    if ($window -eq [IntPtr]::Zero) { throw "no window for $Name" }
    Take-Shot "setup-$Name" $window
    Dump-Texts $window "setup-$Name"
    return $window
}

Write-Host '== Silent'
$process = Start-Process $Setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$Logs\setup-silent.log`"" -Wait -PassThru
Write-Host "setup exit code $($process.ExitCode)"
Check ($process.ExitCode -eq 0) 'silent setup ends well'
Check (Test-Path "$env:ProgramFiles\OpenStentor\OpenStentor.exe") 'program installed'
$entries = @(Programs '*OpenStentor*')
$entries | Format-List
Check ($entries.Count -eq 1) 'one entry in Installed apps, the setup leaves none of its own'
& "$env:ProgramFiles\OpenStentor\bin\openstentor.exe" --version | Tee-Object (Join-Path $Logs 'version-setup.txt')
Get-WmiObject Win32_Product -Filter "Name='OpenStentor'" -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "product code $($_.IdentifyingNumber)" }
$code = $entries[0].PSChildName
$removed = Start-Process msiexec.exe -ArgumentList "/x $code /qn /l*v `"$Logs\setup-remove.log`"" -Wait -PassThru
Check ($removed.ExitCode -eq 0 -or $removed.ExitCode -eq 3010) 'removed through Installed apps'
Leftovers 'the removal of the setup'

Write-Host '== Wizard'
Start-Process $Setup
$w = Page '01-welcome'
Click $w '^Next' | Out-Null
$w = Page '02-licence'
Click $w 'accept' | Out-Null
Start-Sleep -Seconds 1
$w = Page '03-licence-accepted'
Click $w '^Next' | Out-Null
$w = Page '04-folder'
Click $w '^Next' | Out-Null
$w = Page '05-shortcuts'
Keys $w '{DOWN} '
$w = Page '06-shortcuts-desktop-ticked'
Click $w '^Next' | Out-Null
$w = Page '07-ready'
Click $w '^Install' | Out-Null
Start-Sleep -Seconds 1
$w = Find-Window 'OpenStentor' 5
if ($w -ne [IntPtr]::Zero) { Take-Shot 'setup-08-installing' $w }
$end = (Get-Date).AddSeconds(240)
do {
    Start-Sleep -Seconds 2
    $w = Find-Window 'OpenStentor' 5
    $done = ($w -ne [IntPtr]::Zero) -and (@(Controls $w | Where-Object { $_.Text -match '^Finish' -and $_.Visible }).Count -gt 0)
} while (-not $done -and (Get-Date) -lt $end)
$w = Page '09-finished'
Click $w '^Finish' | Out-Null
Start-Sleep -Seconds 8
Write-Host "OpenStentor running: $([bool](Get-Process OpenStentor -ErrorAction SilentlyContinue))"
Take-Shot 'setup-10-program-opened'
Get-Process OpenStentor -ErrorAction SilentlyContinue | Stop-Process -Force
Check (Test-Path "$env:PUBLIC\Desktop\OpenStentor.lnk") 'desktop shortcut asked in the wizard'
$code = (Programs '*OpenStentor*')[0].PSChildName
Start-Process msiexec.exe -ArgumentList "/x $code /qn" -Wait | Out-Null
Leftovers 'the removal after the wizard'
if ($failed) { exit 1 }
