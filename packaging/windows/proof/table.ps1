# Prints the rows of a table of an MSI. Usage: table.ps1 package.msi Table
param([string] $Msi, [string] $Table)
$installer = New-Object -ComObject WindowsInstaller.Installer
function Call($o, $n, $a) { $o.GetType().InvokeMember($n, 'InvokeMethod', $null, $o, $a) }
function Get($o, $n, $a) { $o.GetType().InvokeMember($n, 'GetProperty', $null, $o, $a) }
$db = Call $installer 'OpenDatabase' @((Resolve-Path $Msi).Path, 0)
$view = Call $db 'OpenView' @("SELECT * FROM ``$Table``")
Call $view 'Execute' @() | Out-Null
while ($true) {
    $record = Call $view 'Fetch' @()
    if ($null -eq $record) { break }
    $count = Get $record 'FieldCount' @()
    (1..$count | ForEach-Object { Get $record 'StringData' @([int] $_) }) -join ' | '
}
