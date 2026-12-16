//! Keeping OpenCaster running with its window closed, and starting it at login.
//!
//! The icon in the notification area uses the StatusNotifierItem protocol through `ksni`, on
//! Linux only. When no notification area exists the window simply quits when closed, so that
//! the application is never left running without a way to reach it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::paths;

/// Identifier of the application: icon name and desktop entry.
pub const APP_ID: &str = "io.github.baptgosse.OpenCaster";

const AUTOSTART_FILE: &str = "opencaster.desktop";

/// The folder that holds the autostart entries of the user.
pub fn autostart_dir() -> PathBuf {
    paths::config_dir().parent().map_or_else(|| PathBuf::from("."), Path::to_path_buf).join("autostart")
}

pub fn autostart_path() -> PathBuf {
    autostart_dir().join(AUTOSTART_FILE)
}

/// Quotes a program path as the Desktop Entry specification asks.
pub fn exec_quote(program: &str) -> String {
    let plain = !program.is_empty()
        && program.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | '+'));
    if plain {
        return program.to_string();
    }
    let mut out = String::from("\"");
    for c in program.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            out.push('\\');
        }
        if c == '%' {
            out.push('%');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// The text of the autostart entry that starts `program`.
pub fn autostart_entry(program: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=OpenCaster\nComment=Companion for the RØDECaster Pro II\nExec={}\nIcon={APP_ID}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        exec_quote(program)
    )
}

pub fn autostart_enabled() -> bool {
    autostart_path().is_file()
}

/// Creates or removes the autostart entry. The entry starts the program that is running now.
pub fn set_autostart(on: bool) -> io::Result<()> {
    set_autostart_in(&autostart_dir(), on, &std::env::current_exe()?)
}

pub fn set_autostart_in(dir: &Path, on: bool, program: &Path) -> io::Result<()> {
    let file = dir.join(AUTOSTART_FILE);
    if on {
        fs::create_dir_all(dir)?;
        let partial = dir.join(format!("{AUTOSTART_FILE}.new"));
        fs::write(&partial, autostart_entry(&program.to_string_lossy()))?;
        fs::rename(&partial, &file)
    } else {
        match fs::remove_file(&file) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// What the icon of the notification area does when it is used.
pub struct TrayActions {
    pub show: Arc<dyn Fn() + Send + Sync>,
    pub quit: Arc<dyn Fn() + Send + Sync>,
}

#[cfg(target_os = "linux")]
mod icon {
    use super::{APP_ID, TrayActions};
    use ksni::blocking::TrayMethods;

    struct Icon {
        actions: TrayActions,
    }

    impl ksni::Tray for Icon {
        fn id(&self) -> String {
            APP_ID.into()
        }

        fn icon_name(&self) -> String {
            APP_ID.into()
        }

        fn title(&self) -> String {
            "OpenCaster".into()
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            (self.actions.show)();
        }

        fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
            use ksni::menu::StandardItem;
            vec![
                StandardItem {
                    label: "Show OpenCaster".into(),
                    icon_name: "window-new".into(),
                    activate: Box::new(|t: &mut Self| (t.actions.show)()),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "Quit".into(),
                    icon_name: "application-exit".into(),
                    activate: Box::new(|t: &mut Self| (t.actions.quit)()),
                    ..Default::default()
                }
                .into(),
            ]
        }
    }

    pub struct Handle(ksni::blocking::Handle<Icon>);

    impl Handle {
        pub fn stop(self) {
            drop(self.0.shutdown());
        }
    }

    pub fn spawn(actions: TrayActions) -> Result<Handle, String> {
        Icon { actions }.spawn().map(Handle).map_err(|e| e.to_string())
    }
}

#[cfg(not(target_os = "linux"))]
mod icon {
    use super::TrayActions;

    pub struct Handle;

    impl Handle {
        pub fn stop(self) {}
    }

    pub fn spawn(_actions: TrayActions) -> Result<Handle, String> {
        Err("the notification area is only supported on Linux".into())
    }
}

/// The icon of the notification area, once it exists.
#[derive(Clone, Default)]
pub struct Tray {
    icon: Arc<Mutex<Option<icon::Handle>>>,
}

impl Tray {
    /// Whether the icon is shown. While it is, closing the window keeps the application running.
    pub fn active(&self) -> bool {
        self.icon.lock().is_ok_and(|i| i.is_some())
    }

    /// Creates the icon on a thread of its own, since the desktop may take a while to answer,
    /// then calls `done` with the outcome. Does nothing when the icon already exists.
    pub fn start(&self, actions: TrayActions, done: impl FnOnce(Result<(), String>) + Send + 'static) {
        if self.active() {
            done(Ok(()));
            return;
        }
        let slot = self.icon.clone();
        std::thread::spawn(move || {
            let outcome = icon::spawn(actions).map(|handle| {
                if let Ok(mut slot) = slot.lock() {
                    *slot = Some(handle);
                }
            });
            done(outcome);
        });
    }

    pub fn stop(&self) {
        let handle = self.icon.lock().ok().and_then(|mut i| i.take());
        if let Some(handle) = handle {
            handle.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_are_quoted_only_when_needed() {
        assert_eq!(exec_quote("/usr/bin/opencaster"), "/usr/bin/opencaster");
        assert_eq!(exec_quote("/home/me/my apps/opencaster"), "\"/home/me/my apps/opencaster\"");
        assert_eq!(exec_quote("/a/$b"), "\"/a/\\$b\"");
        assert_eq!(exec_quote("/a/100%"), "\"/a/100%%\"");
    }

    #[test]
    fn the_autostart_entry_is_created_and_removed_by_the_switch() {
        let dir = tempfile::tempdir().expect("temp dir");
        let autostart = dir.path().join("autostart");
        let program = Path::new("/usr/bin/opencaster");
        set_autostart_in(&autostart, true, program).expect("create");
        let text = fs::read_to_string(autostart.join(AUTOSTART_FILE)).expect("entry");
        assert!(text.contains("Exec=/usr/bin/opencaster\n"));
        assert!(text.contains("Type=Application"));
        set_autostart_in(&autostart, true, program).expect("again");
        set_autostart_in(&autostart, false, program).expect("remove");
        assert!(!autostart.join(AUTOSTART_FILE).exists());
        set_autostart_in(&autostart, false, program).expect("nothing to remove");
    }
}
