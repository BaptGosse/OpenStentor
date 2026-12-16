//! The sounds copied to this computer before their pads were cleared, moved or changed.
//!
//! Each copy is alone in a folder named after its moment, its pad and its rank, so that the file keeps
//! the name it gets back on the console. Copies go away with time, one file at a time: a folder that
//! holds anything else than the one file put there is left alone, and no folder is ever deleted.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Folder of the cache of a console that holds them.
pub const DIR: &str = "kept";
/// Time a copy is kept.
const AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
/// Room the copies of a console may take.
const ROOM: u64 = 500_000_000;

#[derive(Debug)]
struct Copy {
    file: PathBuf,
    made: SystemTime,
    bytes: u64,
}

/// A new place in `dir` for the sound `console_path` of a pad, the `rank`th of this change.
pub(crate) fn place(dir: &Path, now: SystemTime, pad_index: i32, rank: usize, console_path: &str) -> PathBuf {
    let moment = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    let name = console_path.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or("sound.wav");
    dir.join(format!("{moment}-{pad_index}-{rank}")).join(name)
}

/// When the folder `name` was made, if [`place`] named it.
fn moment_of(name: &str) -> Option<SystemTime> {
    let mut parts = name.split('-');
    let millis = parts.next()?.parse().ok()?;
    let (_pad, _rank) = (parts.next()?.parse::<u16>().ok()?, parts.next()?.parse::<usize>().ok()?);
    parts.next().is_none().then(|| UNIX_EPOCH + Duration::from_millis(millis))
}

/// The copies in `dir`, newest first.
fn copies(dir: &Path) -> Vec<Copy> {
    let Ok(folders) = fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<Copy> = folders
        .filter_map(Result::ok)
        .filter(|folder| folder.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|folder| {
            let made = moment_of(folder.file_name().to_str()?)?;
            let mut inside = fs::read_dir(folder.path()).ok()?;
            let (file, None) = (inside.next()?.ok()?, inside.next()) else { return None };
            let about = file.metadata().ok().filter(fs::Metadata::is_file)?;
            Some(Copy { file: file.path(), made, bytes: about.len() })
        })
        .collect();
    out.sort_by_key(|copy| std::cmp::Reverse(copy.made));
    out
}

/// Deletes the copies of `dir` that are too old, then the oldest ones that take too much room. Those
/// made from `since` on stay: an undo can still ask for them.
pub(crate) fn tidy(dir: &Path, now: SystemTime, since: SystemTime) {
    let mut held = 0u64;
    for copy in copies(dir) {
        let old = now.duration_since(copy.made).is_ok_and(|age| age > AGE);
        let full = held.saturating_add(copy.bytes) > ROOM;
        if copy.made < since && (old || full) {
            let _ = fs::remove_file(&copy.file);
        } else {
            held = held.saturating_add(copy.bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: Duration = Duration::from_secs(24 * 60 * 60);

    /// A copy of `bytes` bytes that take no room on the disk.
    fn copy(dir: &Path, made: SystemTime, pad: i32, bytes: u64) -> PathBuf {
        let file = place(dir, made, pad, 0, "/Application/emmc-data/pads/1/applause.wav");
        fs::create_dir_all(file.parent().expect("folder")).expect("mkdir");
        fs::File::create(&file).and_then(|f| f.set_len(bytes)).expect("file");
        file
    }

    #[test]
    fn old_copies_go_and_so_do_the_oldest_ones_when_they_take_too_much_room() {
        let dir = tempfile::tempdir().expect("temp dir");
        let now = SystemTime::now();
        let old = copy(dir.path(), now - 31 * DAY, 0, 10);
        let heavy = copy(dir.path(), now - 3 * DAY, 1, 300_000_000);
        let light = copy(dir.path(), now - 4 * DAY, 2, 10);
        let recent = copy(dir.path(), now - DAY, 3, 300_000_000);
        tidy(dir.path(), now, now);
        assert!(!old.exists() && !heavy.exists());
        assert!(light.exists() && recent.exists());
        assert!(old.parent().is_some_and(Path::is_dir), "a folder is never deleted");
    }

    #[test]
    fn what_an_undo_can_ask_for_stays() {
        let dir = tempfile::tempdir().expect("temp dir");
        let now = SystemTime::now();
        let made = [40, 2, 1].map(|days| copy(dir.path(), now - days * DAY, days as i32, 300_000_000));
        tidy(dir.path(), now, now - 50 * DAY);
        assert!(made.iter().all(|file| file.exists()));
    }

    #[test]
    fn only_the_files_made_by_the_application_are_deleted() {
        let dir = tempfile::tempdir().expect("temp dir");
        let now = SystemTime::now();
        let long_ago = now - 90 * DAY;
        let shared = copy(dir.path(), long_ago, 0, 10);
        fs::write(shared.with_file_name("mine.txt"), "mine").expect("file");
        let loose = dir.path().join("loose.wav");
        fs::write(&loose, "loose").expect("file");
        let named = dir.path().join("1700000000000-mine").join("a.wav");
        fs::create_dir_all(named.parent().expect("folder")).expect("mkdir");
        fs::write(&named, "a").expect("file");
        let deep = place(dir.path(), long_ago, 4, 0, "folder").join("b.wav");
        fs::create_dir_all(deep.parent().expect("folder")).expect("mkdir");
        fs::write(&deep, "b").expect("file");
        tidy(dir.path(), now, now);
        assert!(shared.exists() && loose.exists() && named.exists() && deep.exists());
    }
}
