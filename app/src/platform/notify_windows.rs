//! Notifications on Windows: a toast made by PowerShell, which every Windows has. The text travels
//! in environment variables and is escaped by the script, never written into it. The name and the
//! identity of the toast are registered for the user, so that it says OpenStentor; a portable program
//! registers nothing and borrows the identity of PowerShell. It has no button.

use std::process::Stdio;

use windows_registry::CURRENT_USER;

use crate::background::APP_ID;
use crate::platform::Toast;

/// The identity PowerShell has in Windows, which needs no registration: the toast says Windows
/// PowerShell, but nothing is written in the registry.
const POWERSHELL_ID: &str = r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe";

const SCRIPT: &str = r#"
[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
[Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null
$title = [System.Security.SecurityElement]::Escape($env:OPENSTENTOR_TOAST_TITLE)
$body = [System.Security.SecurityElement]::Escape($env:OPENSTENTOR_TOAST_BODY)
$scenario = if ($env:OPENSTENTOR_TOAST_URGENT -eq '1') { ' scenario="reminder"' } else { '' }
$xml = New-Object Windows.Data.Xml.Dom.XmlDocument
$xml.LoadXml("<toast$scenario><visual><binding template='ToastGeneric'><text>$title</text><text>$body</text></binding></visual></toast>")
$toast = New-Object Windows.UI.Notifications.ToastNotification $xml
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($env:OPENSTENTOR_TOAST_ID).Show($toast)
"#;

pub fn available() -> bool {
    true
}

fn register() -> Result<(), String> {
    let key = CURRENT_USER
        .create(format!(r"Software\Classes\AppUserModelId\{APP_ID}"))
        .map_err(|e| e.to_string())?;
    key.set_string("DisplayName", "OpenStentor").map_err(|e| e.to_string())
}

pub fn send(toast: Toast, _on_button: Box<dyn FnOnce() + Send>) -> Result<(), String> {
    let id = if crate::portable::root().is_some() {
        POWERSHELL_ID
    } else {
        register()?;
        APP_ID
    };
    let mut child = openstentor_device::platform::command("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", SCRIPT])
        .env("OPENSTENTOR_TOAST_TITLE", &toast.title)
        .env("OPENSTENTOR_TOAST_BODY", &toast.body)
        .env("OPENSTENTOR_TOAST_URGENT", if toast.urgent { "1" } else { "0" })
        .env("OPENSTENTOR_TOAST_ID", id)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    std::thread::spawn(move || child.wait());
    Ok(())
}
