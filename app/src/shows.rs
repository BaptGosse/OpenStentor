//! Show files saved on this computer.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use jiff::tz::TimeZone;
use jiff::{Timestamp, Zoned};
use opencaster_device::Show;
use opencaster_device::restore::{self, Plan};
use opencaster_protocol::Node;

use crate::pages::EditFn;

#[derive(Clone, Debug, PartialEq)]
pub struct ShowInfo {
    pub name: String,
    pub exported_at: Option<Timestamp>,
    pub firmware: Option<String>,
    pub redacted: bool,
    pub path: PathBuf,
}

impl ShowInfo {
    pub fn date(&self) -> String {
        self.exported_at
            .map(|t| t.to_zoned(TimeZone::system()).strftime("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default()
    }
}

fn file_stem(name: &str) -> String {
    let clean: String =
        name.chars().map(|c| if c.is_alphanumeric() || " -_.()".contains(c) { c } else { '_' }).collect();
    let clean = clean.trim().trim_matches('.').to_string();
    if clean.is_empty() { "Show".into() } else { clean }
}

/// Writes `show` into `dir` under a new, dated file name; never overwrites a file.
pub fn save(show: &mut Show, dir: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let now = Zoned::now();
    show.exported_at = Some(now.timestamp().to_string());
    let text = serde_json_text(show)?;
    let base = format!("{} {}", now.strftime("%Y-%m-%d %H.%M.%S"), file_stem(&show.name));
    for attempt in 1..100 {
        let name = if attempt == 1 { format!("{base}.json") } else { format!("{base} ({attempt}).json") };
        let path = dir.join(name);
        match File::create_new(&path) {
            Ok(mut file) => {
                file.write_all(text.as_bytes())?;
                return Ok(path);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "too many shows saved in the same second"))
}

fn serde_json_text(show: &Show) -> io::Result<String> {
    let mut text = show.to_json().to_string();
    text.push('\n');
    Ok(text)
}

/// Saved shows, most recent first. Files that are not show files are ignored.
pub fn list(dir: &Path) -> Vec<ShowInfo> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut shows: Vec<ShowInfo> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|path| {
            let show = Show::load(&path).ok()?;
            Some(ShowInfo {
                name: show.name,
                exported_at: show.exported_at.as_deref().and_then(|t| t.parse().ok()),
                firmware: show.firmware,
                redacted: !show.redacted.is_empty(),
                path,
            })
        })
        .collect();
    shows.sort_by(|a, b| b.exported_at.cmp(&a.exported_at).then_with(|| b.path.cmp(&a.path)));
    shows
}

/// A saved show compared with the console.
#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    pub name: String,
    pub plan: Plan,
}

pub fn compare(path: &Path, tree: &Node, firmware: Option<&str>) -> Result<Comparison, String> {
    let show = Show::load(path)?;
    let plan = restore::plan(tree, &show, firmware);
    Ok(Comparison { name: show.name, plan })
}

/// Edit that restores `show`; the plan is computed from the console state when it runs.
pub fn restore_edit(show: Show) -> EditFn {
    Box::new(move |tree| restore::plan(tree, &show, None).changes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencaster_device::{ExportOptions, SimulatedConsole};

    fn sample_show() -> Show {
        let tree = SimulatedConsole::sample().tree.expect("tree");
        Show::from_tree(&tree, "Simulated", Some("1.7.7"), ExportOptions::default())
    }

    #[test]
    fn names_are_safe_file_names() {
        assert_eq!(file_stem("Moi"), "Moi");
        assert_eq!(file_stem("a/b\\c:d"), "a_b_c_d");
        assert_eq!(file_stem(" .. "), "Show");
        assert_eq!(file_stem("Émission du soir"), "Émission du soir");
    }

    #[test]
    fn saving_twice_keeps_both_files() {
        let dir = tempfile::tempdir().expect("temp dir");
        let first = save(&mut sample_show(), dir.path()).expect("save");
        let second = save(&mut sample_show(), dir.path()).expect("save");
        assert_ne!(first, second);
        fs::write(dir.path().join("notes.json"), "{}").expect("write");
        fs::write(dir.path().join("readme.txt"), "x").expect("write");
        let listed = list(dir.path());
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().all(|s| s.name == "Studio" && s.redacted));
        assert!(!listed[0].date().is_empty());
    }

    #[test]
    fn missing_folder_lists_nothing() {
        assert!(list(Path::new("/nonexistent/opencaster")).is_empty());
    }
}
