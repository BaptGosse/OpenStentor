//! A minimal ZIP container shared by `.ocshow` and `.ocboard` files.
//!
//! Only what these files need is supported: files stored or deflated, UTF-8 names, no ZIP64, no
//! encryption, no multi-disk archives. Entries are read into memory with an explicit size
//! limit and are never extracted to disk by name, so a hostile archive cannot write anywhere
//! nor expand without bound.

use std::fmt;
use std::io::{self, Read, Seek, SeekFrom, Write};

use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;

const LOCAL_SIGNATURE: u32 = 0x0403_4b50;
const CENTRAL_SIGNATURE: u32 = 0x0201_4b50;
const END_SIGNATURE: u32 = 0x0605_4b50;
const END_SIZE: usize = 22;
const LOCAL_SIZE: usize = 30;
const CENTRAL_SIZE: usize = 46;
const UTF8_FLAG: u16 = 0x0800;
const ENCRYPTED_FLAG: u16 = 0x0001;
const STORED: u16 = 0;
const DEFLATED: u16 = 8;
/// 1980-01-01, so that the same content always gives the same bytes.
const DOS_DATE: u16 = 0x0021;
const MAX_COMMENT: u64 = 65_535;

/// Most entries an archive may hold.
pub const MAX_ENTRIES: usize = 4096;
/// Largest manifest or state entry read.
pub const MAX_DOCUMENT: u64 = 64 * 1024 * 1024;
/// Largest sound entry read.
pub const MAX_SOUND: u64 = 256 * 1024 * 1024;

#[derive(Debug)]
pub enum ArchiveError {
    Io(io::Error),
    /// Not a ZIP file, or damaged.
    Invalid(&'static str),
    /// A feature this container does not use (encryption, ZIP64, other compression).
    Unsupported(&'static str),
    TooLarge(String),
    Missing(String),
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ArchiveError::Io(e) => write!(f, "could not read the file: {e}"),
            ArchiveError::Invalid(what) => write!(f, "the file is not a valid archive ({what})"),
            ArchiveError::Unsupported(what) => write!(f, "the archive uses an unsupported feature ({what})"),
            ArchiveError::TooLarge(name) => write!(f, "the archive entry {name} is too large"),
            ArchiveError::Missing(name) => write!(f, "the archive has no {name}"),
        }
    }
}

impl std::error::Error for ArchiveError {}

