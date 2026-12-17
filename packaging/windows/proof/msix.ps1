# The MSIX bundle: what Windows says of it unsigned, then signed with a certificate made for the test,
# installed, started, asked for its command, and removed.
param([string] $Bundle)
. "$PSScriptRoot\lib.ps1"
$failed = $false
function Check([bool] $Condition, [string] $What) {
    if ($Condition) { Write-Host "OK: $What" } else { Write-Host "FAILED: $What"; $script:failed = $true }
}
$work = Join-Path $PWD 'msix-proof'
New-Item -ItemType Directory -Force $work | Out-Null
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" | Sort-Object FullName | Select-Object -Last 1

Write-Host '== Unsigned bundle'
try { Add-AppxPackage -Path $Bundle -ErrorAction Stop; Write-Host 'the unsigned bundle was installed' }
catch { Write-Host "Windows refuses the unsigned bundle: $($_.Exception.Message)" }

Write-Host '== Signed with a certificate of the test'
$cert = New-SelfSignedCertificate -Type Custom -Subject 'CN=OpenStentor contributors' -KeyUsage DigitalSignature `
    -FriendlyName 'OpenStentor proof' -CertStoreLocation 'Cert:\CurrentUser\My' `
    -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
$password = ConvertTo-SecureString 'proof' -AsPlainText -Force
Export-PfxCertificate -Cert $cert -FilePath "$work\proof.pfx" -Password $password | Out-Null
Export-Certificate -Cert $cert -FilePath "$work\proof.cer" | Out-Null
Import-Certificate -FilePath "$work\proof.cer" -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople' | Out-Null
$signed = "$work\openstentor-proof.msixbundle"
Copy-Item $Bundle $signed
& $sdk.FullName sign /fd SHA256 /f "$work\proof.pfx" /p proof /td SHA256 /tr http://timestamp.digicert.com $signed
if ($LASTEXITCODE -ne 0) { & $sdk.FullName sign /fd SHA256 /f "$work\proof.pfx" /p proof $signed }
Check ($LASTEXITCODE -eq 0) 'the bundle is signed'

try { Add-AppxPackage -Path $signed -ErrorAction Stop } catch { Write-Host "install failed: $($_.Exception.Message)" }
$package = Get-AppxPackage -Name 'OpenStentor'
$package | Format-List Name, PackageFullName, PackageFamilyName, Architecture, InstallLocation, Version, SignatureKind
Check ($null -ne $package) 'installed'
if ($package) {
    Get-ChildItem $package.InstallLocation | Select-Object -First 30 | ForEach-Object { Write-Host "  $($_.Name)" }
    $alias = "$env:LOCALAPPDATA\Microsoft\WindowsApps\openstentor.exe"
    Check (Test-Path $alias) 'the openstentor command exists as an execution alias'
    if (Test-Path $alias) { & $alias --version | Tee-Object (Join-Path $Logs 'version-msix.txt') }
    $family = $package.PackageFamilyName
    & $alias info --demo 2>&1 | Select-Object -First 5 | Tee-Object (Join-Path $Logs 'info-msix.txt')
    Start-Process explorer.exe "shell:AppsFolder\$family!OpenStentor"
    Start-Sleep -Seconds 6
    Get-Process | Where-Object { $_.ProcessName -like '*tentor*' } | Format-Table ProcessName, Id
    Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Level = 1, 2; StartTime = (Get-Date).AddMinutes(-3) } -ErrorAction SilentlyContinue | Select-Object -First 5 | Format-List TimeCreated, ProviderName, Message
    Start-Sleep -Seconds 19
    $window = Find-Window 'OpenStentor' 10
    Take-Shot 'msix-01-program-opened' $window
    Write-Host "program running: $([bool](Get-Process OpenStentor -ErrorAction SilentlyContinue))"
    Get-Process OpenStentor -ErrorAction SilentlyContinue | Stop-Process -Force
    Write-Host "== Where the files land"
    Get-ChildItem "$env:LOCALAPPDATA\Packages\$family" -Recurse -Depth 4 -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "  $($_.FullName)" }
    if (Test-Path "$([Environment]::GetFolderPath('MyDocuments'))\openstentor") {
        Get-ChildItem "$([Environment]::GetFolderPath('MyDocuments'))\openstentor" -Recurse | ForEach-Object { Write-Host "  documents: $($_.FullName)" }
    }
    Get-AppxPackage -Name 'OpenStentor' | Remove-AppxPackage
    Check ($null -eq (Get-AppxPackage -Name 'OpenStentor')) 'removed'
    Write-Host "== What is left"
    Get-ChildItem "$env:LOCALAPPDATA\Packages" -Filter 'OpenStentor*' -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "  stays: $($_.FullName)" }
}
if ($failed) { exit 1 }
