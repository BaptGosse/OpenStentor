//! The other Unix systems (BSD, illumos): everything compiles and the demo console works, but
//! there is no access to a real console yet.

use openstentor_i18n::tr_noop;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use crate::discovery::{Bus, NoBus};
use crate::place::Owner;
use crate::safety::{BootEnv, Protection};
use crate::transfer::{Error, Storage, Volume, VolumeKind};

pub use super::unix::{free_space, volume_mark};

pub const BUSY_CODES: &[i32] = &[16];
pub const GONE_CODES: &[i32] = &[2, 5, 6, 19];
pub const HAS_BOOT_PROTECTION: bool = false;
pub const HAS_ACCESS_RULE: bool = false;

pub fn bus() -> Arc<dyn Bus> {
    Arc::new(NoBus)
}

pub fn running_quirks() -> String {
    String::new()
}

pub fn protection(_product_id: u16, _node: &Path) -> Protection {
    Protection::Unprotected
}

pub fn holders(_node: &Path) -> Vec<String> {
    Vec::new()
}

pub fn boot_env() -> BootEnv {
    BootEnv::default()
}

/// Nothing here can say whether a volume of the console is in use, so it is never said to be free.
struct NoStorage;

const NO_STORAGE: &str = tr_noop!("reaching the console's storage is not available on this system");

impl Storage for NoStorage {
    fn attach(&mut self, _: Duration, _: &dyn Fn() -> bool) -> Result<Volume, Error> {
        Err(Error::Unsupported(NO_STORAGE))
    }

    fn detach(&mut self) -> Result<(), Error> {
        Ok(())
    }

    fn release(&mut self) -> Result<(), Error> {
        Err(Error::Unsupported(NO_STORAGE))
    }
}

pub fn storage(_owner: &Owner, _kind: VolumeKind, _read_only: bool) -> Box<dyn Storage> {
    Box::new(NoStorage)
}

pub fn program_file(name: &str) -> PathBuf {
    PathBuf::from(name)
}

pub fn program_dirs() -> Vec<PathBuf> {
    vec!["/usr/local/bin".into(), "/usr/pkg/bin".into()]
}

pub fn quiet(_command: &mut Command) {}

pub fn install_hint(tool: &str) -> Option<&'static str> {
    match tool {
        "ffmpeg" | "ffprobe" => Some("FreeBSD: pkg install ffmpeg, OpenBSD: pkg_add ffmpeg"),
        _ => None,
    }
}

pub fn uptime() -> Option<Duration> {
    None
}

pub fn os_name() -> String {
    std::env::consts::OS.to_string()
}

pub fn kernel_release() -> String {
    String::new()
}

pub fn host_name() -> Option<String> {
    None
}
