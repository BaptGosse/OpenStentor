use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const CENTRE: f64 = 300.0;
const FIRST_ANGLE: f64 = 135.0;
const DEGREES_PER_DB: f64 = 4.5;
const INNER: f64 = 200.0;
const SHORT: f64 = 232.0;
const LONG: f64 = 262.0;
const ZONE: std::ops::RangeInclusive<usize> = 42..=51;

fn bar(db_index: usize) -> String {
    let angle = (FIRST_ANGLE + DEGREES_PER_DB * db_index as f64).to_radians();
    let outer = if ZONE.contains(&db_index) { LONG } else { SHORT };
    let (sin, cos) = angle.sin_cos();
    format!(
        "M{:.1} {:.1} L{:.1} {:.1} ",
        CENTRE + INNER * cos,
        CENTRE + INNER * sin,
        CENTRE + outer * cos,
        CENTRE + outer * sin
    )
}

/// The bars of the gain dial, one per decibel from -60 to 0, as path commands in a 600 by 600
/// box: the ones that are never lit inside the zone, the ones inside it, and for each count of
/// lit bars the path that draws them. The interface picks one string by index, so that a level
/// that moves twenty times a second costs one property change and no arithmetic.
fn dial_bars() -> String {
    let unlit: String = (0..=60).filter(|i| !ZONE.contains(i)).map(bar).collect();
    let zone: String = ZONE.map(bar).collect();
    let mut lit = Vec::new();
    let mut so_far = String::new();
    lit.push(String::new());
    for i in 0..=60 {
        so_far.push_str(&bar(i));
        lit.push(so_far.clone());
    }
    let table =
        lit.iter().map(|path| format!("\"{}\"", path.trim_end())).collect::<Vec<_>>().join(",\n        ");
    format!(
        "export global DialBars {{\n    out property <string> unlit: \"{}\";\n    out property <string> zone: \"{}\";\n    out property <[string]> lit: [\n        {}\n    ];\n}}\n",
        unlit.trim_end(),
        zone.trim_end(),
        table
    )
}

const RING_CENTRE: f64 = 260.0;
const RING_INNER: f64 = 212.0;
const RING_SHORT: f64 = 242.0;
const RING_LONG: f64 = 256.0;
const RING_BARS: usize = 60;

fn ring_bar(second: usize) -> String {
    let (sin, cos) = (-90.0_f64 + 6.0 * second as f64).to_radians().sin_cos();
    let outer = if second.is_multiple_of(15) { RING_LONG } else { RING_SHORT };
    format!(
        "M{:.1} {:.1} L{:.1} {:.1} ",
        RING_CENTRE + RING_INNER * cos,
        RING_CENTRE + RING_INNER * sin,
        RING_CENTRE + outer * cos,
        RING_CENTRE + outer * sin
    )
}

/// The sixty bars around the record key of the Recordings page, in a box of 520 by 520: the
/// four long ones and the others, which are never lit, and for each count of lit bars the path that
/// draws them, clockwise from the top.
fn ring_bars() -> String {
    let unlit: String = (0..RING_BARS).filter(|i| i % 15 != 0).map(ring_bar).collect();
    let long: String = (0..RING_BARS).filter(|i| i % 15 == 0).map(ring_bar).collect();
    let mut so_far = String::new();
    let mut lit = vec![String::new()];
    for i in 0..RING_BARS {
        so_far.push_str(&ring_bar(i));
        lit.push(so_far.clone());
    }
    let table =
        lit.iter().map(|path| format!("\"{}\"", path.trim_end())).collect::<Vec<_>>().join(",\n        ");
    format!(
        "export global RingBars {{\n    out property <string> unlit: \"{}\";\n    out property <string> long: \"{}\";\n    out property <[string]> lit: [\n        {}\n    ];\n}}\n",
        unlit.trim_end(),
        long.trim_end(),
        table
    )
}

/// The sixty bars of the record dial, one per second, from the top, clockwise; every fifteenth is longer.
fn record_bar(second: usize) -> String {
    let angle = (-90.0 + 6.0 * second as f64).to_radians();
    let outer = if second.is_multiple_of(15) { 256.0 } else { 242.0 };
    let (sin, cos) = angle.sin_cos();
    format!(
        "M{:.1} {:.1} L{:.1} {:.1} ",
        CENTRE + 212.0 * cos,
        CENTRE + 212.0 * sin,
        CENTRE + outer * cos,
        CENTRE + outer * sin
    )
}

