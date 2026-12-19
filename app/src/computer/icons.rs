//! Application icons from the freedesktop icon theme, found without any dependency beyond the PNG
//! decoder the application already has. Vector icons and unusual layouts fall back to a letter.

use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Decoded pixels, 8 bits per channel, RGBA.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

const SIZES: [&str; 6] = ["48x48", "64x64", "32x32", "128x128", "256x256", "24x24"];
const LARGEST_FILE: u64 = 400 * 1024;

/// Folders that hold `icons/` and `pixmaps/`: the user's, then `XDG_DATA_DIRS`.
fn data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    match std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()) {
        Some(home) => dirs.push(home),
        None => {
            if let Some(home) = std::env::var_os("HOME") {
                dirs.push(PathBuf::from(home).join(".local/share"));
            }
        }
    }
    match std::env::var_os("XDG_DATA_DIRS") {
        Some(list) if !list.is_empty() => dirs.extend(std::env::split_paths(&list)),
        _ => dirs.extend(["/usr/local/share", "/usr/share"].map(PathBuf::from)),
    }
    dirs
}

fn candidates(name: &str, dirs: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for dir in dirs {
        for size in SIZES {
            out.push(dir.join("icons/hicolor").join(size).join("apps").join(format!("{name}.png")));
        }
        out.push(dir.join("pixmaps").join(format!("{name}.png")));
    }
    out
}

/// Whether `name` can be a file name inside an icon folder.
fn safe_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 120 && !name.contains(['/', '\\', '\0']) && !name.starts_with('.')
}

/// Reads a PNG file into RGBA, refusing anything large or odd.
pub fn decode(path: &Path) -> Option<IconImage> {
    if std::fs::metadata(path).ok()?.len() > LARGEST_FILE {
        return None;
    }
    let mut decoder = png::Decoder::new(std::io::BufReader::new(File::open(path).ok()?));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buffer).ok()?;
    let (width, height) = (info.width, info.height);
    if width == 0 || height == 0 || width > 512 || height > 512 {
        return None;
    }
    let data = &buffer[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data.as_chunks::<3>().0.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => {
            data.as_chunks::<2>().0.iter().flat_map(|p| [p[0], p[0], p[0], p[1]]).collect()
        }
        png::ColorType::Grayscale => data.iter().flat_map(|g| [*g, *g, *g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    (rgba.len() == width as usize * height as usize * 4).then_some(IconImage { width, height, rgba })
}

/// Looks icons up once per name.
#[derive(Default)]
pub struct IconCache {
    found: HashMap<String, Option<Arc<IconImage>>>,
    dirs: Option<Vec<PathBuf>>,
}

impl IconCache {
    pub fn lookup(&mut self, name: &str) -> Option<Arc<IconImage>> {
        if let Some(known) = self.found.get(name) {
            return known.clone();
        }
        let dirs = self.dirs.get_or_insert_with(data_dirs);
        let image = if Path::new(name).is_absolute() {
            decode(Path::new(name))
        } else if safe_name(name) {
            candidates(name, dirs).iter().filter(|p| p.is_file()).find_map(|p| decode(p))
        } else {
            None
        };
        let image = image.map(Arc::new);
        self.found.insert(name.to_owned(), image.clone());
        image
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_png(path: &Path, color: png::ColorType, data: &[u8]) {
        let file = File::create(path).expect("create");
        let mut encoder = png::Encoder::new(file, 2, 1);
        encoder.set_color(color);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("header");
        writer.write_image_data(data).expect("data");
    }

    #[test]
    fn rgb_and_gray_files_become_rgba() {
        let dir = tempfile::tempdir().expect("dir");
        let rgb = dir.path().join("rgb.png");
        write_png(&rgb, png::ColorType::Rgb, &[1, 2, 3, 4, 5, 6]);
        let image = decode(&rgb).expect("rgb");
        assert_eq!((image.width, image.height), (2, 1));
        assert_eq!(image.rgba, [1, 2, 3, 255, 4, 5, 6, 255]);
        let gray = dir.path().join("gray.png");
        write_png(&gray, png::ColorType::Grayscale, &[9, 10]);
        assert_eq!(decode(&gray).expect("gray").rgba, [9, 9, 9, 255, 10, 10, 10, 255]);
    }

    #[test]
    fn names_that_climb_out_of_the_icon_folder_are_refused() {
        let mut cache = IconCache::default();
        assert!(cache.lookup("../../etc/passwd").is_none());
        assert!(cache.lookup("").is_none());
        assert!(!safe_name(".hidden"));
        assert!(safe_name("spotify-client"));
    }

    #[test]
    fn a_file_that_is_not_a_png_is_ignored() {
        let dir = tempfile::tempdir().expect("dir");
        let path = dir.path().join("fake.png");
        std::fs::write(&path, b"not an image").expect("write");
        assert!(decode(&path).is_none());
    }
}
