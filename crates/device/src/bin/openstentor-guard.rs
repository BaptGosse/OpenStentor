//! Keeps one console from freezing: `openstentor-guard /dev/hidrawN` reads its control interface until
//! it is unplugged. Started by udev and systemd, one per console. See
//! [`openstentor_device::freeze_guard`].

#![forbid(unsafe_code)]

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    use openstentor_device::freeze_guard::{Ended, PROGRAM, Roots};

    let mut args = std::env::args_os().skip(1);
    let (Some(node), None) = (args.next(), args.next()) else {
        eprintln!("usage: {PROGRAM} /dev/hidrawN");
        return ExitCode::from(2);
    };
    match Roots::default().guard(node.as_ref(), || notify("READY=1\nSTATUS=Listening to the console")) {
        Ok(Ended::Unplugged) => ExitCode::SUCCESS,
        Ok(Ended::NotAConsole) => {
            notify("READY=1\nSTATUS=Not a console, nothing to do");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{PROGRAM}: {}: {e}", node.to_string_lossy());
            ExitCode::FAILURE
        }
    }
}

/// Tells the service manager how the guard is doing, when there is one.
#[cfg(target_os = "linux")]
fn notify(state: &str) {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixDatagram};

    let Some(path) = std::env::var_os("NOTIFY_SOCKET") else { return };
    let address = match path.to_str().and_then(|p| p.strip_prefix('@')) {
        Some(name) => SocketAddr::from_abstract_name(name),
        None => SocketAddr::from_pathname(&path),
    };
    let sent = address.and_then(|a| UnixDatagram::unbound()?.send_to_addr(state.as_bytes(), &a));
    if let Err(e) = sent {
        eprintln!("cannot tell the service manager: {e}");
    }
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("openstentor-guard is for Linux: the other systems do not need it");
    ExitCode::FAILURE
}
