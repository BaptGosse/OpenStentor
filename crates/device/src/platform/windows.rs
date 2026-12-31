//! Windows: `hid.dll` through `hidapi`, the console's storage through WMI and the documented
//! volume controls.

use openstentor_i18n::{tr, tr_noop};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use super::volumes::{self, Found, VolumeStorage, VolumeSystem};
use crate::discovery::{Bus, Console};
use crate::place::{Owner, Place, Thing};
use crate::safety::{BootEnv, Protection};
use crate::transfer::{Error, Storage, VolumeKind};

/// Sharing violation, lock violation.
pub const BUSY_CODES: &[i32] = &[32, 33];

/// File not found, a device attached to the system is not functioning, device not connected,
/// no such device.
pub const GONE_CODES: &[i32] = &[2, 31, 1167, 433];
pub const HAS_BOOT_PROTECTION: bool = false;
pub const HAS_ACCESS_RULE: bool = false;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn bus() -> Arc<dyn Bus> {
    Arc::new(crate::transport::hid::HidapiBus)
}

pub fn running_quirks() -> String {
    String::new()
}

pub fn protection(_product_id: u16, _node: &Path) -> Protection {
    Protection::HeldOpen
}

pub fn holders(_node: &Path) -> Vec<String> {
    Vec::new()
}

pub fn boot_env() -> BootEnv {
    BootEnv::default()
}

/// The console's drive letter, found from its USB identity and released with the lock and
/// dismount controls of the volume.
///
/// Ejecting the pad storage the way the Explorer does is avoided on purpose: it belongs to the same
/// USB device as the console's audio and control interfaces, and that command asks Windows to
/// switch the whole device off. Only the SD card, which has its own USB card reader, is ejected.
struct PowerShell;

const FIND: &str = r#"
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$found = @(Get-CimInstance Win32_DiskDrive | Where-Object { $_.PNPDeviceID -like 'USBSTOR\*' } | ForEach-Object {
  $disk = $_
  $parent = (Get-PnpDeviceProperty -InstanceId $disk.PNPDeviceID -KeyName DEVPKEY_Device_Parent -ErrorAction SilentlyContinue).Data
  $container = (Get-PnpDeviceProperty -InstanceId $disk.PNPDeviceID -KeyName DEVPKEY_Device_ContainerId -ErrorAction SilentlyContinue).Data
  Get-CimAssociatedInstance -InputObject $disk -ResultClassName Win32_DiskPartition | ForEach-Object {
    Get-CimAssociatedInstance -InputObject $_ -ResultClassName Win32_LogicalDisk | ForEach-Object {
      @{ model = $disk.Model; parent = $parent; container = "$container"; drive = $_.DeviceID; filesystem = $_.FileSystem; label = $_.VolumeName }
    }
  }
})
ConvertTo-Json -Compress -InputObject $found
"#;

