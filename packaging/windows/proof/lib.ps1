# Helpers of the Windows proof: pictures of the desktop, and a way to click through an installer.
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Win {
    public delegate bool EnumProc(IntPtr window, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc proc, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr window, EnumProc proc, IntPtr data);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int count);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int count);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] static extern bool IsWindowEnabled(IntPtr window);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] static extern IntPtr SendMessage(IntPtr window, int message, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr window, int index);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    public struct Rect { public int Left, Top, Right, Bottom; }
    public static string Text(IntPtr window) { var s = new StringBuilder(1024); GetWindowText(window, s, s.Capacity); return s.ToString(); }
    public static string Class(IntPtr window) { var s = new StringBuilder(256); GetClassName(window, s, s.Capacity); return s.ToString(); }
    public static List<IntPtr> Tops() {
        var list = new List<IntPtr>();
        EnumWindows((h, l) => { if (IsWindowVisible(h)) list.Add(h); return true; }, IntPtr.Zero);
        return list;
    }
    public static List<IntPtr> Children(IntPtr window) {
        var list = new List<IntPtr>();
        EnumChildWindows(window, (h, l) => { list.Add(h); return true; }, IntPtr.Zero);
        return list;
    }
    public static int Style(IntPtr window) { return GetWindowLong(window, -16); }
    public static bool Enabled(IntPtr window) { return IsWindowEnabled(window); }
    public static bool Visible(IntPtr window) { return IsWindowVisible(window); }
    public static void Click(IntPtr control) { SendMessage(control, 0x00F5, IntPtr.Zero, IntPtr.Zero); }
    public static void Focus(IntPtr window) { SetForegroundWindow(window); }
    public static int[] Bounds(IntPtr window) { Rect r; GetWindowRect(window, out r); return new int[] { r.Left, r.Top, r.Right - r.Left, r.Bottom - r.Top }; }
    public static int OwnerPid(IntPtr window) { uint p; GetWindowThreadProcessId(window, out p); return (int)p; }
}
'@
$ErrorActionPreference = 'Stop'
$Shots = Join-Path $PWD 'shots'
$Logs = Join-Path $PWD 'logs'
New-Item -ItemType Directory -Force -Path $Shots, $Logs | Out-Null
(New-Object -ComObject Shell.Application).MinimizeAll()

function Take-Shot([string] $Name, $Window = $null) {
    $bounds = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $bitmap = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
    $bitmap.Save((Join-Path $Shots "$Name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    if ($Window -and $Window -ne [IntPtr]::Zero) {
        try {
            $r = [Win]::Bounds($Window)
            $x = [Math]::Max(0, $r[0]); $y = [Math]::Max(0, $r[1])
            $w = [Math]::Min($r[2], $bitmap.Width - $x); $h = [Math]::Min($r[3], $bitmap.Height - $y)
            if ($w -gt 20 -and $h -gt 20) {
                $crop = $bitmap.Clone((New-Object System.Drawing.Rectangle $x, $y, $w, $h), $bitmap.PixelFormat)
                $crop.Save((Join-Path $Shots "$Name-window.png"), [System.Drawing.Imaging.ImageFormat]::Png)
            }
        } catch { Write-Host "no crop: $_" }
    }
    $graphics.Dispose(); $bitmap.Dispose()
    Write-Host "picture: $Name"
}

function Find-Window([string] $Pattern, [int] $Seconds = 60) {
    $end = (Get-Date).AddSeconds($Seconds)
    do {
        foreach ($window in [Win]::Tops()) {
            $name = [Win]::Text($window)
            if ($name -and $name -match $Pattern -and [Win]::OwnerPid($window) -ne $PID) { return $window }
        }
        Start-Sleep -Milliseconds 400
    } while ((Get-Date) -lt $end)
    return [IntPtr]::Zero
}

function Controls($Window) {
    foreach ($child in [Win]::Children($Window)) {
        [pscustomobject]@{ Handle = $child; Style = [Win]::Style($child); Class = [Win]::Class($child); Text = ([Win]::Text($child) -replace '&', ''); Enabled = [Win]::Enabled($child); Visible = [Win]::Visible($child) }
    }
}

function Dump-Texts($Window, [string] $Name) {
    Controls $Window | Where-Object { $_.Text } | ForEach-Object { "$($_.Class)`t$($_.Enabled)`t$($_.Text)" } | Set-Content -Encoding UTF8 (Join-Path $Logs "$Name.txt")
}

function Click($Window, [string] $Pattern, [int] $Seconds = 20) {
    $end = (Get-Date).AddSeconds($Seconds)
    do {
        $control = Controls $Window | Where-Object { $_.Class -match 'Button|CheckBox|Radio' -and $_.Visible -and $_.Enabled -and $_.Text -match $Pattern } | Select-Object -First 1
        if ($control) { [Win]::Click($control.Handle); return $true }
        Start-Sleep -Milliseconds 400
    } while ((Get-Date) -lt $end)
    throw "nothing to click for: $Pattern"
}

function Keys([IntPtr] $Window, [string] $Keys) {
    [Win]::Focus($Window)
    Start-Sleep -Milliseconds 300
    [System.Windows.Forms.SendKeys]::SendWait($Keys)
}

function Programs($Name) {
    $keys = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*'
    Get-ItemProperty $keys -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like $Name } |
        Select-Object DisplayName, DisplayVersion, Publisher, InstallLocation, UninstallString, PSChildName
}

