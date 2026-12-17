# Puts the other languages of an MSI into it, so that Windows picks the one of the person by itself.
# Usage: embed-languages.ps1 -Base en.msi -Output final.msi -Transforms "1036=fr.mst","1031=de.mst" ...
# Each language is a transform stored in the package under the name of its language number, and the
# summary lists the languages, which is how Windows Installer finds them without a launcher.
param(
    [Parameter(Mandatory)] [string] $Base,
    [Parameter(Mandatory)] [string] $Output,
    [Parameter(Mandatory)] [string[]] $Transforms
)
$ErrorActionPreference = 'Stop'
$Transforms = @($Transforms | ForEach-Object { $_ -split ',' } | Where-Object { $_ })

function MsiCall($Object, [string] $Name, [object[]] $Arguments) {
    try {
        return $Object.GetType().InvokeMember($Name, 'InvokeMethod', $null, $Object, $Arguments)
    } catch {
        throw "Windows Installer, $Name : $($_.Exception.InnerException.Message) $($_.Exception.Message)"
    }
}
function MsiGet($Object, [string] $Name, [object[]] $Arguments) {
    try {
        return $Object.GetType().InvokeMember($Name, 'GetProperty', $null, $Object, $Arguments)
    } catch {
        throw "Windows Installer, reading $Name : $($_.Exception.InnerException.Message) $($_.Exception.Message)"
    }
}
function MsiSet($Object, [string] $Name, [object[]] $Arguments) {
    try {
        [void]$Object.GetType().InvokeMember($Name, 'SetProperty', $null, $Object, $Arguments)
    } catch {
        throw "Windows Installer, writing $Name : $($_.Exception.InnerException.Message) $($_.Exception.Message)"
    }
}

try {
    $installer = New-Object -ComObject WindowsInstaller.Installer
    Copy-Item -LiteralPath $Base -Destination $Output -Force
    $target = MsiCall $installer 'OpenDatabase' @((Resolve-Path -LiteralPath $Output).Path, 2)

    $view = MsiCall $target 'OpenView' @('SELECT `Name`,`Data` FROM _Storages')
    MsiCall $view 'Execute' @() | Out-Null
    $languages = @()
    foreach ($entry in $Transforms) {
        $id, $file = $entry.Split('=', 2)
        $record = MsiCall $installer 'CreateRecord' @([int] 2)
        MsiSet $record 'StringData' @([int] 1, [string] $id)
        MsiCall $record 'SetStream' @([int] 2, [string] (Resolve-Path -LiteralPath $file).Path) | Out-Null
        MsiCall $view 'Modify' @([int] 3, $record) | Out-Null
        $languages += $id
        Write-Host "embedded $id from $file"
    }
    MsiCall $view 'Close' @() | Out-Null

    $summary = MsiGet $target 'SummaryInformation' @([int] 20)
    $template = MsiGet $summary 'Property' @([int] 7)
    $platform = ([string] $template -split ';')[0]
    $list = (@('0') + $languages) -join ','
    MsiSet $summary 'Property' @([int] 7, [string] "$platform;$list")
    MsiCall $summary 'Persist' @() | Out-Null
    MsiCall $target 'Commit' @() | Out-Null
    Write-Host "Template of $Output : $platform;$list"
} catch {
    Write-Host "FAILED: $_"
    Write-Host $_.ScriptStackTrace
    exit 1
}
