# Proof of the Chocolatey package on a Windows machine, run as administrator.
#
# -Stage before : the MSI of a build (folder -Files) are served on http://127.0.0.1:8080 and the package is
#                 written for that address. Used while the release does not exist yet.
# -Stage after  : the release v<Version> is published; the package carries the real addresses and Chocolatey
#                 downloads from GitHub. This package is the one to push to community.chocolatey.org.
#
# Steps: validate the package offline, choco pack, install the last published version from its own package,
# upgrade to the new version, check the program and its version, uninstall, check that nothing is left, then
# the same install forced to the 32-bit installer, which is how the verifier of Chocolatey starts.
# The local folder is the only source: nothing is pushed anywhere.
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [ValidateSet('before', 'after')] [string] $Stage,
    [string] $Files = '',
    [string] $Previous = 'auto',
    [string] $Repository = $(if ($env:GITHUB_REPOSITORY) { $env:GITHUB_REPOSITORY } else { 'BaptGosse/OpenStentor' })
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$make = Join-Path $PSScriptRoot 'make.py'
$validate = Join-Path $PSScriptRoot 'validate.py'
$work = Join-Path $PWD 'chocolatey-proof'
$logs = Join-Path $work 'logs'
$feed = Join-Path $work 'feed'
New-Item -ItemType Directory -Force -Path $work, $logs, $feed | Out-Null
$python = (Get-Command python -ErrorAction SilentlyContinue), (Get-Command python3 -ErrorAction SilentlyContinue) | Where-Object { $_ } | Select-Object -First 1
if (-not $python) { throw 'Python is needed to write the package' }
$numeric = ($Version -split '[-+~]')[0]
$failed = $false
$server = $null
. (Join-Path $PSScriptRoot '..\proof-common.ps1')

function Use-Choco([string] $Name, [string[]] $Arguments) {
    Run $Name 'choco' ($Arguments + @('--yes', '--no-progress', '--log-file', (Join-Path $logs "$Name.choco.log")))
}

function Package([string] $Name, [string] $For, [string[]] $More) {
    $out = Join-Path $work $Name
    $arguments = @('-I', $make, '--version', $For, '--out', $out) + $More
    $result = Run "make-$Name" $python.Source $arguments
    Check ($result.Code -eq 0) "package $For written ($Name)"
    if ($result.Code -ne 0) { throw "make.py failed for $For" }
    $folder = Join-Path $out 'openstentor'
    $rules = Run "validate-$Name" $python.Source @('-I', $validate, $folder)
    Check ($rules.Code -eq 0) "the offline rules of the package validator accept $For"
    $packed = Run "pack-$Name" 'choco' @('pack', (Join-Path $folder 'openstentor.nuspec'), '--outputdirectory', $feed)
    Check ($packed.Code -eq 0) "choco pack builds openstentor.$For.nupkg"
    $nupkg = Join-Path $feed "openstentor.$For.nupkg"
    Check (Test-Path $nupkg) "openstentor.$For.nupkg exists"
    $again = Run "validate-nupkg-$Name" $python.Source @('-I', $validate, $nupkg)
    Check ($again.Code -eq 0) "the offline rules accept the built nupkg of $For"
    Check ((Get-Item $nupkg).Length -lt 100KB) 'the nupkg holds no program (under 100 KB)'
    $folder
}

function Program-Paths {
    @("$env:ProgramFiles\OpenStentor\bin\openstentor.exe", "${env:ProgramFiles(x86)}\OpenStentor\bin\openstentor.exe") | Where-Object { Test-Path $_ }
}

