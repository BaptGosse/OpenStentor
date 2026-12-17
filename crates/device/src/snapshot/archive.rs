//! The zip container of `.osshow` files, with limits that are the same when writing and reading.
//!
//! An archive that can be written can be read back, and a hostile one is refused before it costs
//! memory: the number of entries is checked before the list is parsed, names are unique and stay
//! inside the archive, and the bytes that come out are counted against a total whatever the
//! archive declares. Nothing is ever extracted to disk by name.

use openstentor_i18n::tr;
use std::fmt;
use std::io::{self, Read, Seek, SeekFrom, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const MIB: u64 = 1024 * 1024;
/// Most sounds a show may hold: one per pad.
pub const MAX_SOUNDS: usize = crate::pads::PAD_COUNT;
/// Most entries: the manifest, the state and the sounds.
pub const MAX_ENTRIES: usize = MAX_SOUNDS + 2;
/// Largest manifest or state.
pub const MAX_DOCUMENT: u64 = 64 * MIB;
/// Largest sound: about 15 minutes in the console's format.
pub const MAX_SOUND: u64 = 256 * MIB;
/// Largest content of an archive once inflated, documents included.
pub const MAX_TOTAL: u64 = 512 * MIB;
/// Largest archive file: the content may be stored as is, the rest is the container.
pub const MAX_FILE: u64 = MAX_TOTAL + MIB;

const END_SIGNATURE: [u8; 4] = *b"PK\x05\x06";
const ZIP64_LOCATOR: [u8; 4] = *b"PK\x06\x07";
const END_SIZE: u64 = 22;
const LOCATOR_SIZE: u64 = 20;
const MAX_DIRECTORY: u32 = 64 * 1024;

#[derive(Debug)]
pub enum ArchiveError {
    Io(io::Error),
    /// Not a zip file, damaged, or not written by OpenStentor.
    Invalid(String),
    TooLarge(String),
    Missing(String),
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ArchiveError::Io(e) => f.write_str(&tr!("could not read the file: {error}", error = e)),
            ArchiveError::Invalid(what) => {
                f.write_str(&tr!("the file is not a valid archive ({what})", what = what))
            }
            ArchiveError::TooLarge(what) => {
                f.write_str(&tr!("{what} is larger than a show file may hold", what = what))
            }
            ArchiveError::Missing(name) => f.write_str(&tr!("the file has no {name}", name = name)),
        }
    }
}

impl std::error::Error for ArchiveError {}

impl From<io::Error> for ArchiveError {
    fn from(e: io::Error) -> Self {
        ArchiveError::Io(e)
    }
}

impl From<zip::result::ZipError> for ArchiveError {
    fn from(e: zip::result::ZipError) -> Self {
        match e {
            zip::result::ZipError::Io(e) => ArchiveError::Io(e),
            other => ArchiveError::Invalid(other.to_string()),
        }
    }
}

/// True for names that stay inside the archive: relative, forward slashes, no `..`.
pub fn is_safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.starts_with('/')
        && !name.contains('\\')
        && !name.contains('\0')
        && name.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Writes entries one after the other, refusing whatever [`ArchiveReader`] would refuse.
pub struct ArchiveWriter<W: Write + Seek> {
    zip: ZipWriter<W>,
    names: Vec<String>,
    total: u64,
}

impl<W: Write + Seek> ArchiveWriter<W> {
    pub fn new(out: W) -> Self {
        ArchiveWriter { zip: ZipWriter::new(out), names: Vec::new(), total: 0 }
    }

    /// Adds a file of at most `limit` bytes, deflated when `compress` is true.
    pub fn add(&mut self, name: &str, data: &[u8], compress: bool, limit: u64) -> Result<(), ArchiveError> {
        if !is_safe_name(name) {
            return Err(ArchiveError::Invalid(tr!("unsafe entry name").into()));
        }
        if self.names.iter().any(|n| n == name) {
            return Err(ArchiveError::Invalid(tr!("duplicate entry name").into()));
        }
        let size = data.len() as u64;
        if size > limit {
            return Err(ArchiveError::TooLarge(name.into()));
        }
        if self.names.len() >= MAX_ENTRIES || self.total.saturating_add(size) > MAX_TOTAL {
            return Err(ArchiveError::TooLarge(tr!("the content").into()));
        }
        let method = if compress { CompressionMethod::Deflated } else { CompressionMethod::Stored };
        self.zip.start_file(name, SimpleFileOptions::default().compression_method(method))?;
        self.zip.write_all(data)?;
        self.names.push(name.into());
        self.total += size;
        Ok(())
    }

