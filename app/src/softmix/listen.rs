//! Listening to a mix on this computer, to check it: the mix is played on the default output of the
//! computer. Microphones are in the mix, so it is meant for headphones.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use openstentor_i18n::tr;

/// Plays a mix until it is dropped.
pub struct Listener {
    mix: u16,
    stop: Arc<AtomicBool>,
}

impl Listener {
    pub fn mix(&self) -> u16 {
        self.mix
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
impl Listener {
    /// Starts playing the software mix `mix`.
    pub fn start(mix: u16) -> Result<Listener, String> {
        use std::io::Write;
        use std::process::{Command, Stdio};
        use std::sync::mpsc::RecvTimeoutError;
        use std::time::Duration;

        use crate::lan::bus::{Bus, ChannelSet, ConsoleProvider, mix_source};

        let program = openstentor_device::transfer::find_program("pw-cat")
            .or_else(|| openstentor_device::transfer::find_program("pw-play"))
            .ok_or_else(|| tr!("{tool} is not installed", tool = "pw-cat"))?;
        let bus = Bus::new(ChannelSet(vec![mix_source(mix)]), Arc::new(ConsoleProvider));
        let subscription = bus.subscribe()?;
        let channels = bus.width().max(1).to_string();
        let mut child = Command::new(program)
            .args([
                "--playback",
                "--raw",
                "--rate",
                "48000",
                "--channels",
                &channels,
                "--format",
                "f32",
                "--latency",
                "960",
                "-P",
                "{ application.name = \"OpenStentor\" media.name = \"Mix check\" }",
                "-",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| tr!("Cannot start {program}: {error}", program = "pw-cat", error = "no"))?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        std::thread::spawn(move || {
            let Some(mut stdin) = child.stdin.take() else { return };
            while !flag.load(Ordering::Acquire) {
                match subscription.rx.recv_timeout(Duration::from_millis(100)) {
                    Ok(chunk) => {
                        let bytes: Vec<u8> = chunk.iter().flat_map(|s| s.to_le_bytes()).collect();
                        if stdin.write_all(&bytes).is_err() {
                            break;
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            drop(stdin);
            let _ = child.kill();
            let _ = child.wait();
        });
        Ok(Listener { mix, stop })
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
impl Listener {
    pub fn start(_mix: u16) -> Result<Listener, String> {
        Err(tr!("Listening here is not available on this system yet"))
    }
}
