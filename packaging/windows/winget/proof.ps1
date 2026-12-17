# Proof of the winget manifests on a Windows machine, run as administrator.
#
# -Stage before : the MSI of a build (folder -Files) are served on http://127.0.0.1:8080 and the manifests
#                 are written for that address. Used while the release does not exist yet.
# -Stage after  : the release v<Version> is published; the manifests carry the real addresses and winget
#                 downloads from GitHub. These manifests are the ones to submit to winget-pkgs.
#
# Steps: validate, install the last published version from its own manifest, upgrade to the new version,
# check the program and its version, uninstall, check that nothing is left. Local manifests need the
# setting LocalManifestFiles, so the winget of the machine has to be recent enough to know it.
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [ValidateSet('before', 'after')] [string] $Stage,
    [string] $Files = '',
    [string] $Previous = 'auto',
    [string] $Repository = $(if ($env:GITHUB_REPOSITORY) { $env:GITHUB_REPOSITORY } else { 'BaptGosse/OpenStentor' })
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
$make = Join-Path $PSScriptRoot 'make.py'
$work = Join-Path $PWD 'winget-proof'
$logs = Join-Path $work 'logs'
New-Item -ItemType Directory -Force -Path $work, $logs | Out-Null
$python = (Get-Command python -ErrorAction SilentlyContinue), (Get-Command python3 -ErrorAction SilentlyContinue) | Where-Object { $_ } | Select-Object -First 1
if (-not $python) { throw 'Python is needed to write the manifests' }
$numeric = ($Version -split '[-+~]')[0]
$failed = $false
$server = $null

function Check([bool] $Condition, [string] $What) {
    if ($Condition) { Write-Host "OK: $What" } else { Write-Host "FAILED: $What"; $script:failed = $true }
}

function Run([string] $Name, [string] $Program, [string[]] $Arguments) {
    $ErrorActionPreference = 'Continue'
    Write-Host "== $Name : $Program $($Arguments -join ' ')"
    $text = & $Program @Arguments 2>&1 | Out-String
    $code = $LASTEXITCODE
    Write-Host $text.TrimEnd()
    Set-Content -Path (Join-Path $logs "$Name.txt") -Value $text -Encoding UTF8
    Write-Host "-> exit code $code"
    [pscustomobject]@{ Code = $code; Output = $text }
}

function Winget([string] $Name, [string[]] $Arguments) {
    Run $Name 'winget' ($Arguments + @('--disable-interactivity', '--accept-source-agreements', '--log', (Join-Path $logs "$Name.winget.log")))
}

function Entries {
    $keys = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*'
    @(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -eq 'OpenStentor' } |
        Select-Object DisplayName, DisplayVersion, Publisher, PSChildName)
}

function Manifests([string] $Name, [string] $For, [string[]] $More) {
    $out = Join-Path $work $Name
    $arguments = @('-I', $make, '--version', $For, '--out', $out) + $More
    $result = Run "make-$Name" $python.Source $arguments
    Check ($result.Code -eq 0) "manifests of $For written ($Name)"
    if ($result.Code -ne 0) { throw "make.py failed for $For" }
    Join-Path $out "manifests\b\BaptGosse\OpenStentor\$For"
}

function Latest-Published {
    $headers = @{ 'User-Agent' = 'openstentor-winget-proof' }
    if ($env:GH_TOKEN) { $headers['Authorization'] = "Bearer $env:GH_TOKEN" }
    $releases = Invoke-RestMethod "https://api.github.com/repos/$Repository/releases?per_page=100" -Headers $headers
    $candidates = @($releases | Where-Object { -not $_.draft -and -not $_.prerelease -and $_.tag_name -match '^v\d+\.\d+\.\d+$' } |
        ForEach-Object { $_.tag_name.Substring(1) } | Where-Object { [version]$_ -lt [version]$numeric } |
        Sort-Object { [version]$_ } -Descending)
    if ($candidates.Count -gt 0) { $candidates[0] } else { $null }
}