function Leftovers([string] $Title) {
    Write-Host "== What is left after $Title"
    $places = @(
        "$env:ProgramFiles\OpenStentor", "${env:ProgramFiles(x86)}\OpenStentor",
        "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\OpenStentor.lnk",
        "$env:PUBLIC\Desktop\OpenStentor.lnk", "$env:APPDATA\openstentor", "$env:LOCALAPPDATA\openstentor",
        'HKLM:\SOFTWARE\OpenStentor', 'HKLM:\SOFTWARE\WOW6432Node\OpenStentor')
    foreach ($place in $places) { if (Test-Path -LiteralPath $place) { Write-Host "  stays: $place" } }
    Get-ChildItem "$env:ProgramFiles\OpenStentor" -Recurse -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "    $($_.FullName)" }
    $path = [Environment]::GetEnvironmentVariable('Path', 'Machine') -split ';' | Where-Object { $_ -like '*OpenStentor*' }
    foreach ($entry in $path) { Write-Host "  PATH entry stays: $entry" }
    Programs '*OpenStentor*' | ForEach-Object { Write-Host "  installed app entry stays: $($_.DisplayName) $($_.DisplayVersion)" }
}

function Msi([string] $Arguments, [string] $Log) {
    $process = Start-Process msiexec.exe -ArgumentList "$Arguments /l*v `"$(Join-Path $Logs $Log)`"" -Wait -PassThru
    Write-Host "msiexec $Arguments -> exit code $($process.ExitCode)"
    return $process.ExitCode
}

function Windows-List() {
    foreach ($window in [Win]::Tops()) {
        $name = [Win]::Text($window)
        if ($name) { "{0} [{1}] pid {2}" -f $name, [Win]::Class($window), [Win]::OwnerPid($window) }
    }
}

function Run-Demo([string] $Program, [string] $Name) {
    $out = Join-Path $Logs "$Name-stdout.txt"; $err = Join-Path $Logs "$Name-stderr.txt"
    $process = Start-Process $Program -ArgumentList '--demo' -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
    Start-Sleep -Seconds 15
    $alive = -not $process.HasExited
    Write-Host "program $Program : alive after 15 s: $alive$(if (-not $alive) { ', exit code ' + $process.ExitCode })"
    Windows-List | Set-Content (Join-Path $Logs "$Name-windows.txt")
    $window = Find-Window 'OpenStentor' 10
    Take-Shot $Name $window
    $found = $window -ne [IntPtr]::Zero
    if ($found) { Dump-Texts $window $Name }
    Write-Host "window of the program: $found"
    Get-Content $err -ErrorAction SilentlyContinue | Select-Object -First 10 | ForEach-Object { Write-Host "stderr: $_" }
    Get-Process | Where-Object { $_.ProcessName -like '*tentor*' } | Stop-Process -Force
    if (-not $alive -or -not $found) { throw "the program of $Name did not show a window" }
}

# The first page shows "Please wait" until Windows Installer has read the package: on a slow machine that lasts.
function Wait-Ready([string] $Title, [int] $Seconds = 120) {
    $end = (Get-Date).AddSeconds($Seconds)
    do {
        $window = Find-Window $Title 5
        if ($window -ne [IntPtr]::Zero) {
            $ready = @(Controls $window | Where-Object { $_.Class -match 'Button' -and $_.Visible -and $_.Enabled -and (($_.Style -band 0xF) -in 0, 1) })
            if ($ready.Count -ge 2) { return $window }
        }
        Start-Sleep -Milliseconds 500
    } while ((Get-Date) -lt $end)
    throw 'the first page never became ready'
}

function Close-Wizards() {
    Get-Process msiexec -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Stop-Process -Force
    Start-Sleep -Seconds 3
}

function Click-Next($Window, [int] $Seconds = 20) {
    $end = (Get-Date).AddSeconds($Seconds)
    do {
        $buttons = @(Controls $Window | Where-Object { $_.Class -match 'Button' -and $_.Visible -and $_.Enabled -and (($_.Style -band 0xF) -in 0, 1) } |
            Sort-Object { [Win]::Bounds($_.Handle)[0] } -Descending)
        if ($buttons.Count -ge 2) { [Win]::Click($buttons[1].Handle); return }
        Start-Sleep -Milliseconds 400
    } while ((Get-Date) -lt $end)
    throw 'no Next button'
}

function Click-Check($Window, [int] $Seconds = 20) {
    $end = (Get-Date).AddSeconds($Seconds)
    do {
        $control = Controls $Window | Where-Object { $_.Class -match 'Button' -and $_.Visible -and $_.Enabled -and (($_.Style -band 0xF) -in 2, 3, 5, 6) } | Select-Object -First 1
        if ($control) { [Win]::Click($control.Handle); return }
        Start-Sleep -Milliseconds 400
    } while ((Get-Date) -lt $end)
    throw 'no check box'
}

function Click-Label($Window, [int] $Seconds = 20) {
    $end = (Get-Date).AddSeconds($Seconds)
    do {
        $control = Controls $Window | Where-Object { $_.Class -match 'Button' -and $_.Visible -and $_.Enabled -and $_.Text.Length -gt 12 } | Select-Object -First 1
        if ($control) { [Win]::Click($control.Handle); return }
        Start-Sleep -Milliseconds 400
    } while ((Get-Date) -lt $end)
    throw 'no labelled check box'
}
