//! The encodes made by `ffmpeg`: sound goes in as raw float samples, the stream comes out.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use openstentor_device::platform;
use openstentor_i18n::tr;

use super::bus::{RATE, Subscription};

/// How a stream is encoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    Mp3,
    Opus,
    Aac,
    /// FLAC in an Ogg container: lossless.
    Flac,
    /// Plain 16-bit samples in a WAV stream: the lowest delay, and no ffmpeg needed.
    Wav,
}

impl Codec {
    pub const ALL: [Codec; 5] = [Codec::Mp3, Codec::Opus, Codec::Aac, Codec::Flac, Codec::Wav];

    pub fn slug(self) -> &'static str {
        match self {
            Codec::Mp3 => "mp3",
            Codec::Opus => "opus",
            Codec::Aac => "aac",
            Codec::Flac => "flac",
            Codec::Wav => "wav",
        }
    }

    pub fn from_slug(slug: &str) -> Codec {
        Codec::ALL.into_iter().find(|c| c.slug() == slug).unwrap_or(Codec::Mp3)
    }

    pub fn content_type(self) -> &'static str {
        match self {
            Codec::Mp3 => "audio/mpeg",
            Codec::Opus | Codec::Flac => "audio/ogg",
            Codec::Aac => "audio/aac",
            Codec::Wav => "audio/wav",
        }
    }

    /// The ffmpeg encoder, `None` for WAV which needs none.
    pub fn encoder(self) -> Option<&'static str> {
        match self {
            Codec::Mp3 => Some("libmp3lame"),
            Codec::Opus => Some("libopus"),
            Codec::Aac => Some("aac"),
            Codec::Flac => Some("flac"),
            Codec::Wav => None,
        }
    }

    /// Bit rates in kbit/s the codec takes, `None` when it has none (lossless).
    pub fn bitrates(self) -> Option<(u32, u32)> {
        match self {
            Codec::Mp3 | Codec::Aac => Some((32, 320)),
            Codec::Opus => Some((6, 510)),
            Codec::Flac | Codec::Wav => None,
        }
    }

    /// Most channels the codec holds.
    pub fn max_channels(self) -> usize {
        match self {
            Codec::Mp3 | Codec::Aac => 2,
            Codec::Opus | Codec::Flac => 8,
            Codec::Wav => 256,
        }
    }

    /// Whether a variable bit rate is offered.
    pub fn has_vbr(self) -> bool {
        matches!(self, Codec::Mp3 | Codec::Opus | Codec::Aac)
    }

    pub fn needs_ffmpeg(self) -> bool {
        self != Codec::Wav
    }

    /// The sample rates the codec takes among 48 and 44.1 kHz.
    pub fn takes_rate(self, rate: u32) -> bool {
        match self {
            Codec::Opus => rate == 48_000,
            _ => matches!(rate, 48_000 | 44_100),
        }
    }
}

/// What the encode makes of the sound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Format {
    pub codec: Codec,
    pub kbps: u32,
    pub vbr: bool,
    pub rate: u32,
    /// Channels of the stream, 0 for as many as the sound has; MP3 and AAC are cut to two, Opus and
    /// FLAC to eight.
    pub channels: usize,
}

impl Format {
    pub fn new(codec: Codec) -> Format {
        Format { codec, kbps: 128, vbr: false, rate: RATE, channels: 2 }
    }

    /// The LAME quality (`-q:a`) closest to a bit rate.
    pub fn lame_quality(kbps: u32) -> u32 {
        match kbps {
            245.. => 0,
            225.. => 1,
            190.. => 2,
            175.. => 3,
            165.. => 4,
            130.. => 5,
            115.. => 6,
            100.. => 7,
            85.. => 8,
            _ => 9,
        }
    }

    /// The arguments of ffmpeg: raw stereo float at 48 kHz on its standard input, the stream on its
    /// standard output.
    pub fn args(&self, input: usize) -> Vec<OsString> {
        let rate = if self.codec.takes_rate(self.rate) { self.rate } else { RATE };
        let kbps = match self.codec.bitrates() {
            Some((low, high)) => self.kbps.clamp(low, high),
            None => 0,
        };
        let mut args: Vec<String> =
            ["-hide_banner", "-nostdin", "-loglevel", "error", "-fflags", "+nobuffer", "-f", "f32le"]
                .map(String::from)
                .into();
        args.extend(["-ar".into(), "48000".into(), "-ac".into(), input.max(1).to_string()]);
        args.extend(["-i", "pipe:0", "-vn"].map(String::from));
        let wanted = if self.channels == 0 { input } else { self.channels };
        args.extend(["-ac".into(), wanted.clamp(1, self.codec.max_channels()).to_string()]);
        args.extend(["-ar".into(), rate.to_string()]);
        match self.codec {
            Codec::Mp3 => {
                args.extend(["-c:a", "libmp3lame"].map(String::from));
                if self.vbr {
                    args.extend(["-q:a".into(), Format::lame_quality(kbps).to_string()]);
                } else {
                    args.extend(["-b:a".into(), format!("{kbps}k")]);
                }
                args.extend(["-write_xing", "0", "-f", "mp3"].map(String::from));
            }
            Codec::Opus => {
                args.extend(["-c:a", "libopus", "-application", "audio"].map(String::from));
                args.extend(["-b:a".into(), format!("{kbps}k")]);
                args.extend(["-vbr".into(), if self.vbr { "on" } else { "off" }.into()]);
                args.extend(["-f", "ogg"].map(String::from));
            }
            Codec::Aac => {
                args.extend(["-c:a", "aac"].map(String::from));
                if self.vbr {
                    args.extend(["-q:a".into(), "2".into()]);
                } else {
                    args.extend(["-b:a".into(), format!("{kbps}k")]);
                }
                args.extend(["-f", "adts"].map(String::from));
            }
            Codec::Flac => args.extend(["-c:a", "flac", "-f", "ogg"].map(String::from)),
            Codec::Wav => args.extend(["-c:a", "pcm_s16le", "-f", "wav"].map(String::from)),
        }
        args.extend(["-flush_packets", "1", "pipe:1"].map(String::from));
        args.into_iter().map(OsString::from).collect()
    }
}