try {
    Write-Host '== winget on this machine'
    $found = Get-Command winget -ErrorAction SilentlyContinue
    if (-not $found) {
        $programs = Get-ChildItem "$env:ProgramFiles\WindowsApps\Microsoft.DesktopAppInstaller_*\winget.exe" -ErrorAction SilentlyContinue | Select-Object -Last 1
        if ($programs) { $env:PATH += ";$($programs.DirectoryName)" }
    }
    Check ($null -ne (Get-Command winget -ErrorAction SilentlyContinue)) 'winget is available (install it first: see the workflow step)'
    Run 'winget-version' 'winget' @('--version') | Out-Null
    $enable = Run 'settings-local' 'winget' @('settings', '--enable', 'LocalManifestFiles')
    Check ($enable.Code -eq 0) 'the setting LocalManifestFiles is on'

    if ($Previous -eq 'auto') { $Previous = Latest-Published }
    if ($Previous -eq 'none') { $Previous = $null }
    Write-Host "version under test: $Version ($Stage publication); version to upgrade from: $(if ($Previous) { $Previous } else { 'none' })"

    $files = Join-Path $work 'files'
    if ($Stage -eq 'before') {
        if (-not $Files -or -not (Test-Path $Files)) { throw '-Files must be the folder that holds the MSI of the build' }
        $files = (Resolve-Path $Files).Path
        $new = Manifests 'new' $Version @('--files', $files, '--base-url', 'http://127.0.0.1:8080')
    } else {
        $new = Manifests 'new' $Version @('--files', $files, '--download')
    }
    Get-Content (Join-Path $new 'BaptGosse.OpenStentor.installer.yaml') | Write-Host
    $check = Run 'validate-new' 'winget' @('validate', '--manifest', $new)
    Check ($check.Code -eq 0) 'winget validate accepts the manifests of the new version'
    $productCode = (Select-String -Path (Join-Path $new 'BaptGosse.OpenStentor.installer.yaml') -Pattern "^  ProductCode: '(\{[^}]+\})'" | Select-Object -First 1).Matches.Groups[1].Value
    Check ([bool] $productCode) "the product code of the x64 installer: $productCode"

    if ($Stage -eq 'before') {
        $server = Start-Process $python.Source -ArgumentList '-m', 'http.server', '8080', '--bind', '127.0.0.1', '--directory', $files -PassThru -WindowStyle Hidden
        $ready = $false
        foreach ($try in 1..20) {
            try { Invoke-WebRequest 'http://127.0.0.1:8080/' -UseBasicParsing -Method Head | Out-Null; $ready = $true; break } catch { Start-Sleep -Milliseconds 500 }
        }
        Check $ready 'the local server answers'
    }

    Check ((Entries).Count -eq 0) 'OpenStentor is not installed at the start'

    if ($Previous) {
        $old = Manifests 'previous' $Previous @('--files', (Join-Path $work 'files-previous'), '--download', '--architectures', 'x64')
        $check = Run 'validate-previous' 'winget' @('validate', '--manifest', $old)
        Check ($check.Code -eq 0) "winget validate accepts the manifests of $Previous"
        $install = Winget 'install-previous' @('install', '--manifest', $old, '--silent', '--accept-package-agreements')
        Check ($install.Code -eq 0) "winget installs $Previous"
        $entries = Entries
        Check ($entries.Count -eq 1 -and $entries[0].DisplayVersion -eq ($Previous -split '[-+~]')[0]) "Installed apps shows $Previous once"

        $upgrade = Winget 'upgrade' @('upgrade', '--manifest', $new, '--silent', '--accept-package-agreements')
        if ($upgrade.Code -ne 0) {
            Write-Host "::warning::winget upgrade --manifest did not upgrade (exit code $($upgrade.Code)); trying install --manifest over the old version"
            $upgrade = Winget 'upgrade-by-install' @('install', '--manifest', $new, '--silent', '--accept-package-agreements')
        }
        Check ($upgrade.Code -eq 0) "winget moves from $Previous to $Version"
    } else {
        Write-Host '::warning::no earlier published version: the upgrade is not tried'
        $install = Winget 'install' @('install', '--manifest', $new, '--silent', '--accept-package-agreements')
        Check ($install.Code -eq 0) "winget installs $Version"
    }

    $entries = Entries
    $entries | Format-List | Out-String | Write-Host
    Check ($entries.Count -eq 1) 'exactly one entry in Installed apps'
    if ($entries.Count -ge 1) {
        Check ($entries[0].DisplayVersion -eq $numeric) "the version of Installed apps is $numeric"
        Check ($entries[0].PSChildName -eq $productCode) 'its product code is the one of the manifest'
        Check ($entries[0].Publisher -eq 'OpenStentor contributors') 'its publisher is the one of the manifest'
    }
    $program = "$env:ProgramFiles\OpenStentor\bin\openstentor.exe"
    Check (Test-Path $program) 'the command line program is installed'
    Check (Test-Path "$env:ProgramFiles\OpenStentor\OpenStentor.exe") 'the desktop program is installed'
    $says = if (Test-Path $program) { (& $program --version 2>&1 | Out-String).Trim() } else { '' }
    Write-Host "openstentor --version: $says"
    Check ($says -match [regex]::Escape($numeric)) "openstentor --version names $numeric"
    Check ((([Environment]::GetEnvironmentVariable('Path', 'Machine') -split ';') -like '*OpenStentor*').Count -gt 0) 'the command is in the PATH of the machine'

    $remove = Winget 'uninstall' @('uninstall', '--manifest', $new, '--silent')
    if ($remove.Code -ne 0) {
        Write-Host "::warning::winget uninstall --manifest failed (exit code $($remove.Code)); trying the product code"
        $remove = Winget 'uninstall-by-code' @('uninstall', '--product-code', $productCode, '--silent')
    }
    Check ($remove.Code -eq 0) 'winget uninstalls OpenStentor'

    Write-Host '== What is left'
    Check ((Entries).Count -eq 0) 'no entry left in Installed apps'
    Check (-not (Test-Path "$env:ProgramFiles\OpenStentor\OpenStentor.exe")) 'the desktop program is gone'
    Check (-not (Test-Path "$env:ProgramFiles\OpenStentor\bin\openstentor.exe")) 'the command line program is gone'
    Check (-not (Test-Path "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\OpenStentor.lnk")) 'the Start menu shortcut is gone'
    Check (-not (Test-Path 'HKLM:\SOFTWARE\OpenStentor')) 'the registry key of the setup is gone'
    Check ((([Environment]::GetEnvironmentVariable('Path', 'Machine') -split ';') -like '*OpenStentor*').Count -eq 0) 'the PATH of the machine is clean'
    if (Test-Path "$env:ProgramFiles\OpenStentor") {
        Get-ChildItem "$env:ProgramFiles\OpenStentor" -Recurse -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "  stays: $($_.FullName)" }
        Check (@(Get-ChildItem "$env:ProgramFiles\OpenStentor" -Recurse -File -ErrorAction SilentlyContinue).Count -eq 0) 'no file left in the program folder'
    }
} catch {
    Write-Host "FAILED: $_"
    $failed = $true
} finally {
    if ($server -and -not $server.HasExited) { Stop-Process -Id $server.Id -Force }
    $diag = "$env:LOCALAPPDATA\Packages\Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\LocalState\DiagOutputDir"
    if (Test-Path $diag) { Copy-Item "$diag\*.log" $logs -ErrorAction SilentlyContinue }
}
if ($failed) { exit 1 }