    pub fn finish(self) -> Result<W, ArchiveError> {
        Ok(self.zip.finish()?)
    }
}

/// One file of an archive and the size it declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryInfo {
    pub name: String,
    pub size: u64,
}

/// The entries of an archive, read into memory within the limits of this module.
pub struct ArchiveReader<R: Read + Seek> {
    zip: ZipArchive<R>,
    entries: Vec<EntryInfo>,
    /// Bytes that may still come out of this archive.
    budget: u64,
}

/// Refuses, before any entry is listed, a file whose directory is larger than a show needs.
fn check_end<R: Read + Seek>(input: &mut R) -> Result<(), ArchiveError> {
    let invalid = |what: &str| ArchiveError::Invalid(what.into());
    let length = input.seek(SeekFrom::End(0))?;
    if length < END_SIZE {
        return Err(invalid("too short"));
    }
    if length > MAX_FILE {
        return Err(ArchiveError::TooLarge(tr!("the file").into()));
    }
    input.seek(SeekFrom::Start(length - END_SIZE))?;
    let mut end = [0u8; END_SIZE as usize];
    input.read_exact(&mut end)?;
    if end[..4] != END_SIGNATURE || end[20..] != [0, 0] {
        return Err(invalid("no directory at the end of the file"));
    }
    let count = usize::from(u16::from_le_bytes([end[10], end[11]]));
    let directory = u32::from_le_bytes([end[12], end[13], end[14], end[15]]);
    if count > MAX_ENTRIES || directory > MAX_DIRECTORY {
        return Err(ArchiveError::TooLarge(tr!("the list of files").into()));
    }
    if length >= END_SIZE + LOCATOR_SIZE {
        input.seek(SeekFrom::Start(length - END_SIZE - LOCATOR_SIZE))?;
        let mut locator = [0u8; 4];
        input.read_exact(&mut locator)?;
        if locator == ZIP64_LOCATOR {
            return Err(invalid("ZIP64"));
        }
    }
    input.seek(SeekFrom::Start(0))?;
    Ok(())
}

impl<R: Read + Seek> ArchiveReader<R> {
    pub fn new(mut input: R) -> Result<Self, ArchiveError> {
        check_end(&mut input)?;
        let mut zip = ZipArchive::new(input)?;
        if zip.has_duplicate_names() {
            return Err(ArchiveError::Invalid(tr!("duplicate entry name").into()));
        }
        if zip.len() > MAX_ENTRIES {
            return Err(ArchiveError::TooLarge(tr!("the list of files").into()));
        }
        let mut entries = Vec::with_capacity(zip.len());
        let mut total = 0u64;
        for i in 0..zip.len() {
            let file = zip.by_index_raw(i)?;
            let name = file.name()?.into_owned();
            if !is_safe_name(&name) {
                return Err(ArchiveError::Invalid(tr!("unsafe entry name").into()));
            }
            total = total.saturating_add(file.size());
            entries.push(EntryInfo { name, size: file.size() });
        }
        if total > MAX_TOTAL {
            return Err(ArchiveError::TooLarge(tr!("the content").into()));
        }
        Ok(ArchiveReader { zip, entries, budget: MAX_TOTAL })
    }

    pub fn entries(&self) -> &[EntryInfo] {
        &self.entries
    }

    pub fn size_of(&self, name: &str) -> Option<u64> {
        self.entries.iter().find(|e| e.name == name).map(|e| e.size)
    }

