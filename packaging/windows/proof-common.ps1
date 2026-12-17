# Helpers shared by the proofs of the package managers (winget, Chocolatey). Dot-sourced by their proof.ps1,
# which defines $logs, $numeric and $Repository first.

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

function Entries {
    $keys = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*'
    @(Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -eq 'OpenStentor' } |
        Select-Object DisplayName, DisplayVersion, Publisher, PSChildName)
}

function Latest-Published {
    $headers = @{ 'User-Agent' = 'openstentor-package-proof' }
    if ($env:GH_TOKEN) { $headers['Authorization'] = "Bearer $env:GH_TOKEN" }
    $releases = Invoke-RestMethod "https://api.github.com/repos/$Repository/releases?per_page=100" -Headers $headers
    $candidates = @($releases | Where-Object { -not $_.draft -and -not $_.prerelease -and $_.tag_name -match '^v\d+\.\d+\.\d+$' } |
        ForEach-Object { $_.tag_name.Substring(1) } | Where-Object { [version]$_ -lt [version]$numeric } |
        Sort-Object { [version]$_ } -Descending)
    if ($candidates.Count -gt 0) { $candidates[0] } else { $null }
}