impl From<io::Error> for ArchiveError {
    fn from(e: io::Error) -> Self {
        ArchiveError::Io(e)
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

struct Written {
    name: String,
    method: u16,
    crc: u32,
    compressed: u32,
    size: u32,
    offset: u32,
}

/// Writes entries one after the other, then the central directory with [`ArchiveWriter::finish`].
pub struct ArchiveWriter<W: Write> {
    out: W,
    position: u64,
    entries: Vec<Written>,
}

fn put16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn put32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

impl<W: Write> ArchiveWriter<W> {
    pub fn new(out: W) -> Self {
        ArchiveWriter { out, position: 0, entries: Vec::new() }
    }

    /// Adds a file; it is deflated when that makes it smaller and `compress` is true.
    pub fn add(&mut self, name: &str, data: &[u8], compress: bool) -> Result<(), ArchiveError> {
        if !is_safe_name(name) {
            return Err(ArchiveError::Invalid("unsafe entry name"));
        }
        if self.entries.len() >= MAX_ENTRIES {
            return Err(ArchiveError::TooLarge("archive".into()));
        }
        let size = u32::try_from(data.len()).map_err(|_| ArchiveError::TooLarge(name.into()))?;
        let offset = u32::try_from(self.position).map_err(|_| ArchiveError::TooLarge(name.into()))?;
        let mut method = STORED;
        let mut body = data.to_vec();
        if compress && !data.is_empty() {
            let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(data)?;
            let packed = encoder.finish()?;
            if packed.len() < data.len() {
                method = DEFLATED;
                body = packed;
            }
        }
        let compressed = u32::try_from(body.len()).map_err(|_| ArchiveError::TooLarge(name.into()))?;
        let crc = crc32fast::hash(data);
        let mut header = Vec::with_capacity(LOCAL_SIZE + name.len());
        put32(&mut header, LOCAL_SIGNATURE);
        put16(&mut header, 20);
        put16(&mut header, UTF8_FLAG);
        put16(&mut header, method);
        put16(&mut header, 0);
        put16(&mut header, DOS_DATE);
        put32(&mut header, crc);
        put32(&mut header, compressed);
        put32(&mut header, size);
        put16(&mut header, name.len() as u16);
        put16(&mut header, 0);
        header.extend_from_slice(name.as_bytes());
        self.out.write_all(&header)?;
        self.out.write_all(&body)?;
        self.position += (header.len() + body.len()) as u64;
        self.entries.push(Written { name: name.into(), method, crc, compressed, size, offset });
        Ok(())
    }

    /// Writes the central directory and returns the underlying writer.
    pub fn finish(mut self) -> Result<W, ArchiveError> {
        let start = u32::try_from(self.position).map_err(|_| ArchiveError::TooLarge("archive".into()))?;
        let mut directory = Vec::new();
        for e in &self.entries {
            put32(&mut directory, CENTRAL_SIGNATURE);
            put16(&mut directory, 20);
            put16(&mut directory, 20);
            put16(&mut directory, UTF8_FLAG);
            put16(&mut directory, e.method);
            put16(&mut directory, 0);
            put16(&mut directory, DOS_DATE);
            put32(&mut directory, e.crc);
            put32(&mut directory, e.compressed);
            put32(&mut directory, e.size);
            put16(&mut directory, e.name.len() as u16);
            put16(&mut directory, 0);
            put16(&mut directory, 0);
            put16(&mut directory, 0);
            put16(&mut directory, 0);
            put32(&mut directory, 0);
            put32(&mut directory, e.offset);
            directory.extend_from_slice(e.name.as_bytes());
        }
        let mut end = Vec::new();
        put32(&mut end, END_SIGNATURE);
        put16(&mut end, 0);
        put16(&mut end, 0);
        put16(&mut end, self.entries.len() as u16);
        put16(&mut end, self.entries.len() as u16);
        put32(&mut end, directory.len() as u32);
        put32(&mut end, start);
        put16(&mut end, 0);
        self.out.write_all(&directory)?;
        self.out.write_all(&end)?;
        self.out.flush()?;
        Ok(self.out)
    }
}

/// One file of an archive, as listed by its central directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryInfo {
    pub name: String,
    pub size: u64,
    compressed: u64,
    offset: u64,
    method: u16,
    crc: u32,
}

/// Random access to the entries of an archive.
pub struct ArchiveReader<R: Read + Seek> {
    input: R,
    entries: Vec<EntryInfo>,
}

fn le16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

impl<R: Read + Seek> ArchiveReader<R> {
    pub fn new(mut input: R) -> Result<Self, ArchiveError> {
        let length = input.seek(SeekFrom::End(0))?;
        if length < END_SIZE as u64 {
            return Err(ArchiveError::Invalid("too short"));
        }
        let tail_size = length.min(END_SIZE as u64 + MAX_COMMENT);
        input.seek(SeekFrom::Start(length - tail_size))?;
        let mut tail = vec![0u8; tail_size as usize];
        input.read_exact(&mut tail)?;
        let end = (0..=tail.len() - END_SIZE)
            .rev()
            .find(|&i| le32(&tail, i) == END_SIGNATURE)
            .ok_or(ArchiveError::Invalid("no end of central directory"))?;
        let count = usize::from(le16(&tail, end + 10));
        let size = u64::from(le32(&tail, end + 12));
        let start = u64::from(le32(&tail, end + 16));
        if le16(&tail, end + 4) != 0 || le16(&tail, end + 6) != 0 {
            return Err(ArchiveError::Unsupported("multi-disk archive"));
        }
        if count == 0xFFFF || size == 0xFFFF_FFFF || start == 0xFFFF_FFFF {
            return Err(ArchiveError::Unsupported("ZIP64"));
        }
        if count > MAX_ENTRIES || start.saturating_add(size) > length {
            return Err(ArchiveError::Invalid("inconsistent directory"));
        }
        input.seek(SeekFrom::Start(start))?;
        let mut directory = vec![0u8; size as usize];
        input.read_exact(&mut directory)?;
        let mut entries = Vec::with_capacity(count);
        let mut at = 0usize;
        for _ in 0..count {
            let header =
                directory.get(at..at + CENTRAL_SIZE).ok_or(ArchiveError::Invalid("short directory"))?;
            if le32(header, 0) != CENTRAL_SIGNATURE {
                return Err(ArchiveError::Invalid("bad directory entry"));
            }
            let flags = le16(header, 8);
            let method = le16(header, 10);
            let crc = le32(header, 16);
            let compressed = le32(header, 20);
            let uncompressed = le32(header, 24);
            let name_length = usize::from(le16(header, 28));
            let extra = usize::from(le16(header, 30));
            let comment = usize::from(le16(header, 32));
            let offset = le32(header, 42);
            if flags & ENCRYPTED_FLAG != 0 {
                return Err(ArchiveError::Unsupported("encryption"));
            }
            if method != STORED && method != DEFLATED {
                return Err(ArchiveError::Unsupported("compression method"));
            }
            if compressed == 0xFFFF_FFFF || uncompressed == 0xFFFF_FFFF || offset == 0xFFFF_FFFF {
                return Err(ArchiveError::Unsupported("ZIP64"));
            }
            let name_bytes = directory
                .get(at + CENTRAL_SIZE..at + CENTRAL_SIZE + name_length)
                .ok_or(ArchiveError::Invalid("short directory"))?;
            let name =
                String::from_utf8(name_bytes.to_vec()).map_err(|_| ArchiveError::Invalid("entry name"))?;
            at += CENTRAL_SIZE + name_length + extra + comment;
            if name.ends_with('/') {
                continue;
            }
            if !is_safe_name(&name) {
                return Err(ArchiveError::Invalid("unsafe entry name"));
            }
            if entries.iter().any(|e: &EntryInfo| e.name == name) {
                return Err(ArchiveError::Invalid("duplicate entry name"));
            }
            entries.push(EntryInfo {
                name,
                size: u64::from(uncompressed),
                compressed: u64::from(compressed),
                offset: u64::from(offset),
                method,
                crc,
            });
        }
        Ok(ArchiveReader { input, entries })
    }