const RELEASE: &str = r#"
$ErrorActionPreference = 'Stop'
Add-Type -Namespace OpenStentor -Name Volume -MemberDefinition @'
[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
public static extern Microsoft.Win32.SafeHandles.SafeFileHandle CreateFileW(string name, uint access, uint share, System.IntPtr security, uint disposition, uint flags, System.IntPtr template);
[DllImport("kernel32.dll", SetLastError = true)]
public static extern bool DeviceIoControl(Microsoft.Win32.SafeHandles.SafeFileHandle handle, uint code, System.IntPtr input, uint inputSize, System.IntPtr output, uint outputSize, out uint returned, System.IntPtr overlapped);
'@
$zero = [IntPtr]::Zero
$handle = [OpenStentor.Volume]::CreateFileW('\\.\DRIVE', 3221225472, 3, $zero, 3, 0, $zero)
if ($handle.IsInvalid) { throw 'the volume cannot be opened' }
try {
  [uint32]$n = 0
  if (-not [OpenStentor.Volume]::DeviceIoControl($handle, 0x90018, $zero, 0, $zero, 0, [ref]$n, $zero)) { throw 'a program still uses the volume' }
  if (-not [OpenStentor.Volume]::DeviceIoControl($handle, 0x90020, $zero, 0, $zero, 0, [ref]$n, $zero)) { throw 'the volume cannot be dismounted' }
} finally { $handle.Dispose() }
"#;

const EJECT: &str = r#"
$ErrorActionPreference = 'Stop'
$shell = New-Object -comObject Shell.Application
$shell.Namespace(17).ParseName('DRIVE').InvokeVerb('Eject')
for ($i = 0; $i -lt 40; $i++) {
  if (-not (Test-Path 'DRIVE\')) { exit 0 }
  Start-Sleep -Milliseconds 250
}
throw 'a program still uses the card'
"#;

const SOUND: &str = r#"
$ErrorActionPreference = 'Stop'
"$((Get-PnpDeviceProperty -InstanceId 'SWD\MMDEVAPI\ENDPOINT' -KeyName DEVPKEY_Device_ContainerId).Data)"
"#;

fn system_root() -> PathBuf {
    std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
}

fn powershell(script: &str) -> Result<String, Error> {
    let program = system_root().join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let mut command = super::command(program);
    command.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", script]).stdin(Stdio::null());
    let output =
        command.output().map_err(|e| Error::Command(tr!("cannot run PowerShell: {error}", error = e)))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let detail = String::from_utf8_lossy(&output.stderr);
    let line = detail.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("no detail");
    Err(Error::Command(tr!("Windows refused: {line}", line = line)))
}

impl VolumeSystem for PowerShell {
    const TRIED_WITH_SEVERAL: bool = false;

    fn find(&self) -> Result<Vec<Found>, Error> {
        volumes::from_wmi(&powershell(FIND)?)
    }

    fn mount(&self, _device: &str, _read_only: bool) -> Result<(), Error> {
        Err(Error::Unsupported(tr_noop!("Windows gives the console's storage a drive letter by itself")))
    }

    fn release(&self, volume: &Found) -> Result<(), Error> {
        if !volumes::is_drive(&volume.device) {
            return Err(Error::Command(tr!("{device} is not a drive letter", device = volume.device)));
        }
        powershell(&RELEASE.replace("DRIVE", &volume.device)).map(|_| ())
    }

    fn eject(&self, volume: &Found) -> Result<(), Error> {
        if !volumes::is_drive(&volume.device) {
            return Err(Error::Command(tr!("{device} is not a drive letter", device = volume.device)));
        }
        powershell(&EJECT.replace("DRIVE", &volume.device)).map(|_| ()).map_err(|e| {
            let busy = matches!(&e, Error::Command(why) if why.contains("still uses"));
            if busy { Error::Refused(crate::cardcare::busy_text(&[])) } else { e }
        })
    }
}

pub fn storage(owner: &Owner, kind: VolumeKind, read_only: bool) -> Box<dyn Storage> {
    Box::new(VolumeStorage::new(PowerShell, owner.clone(), kind, read_only))
}

/// Tells the volume mounted at `root` from another one mounted there later: its serial number. The
/// volume is not kept open, which would prevent its release.
pub fn volume_mark(root: &Path) -> io::Result<u64> {
    let volume = same_file::Handle::from_path(root)?;
    let mut hasher = DefaultHasher::new();
    volume.hash(&mut hasher);
    Ok(hasher.finish())
}

/// The physical device that holds the open interface.
pub fn console_place(device: &hidapi::HidDevice) -> Option<Place> {
    let id = device.get_container_id().ok()?;
    let [a, b, rest @ ..] = id.data4;
    let node = rest.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    Place::in_container(&format!("{:08x}-{:04x}-{:04x}-{a:02x}{b:02x}-{node}", id.data1, id.data2, id.data3))
}

/// The port to show for a console. A container names a device and not a port: the name of the interface
/// is used instead.
pub fn port_name(_place: Option<&Place>) -> Option<&str> {
    None
}

/// The sound device whose identifier is `endpoint`, such as `{0.0.1.00000000}.{…}`, with the physical
/// device that holds it.
pub fn sound_thing(endpoint: &str, _console: &Console) -> Thing {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '{' | '}' | '.' | '-');
    if endpoint.is_empty() || !endpoint.chars().all(plain) {
        return Thing::default();
    }
    let container = powershell(&SOUND.replace("ENDPOINT", endpoint)).ok();
    Thing::at(container.and_then(|c| Place::in_container(&c)))
}

pub fn free_space(path: &Path) -> Option<u64> {
    path.try_exists().ok().filter(|exists| *exists)?;
    fs4::available_space(path).ok()
}

pub fn program_file(name: &str) -> PathBuf {
    PathBuf::from(format!("{name}.exe"))
}

pub fn program_dirs() -> Vec<PathBuf> {
    let under = |key: &str, rest: &str| std::env::var_os(key).map(|base| PathBuf::from(base).join(rest));
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    beside
        .into_iter()
        .chain(under("LOCALAPPDATA", r"Microsoft\WinGet\Links"))
        .chain(under("ProgramFiles", r"WinGet\Links"))
        .chain(under("USERPROFILE", r"scoop\shims"))
        .chain(under("ProgramData", r"chocolatey\bin"))
        .chain(under("ProgramFiles", r"ffmpeg\bin"))
        .chain(std::iter::once(PathBuf::from(r"C:\ffmpeg\bin")))
        .collect()
}

/// Keeps a console window from flashing when the program starts.
pub fn quiet(command: &mut Command) {
    command.creation_flags(CREATE_NO_WINDOW);
}

pub fn install_hint(tool: &str) -> Option<&'static str> {
    match tool {
        "ffmpeg" | "ffprobe" => Some("in a terminal: winget install Gyan.FFmpeg"),
        _ => None,
    }
}

pub fn uptime() -> Option<Duration> {
    None
}

pub fn os_name() -> String {
    "Windows".into()
}

pub fn kernel_release() -> String {
    let mut command = super::command(system_root().join(r"System32\cmd.exe"));
    command.args(["/d", "/c", "ver"]).stdin(Stdio::null());
    let text = command.output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    text.split_whitespace()
        .map(|w| w.trim_end_matches(']'))
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()) && w.contains('.'))
        .unwrap_or_default()
        .to_string()
}

pub fn host_name() -> Option<String> {
    std::env::var("COMPUTERNAME").ok()
}