try {
    Write-Host '== Chocolatey on this machine'
    Check ($null -ne (Get-Command choco -ErrorAction SilentlyContinue)) 'choco is available'
    Run 'choco-version' 'choco' @('--version') | Out-Null

    if ($Previous -eq 'auto') { $Previous = Latest-Published }
    if ($Previous -eq 'none') { $Previous = $null }
    Write-Host "version under test: $Version ($Stage publication); version to upgrade from: $(if ($Previous) { $Previous } else { 'none' })"

    $served = Join-Path $work 'files'
    if ($Stage -eq 'before') {
        if (-not $Files -or -not (Test-Path $Files)) { throw '-Files must be the folder that holds the MSI of the build' }
        $served = (Resolve-Path $Files).Path
        $new = Package 'new' $Version @('--files', $served, '--base-url', 'http://127.0.0.1:8080')
    } else {
        $new = Package 'new' $Version @('--files', $served, '--download')
    }
    Get-Content (Join-Path $new 'tools\chocolateyInstall.ps1') | Write-Host
    Get-Content (Join-Path $new 'openstentor.nuspec') | Write-Host

    if ($Stage -eq 'before') {
        $server = Start-Process $python.Source -ArgumentList '-m', 'http.server', '8080', '--bind', '127.0.0.1', '--directory', $served -PassThru -WindowStyle Hidden
        $ready = $false
        foreach ($try in 1..20) {
            try { Invoke-WebRequest 'http://127.0.0.1:8080/' -UseBasicParsing -Method Head | Out-Null; $ready = $true; break } catch { Start-Sleep -Milliseconds 500 }
        }
        Check $ready 'the local server answers'
    }

    Check ((Entries).Count -eq 0) 'OpenStentor is not installed at the start'

    if ($Previous) {
        Package 'previous' $Previous @('--files', (Join-Path $work 'files-previous'), '--download', '--architectures', 'x64') | Out-Null
        $install = Use-Choco 'install-previous' @('install', 'openstentor', '--version', $Previous, '--source', $feed)
        Check ($install.Code -eq 0) "choco installs $Previous"
        $entries = Entries
        Check ($entries.Count -eq 1 -and $entries[0].DisplayVersion -eq ($Previous -split '[-+~]')[0]) "Installed apps shows $Previous once"

        $upgrade = Use-Choco 'upgrade' @('upgrade', 'openstentor', '--version', $Version, '--source', $feed)
        Check ($upgrade.Code -eq 0) "choco moves from $Previous to $Version"
    } else {
        Write-Host '::warning::no earlier published version: the upgrade is not tried'
        $install = Use-Choco 'install' @('install', 'openstentor', '--version', $Version, '--source', $feed)
        Check ($install.Code -eq 0) "choco installs $Version"
    }
    $listed = Run 'list' 'choco' @('list', '--exact', 'openstentor', '--limit-output')
    Check ($listed.Output.Trim() -eq "openstentor|$Version") "choco lists openstentor $Version"

    $entries = Entries
    $entries | Format-List | Out-String | Write-Host
    Check ($entries.Count -eq 1) 'exactly one entry in Installed apps'
    if ($entries.Count -ge 1) {
        Check ($entries[0].DisplayVersion -eq $numeric) "the version of Installed apps is $numeric"
        Check ($entries[0].Publisher -eq 'OpenStentor contributors') 'its publisher is the one of the MSI'
    }
    $program = "$env:ProgramFiles\OpenStentor\bin\openstentor.exe"
    Check (Test-Path $program) 'the command line program is installed'
    Check (Test-Path "$env:ProgramFiles\OpenStentor\OpenStentor.exe") 'the desktop program is installed'
    $says = if (Test-Path $program) { (& $program --version 2>&1 | Out-String).Trim() } else { '' }
    Write-Host "openstentor --version: $says"
    Check ($says -match [regex]::Escape($numeric)) "openstentor --version names $numeric"
    Check ((([Environment]::GetEnvironmentVariable('Path', 'Machine') -split ';') -like '*OpenStentor*').Count -gt 0) 'the command is in the PATH of the machine'

    $remove = Use-Choco 'uninstall' @('uninstall', 'openstentor')
    Check ($remove.Code -eq 0) 'choco uninstalls OpenStentor'

    Write-Host '== What is left'
    $listed = Run 'list-after' 'choco' @('list', '--exact', 'openstentor', '--limit-output')
    Check ($listed.Output.Trim() -eq '') 'choco no longer lists openstentor'
    Check (-not (Test-Path (Join-Path $env:ChocolateyInstall 'lib\openstentor'))) 'the package folder of Chocolatey is gone'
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

    Write-Host '== The 32-bit installer, as the verifier of Chocolatey starts'
    $x86 = Use-Choco 'install-x86' @('install', 'openstentor', '--version', $Version, '--source', $feed, '--forcex86')
    Check ($x86.Code -eq 0) 'choco installs the 32-bit installer'
    $x86Program = "${env:ProgramFiles(x86)}\OpenStentor\bin\openstentor.exe"
    Check (Test-Path $x86Program) 'the 32-bit command line program is installed'
    $says = if (Test-Path $x86Program) { (& $x86Program --version 2>&1 | Out-String).Trim() } else { '' }
    Write-Host "openstentor (32-bit) --version: $says"
    Check ($says -match [regex]::Escape($numeric)) "the 32-bit openstentor --version names $numeric"
    $remove = Use-Choco 'uninstall-x86' @('uninstall', 'openstentor')
    Check ($remove.Code -eq 0) 'choco uninstalls the 32-bit installer'
    Check ((Entries).Count -eq 0) 'no entry left after the 32-bit proof'
    Check ((Program-Paths).Count -eq 0) 'no program left after the 32-bit proof'
} catch {
    Write-Host "FAILED: $_"
    $failed = $true
} finally {
    if ($server -and -not $server.HasExited) { Stop-Process -Id $server.Id -Force }
    $chocoLogs = Join-Path $env:ChocolateyInstall 'logs'
    if (Test-Path $chocoLogs) { Copy-Item "$chocoLogs\*.log" $logs -ErrorAction SilentlyContinue }
}
if ($failed) { exit 1 }