    pub fn entries(&self) -> &[EntryInfo] {
        &self.entries
    }

    pub fn contains(&self, name: &str) -> bool {
        self.entries.iter().any(|e| e.name == name)
    }

    /// Reads one entry, refusing it when it declares more than `limit` bytes or when what
    /// comes out does not match the declared size and checksum.
    pub fn read(&mut self, name: &str, limit: u64) -> Result<Vec<u8>, ArchiveError> {
        let entry = self
            .entries
            .iter()
            .find(|e| e.name == name)
            .cloned()
            .ok_or_else(|| ArchiveError::Missing(name.to_string()))?;
        if entry.size > limit {
            return Err(ArchiveError::TooLarge(name.to_string()));
        }
        self.input.seek(SeekFrom::Start(entry.offset))?;
        let mut header = [0u8; LOCAL_SIZE];
        self.input.read_exact(&mut header)?;
        if le32(&header, 0) != LOCAL_SIGNATURE {
            return Err(ArchiveError::Invalid("bad local header"));
        }
        let skip = i64::from(le16(&header, 26)) + i64::from(le16(&header, 28));
        self.input.seek(SeekFrom::Current(skip))?;
        let packed = (&mut self.input).take(entry.compressed);
        let mut data = Vec::with_capacity(usize::try_from(entry.size).unwrap_or(0));
        match entry.method {
            STORED => {
                packed.take(entry.size + 1).read_to_end(&mut data)?;
            }
            _ => {
                DeflateDecoder::new(packed).take(entry.size + 1).read_to_end(&mut data)?;
            }
        }
        if data.len() as u64 != entry.size || crc32fast::hash(&data) != entry.crc {
            return Err(ArchiveError::Invalid("entry does not match its checksum"));
        }
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn build(entries: &[(&str, &[u8], bool)]) -> Vec<u8> {
        let mut writer = ArchiveWriter::new(Vec::new());
        for (name, data, compress) in entries {
            writer.add(name, data, *compress).expect("add");
        }
        writer.finish().expect("finish")
    }

    #[test]
    fn entries_round_trip_stored_and_deflated() {
        let text = "hello ".repeat(500);
        let bytes = build(&[
            ("a.txt", text.as_bytes(), true),
            ("sounds/b.bin", &[1, 2, 3], false),
            ("empty", b"", true),
        ]);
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
        let one = build(&[("a", b"same", true)]);
        let two = build(&[("a", b"same", true)]);
        assert_eq!(one, two);
    }

    #[test]
    fn damaged_and_hostile_archives_are_refused() {
        assert!(ArchiveReader::new(Cursor::new(b"not a zip".to_vec())).is_err());
        assert!(ArchiveReader::new(Cursor::new(Vec::new())).is_err());
        let mut bytes = build(&[("a.txt", b"payload payload payload", false)]);
        bytes[LOCAL_SIZE + 5 + 3] ^= 0xFF;
        let mut reader = ArchiveReader::new(Cursor::new(bytes)).expect("directory intact");
        assert!(matches!(reader.read("a.txt", 1024), Err(ArchiveError::Invalid(_))));
        let mut writer = ArchiveWriter::new(Vec::new());
        assert!(writer.add("../escape", b"x", false).is_err());
        assert!(writer.add("/abs", b"x", false).is_err());
        assert!(writer.add("a\\b", b"x", false).is_err());
    }

    #[test]
    fn truncated_archives_never_panic() {
        let bytes = build(&[("a.txt", b"some content here", true), ("b.txt", b"more", false)]);
        for cut in 0..bytes.len() {
            let _ = ArchiveReader::new(Cursor::new(bytes[..cut].to_vec()));
        }
    }
}