    /// Reads one entry of at most `limit` bytes. Its checksum is verified.
    pub fn read(&mut self, name: &str, limit: u64) -> Result<Vec<u8>, ArchiveError> {
        let size = self.size_of(name).ok_or_else(|| ArchiveError::Missing(name.to_string()))?;
        let limit = limit.min(self.budget);
        if size > limit {
            return Err(ArchiveError::TooLarge(name.to_string()));
        }
        let mut data = Vec::new();
        self.zip
            .by_name(name)?
            .take(limit + 1)
            .read_to_end(&mut data)
            .map_err(|_| ArchiveError::Invalid(tr!("{name} is damaged", name = name)))?;
        let read = data.len() as u64;
        if read > limit {
            return Err(ArchiveError::TooLarge(name.to_string()));
        }
        if read != size {
            return Err(ArchiveError::Invalid(tr!("{name} does not have the size it declares", name = name)));
        }
        self.budget -= read;
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn build(entries: &[(&str, &[u8], bool)]) -> Vec<u8> {
        let mut writer = ArchiveWriter::new(Cursor::new(Vec::new()));
        for (name, data, compress) in entries {
            writer.add(name, data, *compress, MAX_SOUND).expect("add");
        }
        writer.finish().expect("finish").into_inner()
    }

    #[test]
    fn entries_round_trip_stored_and_deflated() {
        let text = "hello ".repeat(500);
        let bytes = build(&[
            ("a.txt", text.as_bytes(), true),
            ("sounds/b.bin", &[1, 2, 3], false),
            ("empty", b"", true),
        ]);
        assert!(bytes.len() < text.len());
        let mut reader = ArchiveReader::new(Cursor::new(bytes)).expect("open");
        assert_eq!(reader.entries().len(), 3);
        assert_eq!(reader.read("a.txt", 1 << 20).expect("a"), text.as_bytes());
        assert_eq!(reader.read("sounds/b.bin", 16).expect("b"), vec![1, 2, 3]);
        assert!(reader.read("empty", 16).expect("empty").is_empty());
        assert!(matches!(reader.read("missing", 16), Err(ArchiveError::Missing(_))));
        assert!(matches!(reader.read("a.txt", 10), Err(ArchiveError::TooLarge(_))));
    }

    #[test]
    fn identical_content_gives_identical_bytes() {
        assert_eq!(build(&[("a", b"same", true)]), build(&[("a", b"same", true)]));
    }

    #[test]
    fn the_writer_refuses_what_the_reader_would_refuse() {
        let mut writer = ArchiveWriter::new(Cursor::new(Vec::new()));
        for name in ["../escape", "/abs", "a\\b", ""] {
            assert!(writer.add(name, b"x", false, 10).is_err(), "{name}");
        }
        writer.add("a", b"x", false, 10).expect("add");
        assert!(matches!(writer.add("a", b"x", false, 10), Err(ArchiveError::Invalid(_))));
        assert!(matches!(writer.add("b", b"too long", false, 3), Err(ArchiveError::TooLarge(_))));
        for i in 1..MAX_ENTRIES {
            writer.add(&format!("n{i}"), b"", false, 10).expect("add");
        }
        assert!(matches!(writer.add("one-more", b"", false, 10), Err(ArchiveError::TooLarge(_))));
    }

    #[test]
    fn an_archive_with_too_many_entries_is_refused_before_its_list_is_read() {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for i in 0..=MAX_ENTRIES {
            zip.start_file(format!("n{i}"), SimpleFileOptions::default()).expect("start");
        }
        let bytes = zip.finish().expect("finish").into_inner();
        assert!(matches!(ArchiveReader::new(Cursor::new(bytes)), Err(ArchiveError::TooLarge(_))));
    }

    #[test]
    fn what_comes_out_counts_against_the_total_even_when_an_entry_is_read_again() {
        let data = vec![0u8; 1000];
        let mut reader =
            ArchiveReader::new(Cursor::new(build(&[("zeros", data.as_slice(), true)]))).expect("open");
        reader.budget = 1500;
        assert!(reader.read("zeros", MAX_SOUND).is_ok());
        assert!(matches!(reader.read("zeros", MAX_SOUND), Err(ArchiveError::TooLarge(_))));
    }

    #[test]
    fn damaged_archives_are_refused_and_never_panic() {
        assert!(ArchiveReader::new(Cursor::new(b"not a zip".to_vec())).is_err());
        assert!(ArchiveReader::new(Cursor::new(Vec::new())).is_err());
        let bytes = build(&[("a.txt", b"payload payload payload", false), ("b.txt", b"more", true)]);
        let at = bytes.windows(7).position(|w| w == b"payload").expect("stored");
        let mut damaged = bytes.clone();
        damaged[at + 3] ^= 0xFF;
        let mut reader = ArchiveReader::new(Cursor::new(damaged)).expect("directory intact");
        assert!(matches!(reader.read("a.txt", 1024), Err(ArchiveError::Invalid(_))));
        for cut in 0..bytes.len() {
            assert!(ArchiveReader::new(Cursor::new(bytes[..cut].to_vec())).is_err());
        }
    }
}