/// ffmpeg, on the path, in the usual places of the system or next to this program.
pub fn find() -> Option<PathBuf> {
    if let Some(found) = openstentor_device::transfer::find_program("ffmpeg") {
        return Some(found);
    }
    let beside =
        std::env::current_exe().ok()?.parent()?.join(if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" });
    beside.is_file().then_some(beside)
}

/// What to say when ffmpeg is not there, with the way to get it on this system.
pub fn missing() -> String {
    if cfg!(windows) {
        tr!("ffmpeg is not installed. Install it with: winget install ffmpeg")
    } else if cfg!(target_os = "macos") {
        tr!("ffmpeg is not installed. Install it with: brew install ffmpeg")
    } else {
        tr!("ffmpeg is not installed. Install the ffmpeg package of your distribution")
    }
}

/// The text `ffmpeg -encoders` prints.
pub fn encoders(ffmpeg: &Path) -> String {
    platform::command(ffmpeg)
        .args(["-hide_banner", "-encoders"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// The listing of `ffmpeg -encoders`, asked once per program: a check is made at each change of
/// the settings, on the thread of the interface, and starting ffmpeg takes a moment. A listing that
/// came back empty is not kept, so that a failure is tried again.
pub fn encoders_of(ffmpeg: &Path) -> String {
    static KNOWN: OnceLock<Mutex<HashMap<PathBuf, String>>> = OnceLock::new();
    let known = KNOWN.get_or_init(Mutex::default);
    if let Some(listing) = known.lock().unwrap_or_else(|e| e.into_inner()).get(ffmpeg) {
        return listing.clone();
    }
    let listing = encoders(ffmpeg);
    if !listing.trim().is_empty() {
        known.lock().unwrap_or_else(|e| e.into_inner()).insert(ffmpeg.to_path_buf(), listing.clone());
    }
    listing
}

/// Whether an `ffmpeg -encoders` listing has the encoder.
pub fn has_encoder(listing: &str, name: &str) -> bool {
    listing.lines().any(|l| l.split_whitespace().nth(1) == Some(name))
}

/// Checks that ffmpeg can make `codec`; the message says what is missing.
pub fn check(ffmpeg: Option<&Path>, codec: Codec) -> Result<(), String> {
    let Some(encoder) = codec.encoder() else { return Ok(()) };
    let ffmpeg = ffmpeg.ok_or_else(missing)?;
    if has_encoder(&encoders_of(ffmpeg), encoder) {
        Ok(())
    } else {
        Err(tr!(
            "This ffmpeg cannot make {codec}: its {encoder} encoder is missing",
            codec = codec.slug(),
            encoder = encoder
        ))
    }
}

/// An ffmpeg that encodes what a bus gives, until it is dropped.
pub struct Pipeline {
    stop: Arc<AtomicBool>,
    child: Child,
}

/// Called with each piece of the stream ffmpeg writes.
pub type Output = Box<dyn FnMut(&[u8]) + Send>;

impl Pipeline {
    /// Starts `ffmpeg` with `args`, feeds it the sound of `sub`, and hands what it writes to
    /// `output`. `ended` is called when the sound or the encode stops without having been asked to.
    pub fn start(
        ffmpeg: &Path,
        args: Vec<OsString>,
        sub: Subscription,
        mut output: Output,
        ended: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Pipeline, String> {
        let mut child = platform::command(ffmpeg)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| tr!("Cannot start {program}: {error}", program = "ffmpeg", error = e))?;
        let (Some(mut stdin), Some(mut stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(tr!("Cannot start {program}: {error}", program = "ffmpeg", error = "no pipe"));
        };
        let stop = Arc::new(AtomicBool::new(false));
        let (flag, over) = (stop.clone(), ended.clone());
        thread::spawn(move || {
            let mut bytes = Vec::new();
            while !flag.load(Ordering::Relaxed) {
                match sub.rx.recv_timeout(Duration::from_millis(200)) {
                    Ok(chunk) => {
                        bytes.clear();
                        bytes.extend(chunk.iter().flat_map(|s| s.to_le_bytes()));
                        if stdin.write_all(&bytes).is_err() {
                            break;
                        }
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
            if !flag.load(Ordering::Relaxed) {
                over();
            }
        });
        let flag = stop.clone();
        thread::spawn(move || {
            let mut buffer = vec![0u8; 16 * 1024];
            while let Ok(n) = stdout.read(&mut buffer) {
                if n == 0 {
                    break;
                }
                output(&buffer[..n]);
            }
            if !flag.load(Ordering::Relaxed) {
                ended();
            }
        });
        Ok(Pipeline { stop, child })
    }
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(args: &[OsString]) -> String {
        args.iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn the_default_stream_is_mp3_at_128() {
        let line = text(&Format::new(Codec::Mp3).args(2));
        assert!(line.contains("-c:a libmp3lame -b:a 128k"), "{line}");
        assert!(line.contains("-ac 2 -ar 48000 -c:a"), "{line}");
        assert!(line.ends_with("-flush_packets 1 pipe:1"), "{line}");
    }

    #[test]
    fn the_bit_rate_stays_in_the_range_of_the_codec() {
        let high = Format { kbps: 900, ..Format::new(Codec::Mp3) };
        assert!(text(&high.args(2)).contains("-b:a 320k"));
        let low = Format { kbps: 1, ..Format::new(Codec::Opus) };
        assert!(text(&low.args(2)).contains("-b:a 6k"));
    }

    #[test]
    fn each_codec_has_its_container_and_content_type() {
        let cases = [
            (Codec::Mp3, "-f mp3", "audio/mpeg"),
            (Codec::Opus, "-f ogg", "audio/ogg"),
            (Codec::Aac, "-f adts", "audio/aac"),
            (Codec::Flac, "-c:a flac -f ogg", "audio/ogg"),
            (Codec::Wav, "-f wav", "audio/wav"),
        ];
        for (codec, flag, content_type) in cases {
            assert!(text(&Format::new(codec).args(2)).contains(flag), "{codec:?}");
            assert_eq!(codec.content_type(), content_type);
            assert_eq!(Codec::from_slug(codec.slug()), codec);
        }
    }

    #[test]
    fn variable_bit_rate_uses_the_quality_scale() {
        let vbr = Format { vbr: true, kbps: 320, ..Format::new(Codec::Mp3) };
        assert!(text(&vbr.args(2)).contains("-q:a 0"));
        assert_eq!(Format::lame_quality(190), 2);
        assert_eq!(Format::lame_quality(64), 9);
        let opus = Format { vbr: true, ..Format::new(Codec::Opus) };
        assert!(text(&opus.args(2)).contains("-vbr on"));
    }

    #[test]
    fn opus_stays_at_48_khz_and_mono_is_asked_for() {
        let opus = Format { rate: 44_100, channels: 1, ..Format::new(Codec::Opus) };
        let line = text(&opus.args(2));
        assert!(line.contains("-ac 1 -ar 48000 -c:a libopus"), "{line}");
        let mp3 = Format { rate: 44_100, ..Format::new(Codec::Mp3) };
        assert!(text(&mp3.args(2)).contains("-ac 2 -ar 44100"));
    }

    #[test]
    fn more_channels_go_in_and_the_codec_cuts_what_it_cannot_hold() {
        let wide = Format { channels: 20, ..Format::new(Codec::Flac) };
        assert!(text(&wide.args(20)).contains("-ac 20 -i pipe:0 -vn -ac 8"));
        let mp3 = Format { channels: 6, ..Format::new(Codec::Mp3) };
        assert!(text(&mp3.args(6)).contains("-vn -ac 2"));
        assert_eq!(Codec::Wav.max_channels(), 256);
    }

    #[cfg(unix)]
    #[test]
    fn ffmpeg_is_asked_for_its_encoders_only_once() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("dir");
        let counter = dir.path().join("runs");
        let program = dir.path().join("fake-ffmpeg");
        std::fs::write(
            &program,
            format!("#!/bin/sh\necho run >> '{}'\necho ' A....D libmp3lame  MP3'\n", counter.display()),
        )
        .expect("script");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("mode");
        let mut tries = 0;
        while check(Some(&program), Codec::Mp3).is_err() && tries < 20 {
            tries += 1;
            thread::sleep(Duration::from_millis(50));
        }
        assert!(check(Some(&program), Codec::Mp3).is_ok());
        assert!(check(Some(&program), Codec::Mp3).is_ok());
        assert!(check(Some(&program), Codec::Opus).is_err());
        assert_eq!(std::fs::read_to_string(&counter).expect("runs").lines().count(), 1);
    }

    #[test]
    fn the_encoders_are_read_from_the_listing() {
        let listing = " A....D libmp3lame           libmp3lame MP3\n A....D aac AAC\n V....D libx264 x\n";
        assert!(has_encoder(listing, "libmp3lame"));
        assert!(has_encoder(listing, "aac"));
        assert!(!has_encoder(listing, "libopus"));
        assert!(check(None, Codec::Wav).is_ok());
        assert!(check(None, Codec::Mp3).is_err());
    }
}
