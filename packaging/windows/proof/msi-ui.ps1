# The wizard of the MSI, page by page, then the program it opens.
param([string] $Msi, [string] $Prefix = 'msi')
. "$PSScriptRoot\lib.ps1"
$title = 'OpenStentor'

function Page([string] $Name) {
    Start-Sleep -Seconds 2
    $window = Find-Window $title 30
    if ($window -eq [IntPtr]::Zero) { throw "no window for $Name" }
    Take-Shot "$Prefix-$Name" $window
    Dump-Texts $window "$Prefix-$Name"
    return $window
}

Close-Wizards
Start-Process msiexec.exe -ArgumentList "/i `"$Msi`" /l*v `"$Logs\$Prefix-ui.log`""
Wait-Ready $title | Out-Null
$w = Page '01-welcome'
Click $w '^Next' | Out-Null
$w = Page '02-licence'
Click $w 'accept' | Out-Null
$w = Page '03-licence-accepted'
Click $w '^Next' | Out-Null
$w = Page '04-options'
Click $w 'desktop' | Out-Null
$w = Page '05-options-desktop-ticked'
Click $w '^Next' | Out-Null
$w = Page '06-ready'
Click $w '^Install' | Out-Null
Start-Sleep -Seconds 1
$w = Find-Window $title 10
if ($w -ne [IntPtr]::Zero) { Take-Shot "$Prefix-07-progress" $w }
$end = (Get-Date).AddSeconds(180)
do {
    Start-Sleep -Seconds 2
    $w = Find-Window $title 5
    $done = ($w -ne [IntPtr]::Zero) -and (@(Controls $w | Where-Object { $_.Text -match '^Finish' -and $_.Visible }).Count -gt 0)
} while (-not $done -and (Get-Date) -lt $end)
$w = Page '08-finished'
Click $w '^Finish' | Out-Null
Start-Sleep -Seconds 8
Write-Host "OpenStentor running: $([bool](Get-Process OpenStentor -ErrorAction SilentlyContinue))"
Take-Shot "$Prefix-09-program-opened"
Get-Process OpenStentor -ErrorAction SilentlyContinue | Stop-Process -Force
Write-Host "Desktop shortcut present: $(Test-Path "$env:PUBLIC\Desktop\OpenStentor.lnk")"
Msi "/x `"$Msi`" /qn" "$Prefix-remove.log" | Out-Null
