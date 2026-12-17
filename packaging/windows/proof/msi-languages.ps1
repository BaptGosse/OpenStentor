# The first pages of the MSI in each of the nine languages, chosen by the language number.
param([string] $Msi)
. "$PSScriptRoot\lib.ps1"
$languages = [ordered]@{ en = 1033; fr = 1036; de = 1031; es = 3082; it = 1040; nl = 1043; ru = 1049; zh = 2052; da = 1030 }
foreach ($code in $languages.Keys) {
    $id = $languages[$code]
    $arguments = "/i `"$Msi`" TRANSFORMS=:$id /l*v `"$Logs\lang-$code.log`""
    Start-Process msiexec.exe -ArgumentList $arguments
    Start-Sleep -Seconds 4
    $w = Find-Window 'OpenStentor' 40
    if ($w -eq [IntPtr]::Zero) { Write-Host "no window in $code"; continue }
    Take-Shot "lang-$code-1-welcome" $w
    Dump-Texts $w "lang-$code-1-welcome"
    Click $w '^(&)?(Next|Suivant|Weiter|Siguiente|Avanti|Volgende|Далее|下一步|Næste)' | Out-Null
    Start-Sleep -Seconds 2
    $w = Find-Window 'OpenStentor' 20
    Click $w '(accept|accepte|akzeptiere|acepto|accetto|accepteer|принимаю|接受|accepterer)' | Out-Null
    Start-Sleep -Seconds 1
    Click $w '^(&)?(Next|Suivant|Weiter|Siguiente|Avanti|Volgende|Далее|下一步|Næste)' | Out-Null
    Start-Sleep -Seconds 2
    $w = Find-Window 'OpenStentor' 20
    Take-Shot "lang-$code-2-options" $w
    Dump-Texts $w "lang-$code-2-options"
    Get-Process msiexec -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Stop-Process -Force
    Start-Sleep -Seconds 3
}
