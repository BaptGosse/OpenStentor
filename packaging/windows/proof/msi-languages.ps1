# The first pages of the MSI in each of the nine languages, chosen by the language number.
param([string] $Msi)
. "$PSScriptRoot\lib.ps1"
$languages = [ordered]@{ en = 1033; fr = 1036; de = 1031; es = 3082; it = 1040; nl = 1043; ru = 1049; zh = 2052; da = 1030 }
Close-Wizards
foreach ($code in $languages.Keys) {
    $id = $languages[$code]
    $transform = if ($code -eq 'en') { '' } else { "TRANSFORMS=:$id" }
    Start-Process msiexec.exe -ArgumentList "/i `"$Msi`" $transform /l*v `"$Logs\lang-$code.log`""
    $w = Wait-Ready 'OpenStentor'
    Start-Sleep -Seconds 1
    Take-Shot "lang-$code-1-welcome" $w
    Dump-Texts $w "lang-$code-1-welcome"
    Keys $w '{ENTER}'
    Start-Sleep -Seconds 2
    $w = Find-Window 'OpenStentor' 20
    Click-Label $w
    Start-Sleep -Seconds 1
    Keys $w '{ENTER}'
    Start-Sleep -Seconds 2
    $w = Find-Window 'OpenStentor' 20
    Take-Shot "lang-$code-2-options" $w
    Dump-Texts $w "lang-$code-2-options"
    Close-Wizards
}