fn record_bars() -> String {
    let unlit: String = (0..60).filter(|i| i % 15 != 0).map(record_bar).collect();
    let long: String = (0..60).filter(|i| i % 15 == 0).map(record_bar).collect();
    let mut so_far = String::new();
    let mut lit = vec![String::new()];
    for i in 0..60 {
        so_far.push_str(&record_bar(i));
        lit.push(so_far.clone());
    }
    let table =
        lit.iter().map(|path| format!("\"{}\"", path.trim_end())).collect::<Vec<_>>().join(",\n        ");
    format!(
        "export global RecordBars {{\n    out property <string> unlit: \"{}\";\n    out property <string> long: \"{}\";\n    out property <[string]> lit: [\n        {}\n    ];\n}}\n",
        unlit.trim_end(),
        long.trim_end(),
        table
    )
}

/// Puts the catalogues where Slint looks for them: one folder per language, a file named after the
/// crate.
fn bundle(translations: &Path, out: &Path) -> PathBuf {
    let domain = std::env::var("CARGO_PKG_NAME").unwrap_or_default();
    let bundle = out.join("translations");
    for language in std::fs::read_dir(translations).expect("the translations folder").flatten() {
        let source = language.path().join("LC_MESSAGES").join("openstentor-ui.po");
        if source.is_file() {
            let target = bundle.join(language.file_name()).join("LC_MESSAGES");
            std::fs::create_dir_all(&target).expect("the bundle folder must be made");
            std::fs::copy(&source, target.join(format!("{domain}.po"))).expect("a catalogue must be copied");
        }
    }
    bundle
}

/// The import file of the gallery: the real page with the `dev-pages` feature, an empty stub without.
/// Its path is the one Cargo gives: a canonical path of Windows starts with `\\?\`, which Slint cannot open.
fn dev_pages_import(enabled: bool) -> String {
    if enabled {
        let here = std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
        let page = PathBuf::from(here).join("ui/pages/gallery.slint");
        format!("export {{ GalleryPage }} from \"{}\";\n", page.display().to_string().replace('\\', "/"))
    } else {
        "export component GalleryPage inherits VerticalLayout {\n    in property <string> kernel-parameter;\n    in property <string> kernel-command;\n}\n"
            .to_string()
    }
}

/// Dates a file or a folder that this script makes in the past. Cargo starts the script again when something the
/// interface is made of is newer than its last start: each command would compile the interface once more. A date that
/// cannot be set only costs that time.
fn age(path: &Path) {
    if path.is_dir() {
        for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
            age(&entry.path());
        }
    }
    let past = SystemTime::UNIX_EPOCH + Duration::from_secs(946_684_800);
    let _ = open_to_date(path).and_then(|file| file.set_modified(past));
}

#[cfg(not(windows))]
fn open_to_date(path: &Path) -> std::io::Result<File> {
    File::open(path)
}

/// Windows opens a folder, and changes a date, only when asked for it.
#[cfg(windows)]
fn open_to_date(path: &Path) -> std::io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_WRITE_ATTRIBUTES: u32 = 0x100;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    File::options().access_mode(FILE_WRITE_ATTRIBUTES).custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(path)
}

fn main() {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    std::fs::write(out.join("dial_bars.slint"), dial_bars() + &record_bars())
        .expect("the dial bars must be written");
    std::fs::write(out.join("ring_bars.slint"), ring_bars()).expect("the ring bars must be written");
    let entry = "ui/app.slint";
    let dev_pages = std::env::var_os("CARGO_FEATURE_DEV_PAGES").is_some();
    std::fs::write(out.join("dev_pages.slint"), dev_pages_import(dev_pages))
        .expect("the dev pages import must be written");
    let test_ids = std::env::var_os("CARGO_FEATURE_TEST_IDS").is_some();
    let translations = std::fs::canonicalize(entry)
        .ok()
        .and_then(|path| path.ancestors().nth(4).map(|root| root.join("translations")))
        .expect("the translations are in the folder above the crates");
    println!("cargo::rerun-if-changed={}", translations.display());
    let bundled = bundle(&translations, &out);
    for made in ["dial_bars.slint", "ring_bars.slint", "dev_pages.slint", "translations"] {
        age(&out.join(made));
    }
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_debug_info(test_ids)
        .with_include_paths(vec![out])
        .with_bundled_translations(bundled)
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config(entry, config).expect("the Slint interface must compile");
}
