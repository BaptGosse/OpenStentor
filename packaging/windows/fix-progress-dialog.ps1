# Makes room for the line of the progress dialog of an MSI. The dialog of the WiX library gives the
# action text and its label 10 units of height, which cuts the foot of a text in Segoe UI 10, and the
# bar sits right under them. Only the table Control changes: those two get taller, the bar goes down.
# Usage: fix-progress-dialog.ps1 -Msi file.msi
# Run on each MSI after it is built and before the language transforms are made from them, so that the
# transforms and the package they are embedded in agree on the dialog. The table is read again at the
# end: the script fails when it does not say what it should.
param([Parameter(Mandatory)] [string] $Msi)
$ErrorActionPreference = 'Stop'

$Height = 15
$Gap = 3
$Texts = 'ActionText', 'StatusLabel'
$Bar = 'ProgressBar'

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

function Rows($Database) {
    $view = MsiCall $Database 'OpenView' @('SELECT `Control`, `Y`, `Height` FROM `Control` WHERE `Dialog_`=''ProgressDlg''')
    MsiCall $view 'Execute' @() | Out-Null
    $rows = @{}
    while ($true) {
        $record = MsiCall $view 'Fetch' @()
        if ($null -eq $record) { break }
        $rows[(MsiGet $record 'StringData' @([int] 1))] = @{ Y = [int](MsiGet $record 'IntegerData' @([int] 2)); Height = [int](MsiGet $record 'IntegerData' @([int] 3)) }
    }
    MsiCall $view 'Close' @() | Out-Null
    return $rows
}

function Set-ControlColumn($Database, [string] $Control, [string] $Column, [int] $Value) {
    $sql = 'UPDATE `Control` SET `' + $Column + '`=' + $Value + ' WHERE `Dialog_`=''ProgressDlg'' AND `Control`=''' + $Control + ''''
    $view = MsiCall $Database 'OpenView' @($sql)
    MsiCall $view 'Execute' @() | Out-Null
    MsiCall $view 'Close' @() | Out-Null
}

try {
    $path = (Resolve-Path -LiteralPath $Msi).Path
    $installer = New-Object -ComObject WindowsInstaller.Installer
    $database = MsiCall $installer 'OpenDatabase' @($path, 1)
    $rows = Rows $database
    foreach ($name in $Texts + $Bar) {
        if (-not $rows.ContainsKey($name)) { throw "the dialog ProgressDlg of $path has no control $name" }
    }
    $below = [int](($Texts | ForEach-Object { $rows[$_].Y } | Measure-Object -Maximum).Maximum + $Height + $Gap)
    $wanted = $below
    if ($rows[$Bar].Y -gt $wanted) { $wanted = $rows[$Bar].Y }
    foreach ($name in $Texts) { Set-ControlColumn $database $name 'Height' $Height }
    Set-ControlColumn $database $Bar 'Y' $wanted
    MsiCall $database 'Commit' @() | Out-Null
    $database = $null
    [GC]::Collect(); [GC]::WaitForPendingFinalizers()

    $again = MsiCall $installer 'OpenDatabase' @($path, 0)
    $rows = Rows $again
    foreach ($name in $Texts) {
        if ($rows[$name].Height -ne $Height) { throw "$name has a height of $($rows[$name].Height) in $path, not $Height" }
    }
    if ($rows[$Bar].Y -lt $below) { throw "$Bar is at $($rows[$Bar].Y) in $path, above $below" }
    Write-Host "ProgressDlg of ${path}: text height $Height, bar at $($rows[$Bar].Y)"
} catch {
    Write-Host "FAILED: $_"
    Write-Host $_.ScriptStackTrace
    exit 1
}
