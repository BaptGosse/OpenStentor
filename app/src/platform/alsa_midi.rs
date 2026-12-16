//! The MIDI ports of the consoles through the ALSA raw MIDI device files.
//!
//! A console is a class-compliant USB MIDI device, so the kernel exposes it as
//! `/dev/snd/midiC<card>D0`. Reading and writing that file needs no library, which keeps the build
//! light; the card is found in `/proc/asound/cards`.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use openstentor_device::place::Place;
use rustix::fs::OFlags;

use crate::api::midi::{Port, is_console_port};

const POLL: Duration = Duration::from_millis(10);

/// Card numbers of the consoles in the text of `/proc/asound/cards`.
pub fn parse_cards(text: &str) -> Vec<u32> {
    let mut cards: Vec<(u32, String)> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        let header = trimmed
            .split_whitespace()
            .next()
            .and_then(|n| n.parse::<u32>().ok())
            .filter(|_| trimmed.contains('['));
        match header {
            Some(n) => cards.push((n, trimmed.to_lowercase())),
            None => {
                if let Some(last) = cards.last_mut() {
                    last.1.push(' ');
                    last.1.push_str(&trimmed.to_lowercase());
                }
            }
        }
    }
    cards.into_iter().filter(|(_, text)| is_console_port(text)).map(|(n, _)| n).collect()
}

/// The MIDI port of every console, with the place of its sound card.
pub fn ports() -> Vec<Port> {
    let cards = fs::read_to_string("/proc/asound/cards").map(|t| parse_cards(&t)).unwrap_or_default();
    cards
        .into_iter()
        .map(|card| Port {
            path: PathBuf::from(format!("/dev/snd/midiC{card}D0")),
            place: Place::in_sysfs(Path::new("/sys"), format!("class/sound/card{card}")),
        })
        .filter(|port| port.path.exists())
        .collect()
}

/// Gives the bytes the console sends to `on_bytes` until `stop` is set or the port disappears.
pub fn read(path: &Path, stop: &AtomicBool, on_bytes: &mut dyn FnMut(&[u8])) -> io::Result<()> {
    let nonblocking = OFlags::NONBLOCK.bits().cast_signed();
    let mut file = OpenOptions::new().read(true).custom_flags(nonblocking).open(path)?;
    let mut buffer = [0u8; 256];
    while !stop.load(Ordering::Relaxed) {
        match file.read(&mut buffer) {
            Ok(0) => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the MIDI port closed")),
            Ok(n) => on_bytes(&buffer[..n]),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => thread::sleep(POLL),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    OpenOptions::new().write(true).open(path)?.write_all(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARDS: &str = " 0 [CODEC          ]: USB-Audio - USB AUDIO  CODEC\n                      BurrBrown from Texas Instruments USB AUDIO  CODEC at usb-0000:37:00.4-1.4, full\n 1 [NVidia         ]: HDA-Intel - HDA NVidia\n                      HDA NVidia at 0xdd080000 irq 48\n 4 [II             ]: USB-Audio - RODECaster Pro II\n                      R\u{d8}DE RODECaster Pro II at usb-0000:37:00.4-1.1, high speed\n";

    #[test]
    fn the_console_card_is_found() {
        assert_eq!(parse_cards(CARDS), [4]);
        let two = format!("{CARDS} 5 [Duo            ]: USB-Audio - RODECaster Duo\n");
        assert_eq!(parse_cards(&two), [4, 5], "which one is whose is for the place to say");
        assert!(parse_cards(" 0 [CODEC ]: USB-Audio - USB AUDIO  CODEC\n").is_empty());
        assert!(parse_cards("").is_empty());
    }
}
