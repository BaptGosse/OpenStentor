//! Backups of the console made by the application itself, kept in a folder of their own next to
//! the shows: one when a console connects, one before every restore.

use openstentor_i18n::tr;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use openstentor_device::discovery::ConsoleKey;
use openstentor_device::restore::{self, ItemRef};
use openstentor_device::{ExportOptions, Show};
use openstentor_protocol::Node;
use serde_json::{Value as Json, json};

use crate::prefs::Preferences;
use crate::shows::{self, ShowInfo, Trash};

pub const DIR_NAME: &str = "backups";
/// Safety backups kept; older ones go to the trash.
pub const SAFETY_KEPT: usize = 10;
const LOG_FILE: &str = ".last-restore.json";

/// Why a backup was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// When a console connected.
    Auto,
    /// Just before a restore, so that it can be undone.
    Safety,
}

impl Kind {
    pub fn tag(self) -> &'static str {
        match self {
            Kind::Auto => "auto-backup",
            Kind::Safety => "safety-backup",
        }
    }

    fn file_label(self) -> &'static str {
        match self {
            Kind::Auto => "auto",
            Kind::Safety => "before restore",
        }
    }
}

/// The folder that holds the backups of one console, and only its own: they are compared with it,
/// counted for it, and the undo of its last restore works from them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vault {
    dir: PathBuf,
    console: Option<ConsoleKey>,
}

impl Vault {
    /// `home` is for the one console whose backups stay where they were before there were several.
    pub fn of(shows_dir: &Path, console: ConsoleKey, home: bool) -> Vault {
        let dir = shows_dir.join(DIR_NAME);
        Vault { dir: if home { dir } else { dir.join(console.to_hex()) }, console: Some(console) }
    }

    /// The backups next to the shows of `shows_dir`, whatever the console.
    pub fn below(shows_dir: &Path) -> Vault {
        Vault { dir: shows_dir.join(DIR_NAME), console: None }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

/// What the preferences say about automatic backups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    pub kept: usize,
}

impl From<&Preferences> for Settings {
    fn from(p: &Preferences) -> Settings {
        Settings { enabled: p.auto_backup, kept: (p.backups_kept as usize).max(1) }
    }
}

/// A backup of `tree`, not saved yet. Credentials are blanked.
pub fn snapshot(tree: &Node, device: &str, firmware: Option<&str>, kind: Kind, restoring: &str) -> Show {
    let mut show = Show::from_tree(tree, device, firmware, ExportOptions::default());
    show.tags = vec![kind.tag().to_string()];
    show.notes = match kind {
        Kind::Auto => tr!("Saved automatically when the console connected.").into(),
        Kind::Safety => tr!("Saved automatically before restoring \"{restoring}\".", restoring = restoring),
    };
    show
}

/// Saves `show` in `vault`, tagged with `kind`.
pub fn save(vault: &Vault, show: &mut Show, kind: Kind) -> io::Result<PathBuf> {
    if !show.tags.iter().any(|t| t == kind.tag()) {
        show.tags.push(kind.tag().to_string());
    }
    shows::write_new(show, vault.dir(), Some(kind.file_label()), false)
}

/// Backups of one kind, most recent first.
pub fn list(vault: &Vault, kind: Kind) -> Vec<ShowInfo> {
    shows::list(vault.dir()).into_iter().filter(|s| s.tags.iter().any(|t| t == kind.tag())).collect()
}

pub fn latest(vault: &Vault, kind: Kind) -> Option<ShowInfo> {
    list(vault, kind).into_iter().next()
}

/// Moves all but the `keep` most recent backups of `kind` to the trash; returns how many. The
/// backup the last restore would be undone from always stays.
pub fn prune(vault: &Vault, kind: Kind, keep: usize, trash: &dyn Trash) -> io::Result<usize> {
    let needed = read_log(vault).map(|log| log.backup);
    let old: Vec<ShowInfo> = list(vault, kind)
        .into_iter()
        .skip(keep.max(1))
        .filter(|s| needed.as_ref() != Some(&s.path))
        .collect();
    for backup in &old {
        shows::delete(&backup.path, trash)?;
    }
    Ok(old.len())
}

#[derive(Clone, Debug, PartialEq)]
pub enum AutoResult {
    /// Automatic backups are turned off.
    Disabled,
    /// The console is as it was in the last backup.
    Unchanged,
    Saved(PathBuf),
    Failed(String),
}

/// The backup made when a console connects: skipped when the preferences turn it off or when
/// nothing meaningful changed since the last one, and the oldest ones go to the trash.
pub fn auto_backup(
    vault: &Vault,
    tree: &Node,
    device: &str,
    firmware: Option<&str>,
    settings: Settings,
    trash: &dyn Trash,
) -> AutoResult {
    if !settings.enabled {
        return AutoResult::Disabled;
    }
    if let Some(last) = latest(vault, Kind::Auto)
        && let Ok(previous) = Show::load_state(&last.path)
        && !restore::differs(tree, &previous)
    {
        return AutoResult::Unchanged;
    }
    let mut show = snapshot(tree, device, firmware, Kind::Auto, "");
    let path = match save(vault, &mut show, Kind::Auto) {
        Ok(path) => path,
        Err(e) => return AutoResult::Failed(e.to_string()),
    };
    match prune(vault, Kind::Auto, settings.kept, trash) {
        Ok(_) => AutoResult::Saved(path),
        Err(e) => AutoResult::Failed(tr!(
            "saved, but older backups could not be moved to the trash: {error}",
            error = e
        )),
    }
}

/// What the last restore touched, kept to undo it even after the application restarted. It is
/// written before the first write to the console.
#[derive(Clone, Debug, PartialEq)]
pub struct RestoreLog {
    pub backup: PathBuf,
    pub show: String,
    pub touched: Vec<ItemRef>,
    /// The restore was allowed to write levels of custom mixes.
    pub custom_levels: bool,
    /// The restore reached its end. While it did not, the next one keeps this backup: its own
    /// would be a copy of a half changed console.
    pub complete: bool,
}

impl RestoreLog {
    pub fn add(&mut self, items: &[ItemRef]) {
        for item in items {
            if !self.touched.contains(item) {
                self.touched.push(item.clone());
            }
        }
    }
}

pub fn write_log(vault: &Vault, log: &RestoreLog) -> io::Result<()> {
    let folder = vault.dir();
    fs::create_dir_all(folder)?;
    let text = json!({
        "version": 2,
        "console": vault.console.map(ConsoleKey::to_hex),
        "backup": log.backup.file_name().and_then(|n| n.to_str()),
        "show": log.show,
        "touched": log.touched.iter().map(ItemRef::key).collect::<Vec<_>>(),
        "customLevels": log.custom_levels,
        "complete": log.complete,
    });
    let partial = folder.join(format!("{LOG_FILE}.new"));
    let mut file = fs::File::create(&partial)?;
    file.write_all(text.to_string().as_bytes())?;
    file.sync_all()?;
    fs::rename(&partial, folder.join(LOG_FILE))
}

/// The last restore of the console. A log that names another console is ignored; one written
/// before logs had names is trusted, since it lies in the folder of this console.
pub fn read_log(vault: &Vault) -> Option<RestoreLog> {
    let folder = vault.dir();
    let json: Json = serde_json::from_str(&fs::read_to_string(folder.join(LOG_FILE)).ok()?).ok()?;
    let whose = json.get("console").and_then(Json::as_str).and_then(ConsoleKey::from_hex);
    if whose.is_some() && vault.console.is_some() && whose != vault.console {
        return None;
    }
    let name = json.get("backup")?.as_str()?;
    if name.contains('/') || name.contains('\\') {
        return None;
    }
    let backup = folder.join(name);
    backup.is_file().then(|| RestoreLog {
        backup,
        show: json.get("show").and_then(Json::as_str).unwrap_or_default().to_string(),
        touched: json
            .get("touched")
            .and_then(Json::as_array)
            .map(|a| a.iter().filter_map(Json::as_str).filter_map(ItemRef::parse).collect())
            .unwrap_or_default(),
        custom_levels: json.get("customLevels").and_then(Json::as_bool).unwrap_or(false),
        complete: json.get("complete").and_then(Json::as_bool).unwrap_or(true),
    })
}

/// Forgets the last restore once it has been undone.
pub fn clear_log(vault: &Vault) {
    let path = vault.dir().join(LOG_FILE);
    let _ = fs::rename(&path, vault.dir().join(format!("{LOG_FILE}.done")));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shows::FolderTrash;
    use openstentor_device::SimulatedConsole;
    use openstentor_protocol::Value;

    fn tree() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    fn settings(kept: usize) -> Settings {
        Settings { enabled: true, kept }
    }

    #[test]
    fn a_backup_is_made_once_then_skipped_until_something_changes() {
        let dir = tempfile::tempdir().expect("dir");
        let trash = FolderTrash(dir.path().join("trash"));
        let mut tree = tree();
        let first =
            auto_backup(&Vault::below(dir.path()), &tree, "Console", Some("1.7.7"), settings(5), &trash);
        let AutoResult::Saved(path) = first else { panic!("{first:?}") };
        assert!(path.starts_with(dir.path().join(DIR_NAME)));
        assert_eq!(
            auto_backup(&Vault::below(dir.path()), &tree, "Console", Some("1.7.7"), settings(5), &trash),
            AutoResult::Unchanged
        );

        let (gui, _) = tree.find("GUI").expect("gui");
        tree.at_mut(&gui).expect("gui").set("selectedBank", Value::Int(5));
        let (meters, _) = tree.find("RECORDER").expect("recorder");
        tree.at_mut(&meters).expect("recorder").set("recordState", Value::Int(2));
        assert_eq!(
            auto_backup(&Vault::below(dir.path()), &tree, "Console", Some("1.7.7"), settings(5), &trash),
            AutoResult::Unchanged,
            "live state is not a meaningful change"
        );

        tree.at_mut(&gui).expect("gui").set("screenBrightness", Value::Int(100));
        let again =
            auto_backup(&Vault::below(dir.path()), &tree, "Console", Some("1.7.7"), settings(5), &trash);
        assert!(matches!(again, AutoResult::Saved(_)), "{again:?}");
        assert_eq!(list(&Vault::below(dir.path()), Kind::Auto).len(), 2);
    }

    #[test]
    fn turned_off_means_nothing_is_written() {
        let dir = tempfile::tempdir().expect("dir");
        let trash = FolderTrash(dir.path().join("trash"));
        let off = Settings { enabled: false, kept: 5 };
        assert_eq!(
            auto_backup(&Vault::below(dir.path()), &tree(), "Console", None, off, &trash),
            AutoResult::Disabled
        );
        assert!(!Vault::below(dir.path()).dir().exists());
    }

    #[test]
    fn older_backups_go_to_the_trash_and_only_their_own_kind() {
        let dir = tempfile::tempdir().expect("dir");
        let trash_dir = dir.path().join("trash");
        let trash = FolderTrash(trash_dir.clone());
        let mut tree = tree();
        let (gui, _) = tree.find("GUI").expect("gui");
        for brightness in [10, 20, 30, 40] {
            tree.at_mut(&gui).expect("gui").set("screenBrightness", Value::Int(brightness));
            let result = auto_backup(&Vault::below(dir.path()), &tree, "Console", None, settings(2), &trash);
            assert!(matches!(result, AutoResult::Saved(_)), "{result:?}");
        }
        let mut safety = snapshot(&tree, "Console", None, Kind::Safety, "Friday");
        save(&Vault::below(dir.path()), &mut safety, Kind::Safety).expect("safety");
        assert_eq!(list(&Vault::below(dir.path()), Kind::Auto).len(), 2);
        assert_eq!(list(&Vault::below(dir.path()), Kind::Safety).len(), 1);
        assert_eq!(fs::read_dir(&trash_dir).expect("trash").count(), 2);
        assert_eq!(prune(&Vault::below(dir.path()), Kind::Safety, SAFETY_KEPT, &trash).expect("prune"), 0);
    }

    #[test]
    fn the_last_restore_is_remembered_for_the_undo() {
        let dir = tempfile::tempdir().expect("dir");
        let mut backup = snapshot(&tree(), "Console", None, Kind::Safety, "Friday");
        let path = save(&Vault::below(dir.path()), &mut backup, Kind::Safety).expect("save");
        assert!(read_log(&Vault::below(dir.path())).is_none());
        let log = RestoreLog {
            backup: path,
            show: "Friday".into(),
            touched: vec![ItemRef::Channel(2), ItemRef::Bank(1), ItemRef::Other("outputs".into())],
            custom_levels: true,
            complete: false,
        };
        write_log(&Vault::below(dir.path()), &log).expect("log");
        assert_eq!(read_log(&Vault::below(dir.path())), Some(log));
        clear_log(&Vault::below(dir.path()));
        assert!(read_log(&Vault::below(dir.path())).is_none());
        assert!(backup.tags.contains(&"safety-backup".to_string()));
    }

    #[test]
    fn the_backup_of_the_undo_is_never_pruned() {
        let dir = tempfile::tempdir().expect("dir");
        let trash = FolderTrash(dir.path().join("trash"));
        for _ in 0..4 {
            let mut backup = snapshot(&tree(), "Console", None, Kind::Safety, "Friday");
            save(&Vault::below(dir.path()), &mut backup, Kind::Safety).expect("save");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let oldest =
            list(&Vault::below(dir.path()), Kind::Safety).last().map(|s| s.path.clone()).expect("oldest");
        let log = RestoreLog {
            backup: oldest.clone(),
            show: "Friday".into(),
            touched: vec![ItemRef::Screen],
            custom_levels: false,
            complete: true,
        };
        write_log(&Vault::below(dir.path()), &log).expect("log");
        assert_eq!(prune(&Vault::below(dir.path()), Kind::Safety, 1, &trash).expect("prune"), 2);
        assert!(oldest.exists());
        assert_eq!(read_log(&Vault::below(dir.path())), Some(log));
    }

    #[test]
    fn i1_a_custom_level_alone_is_worth_a_backup() {
        let dir = tempfile::tempdir().expect("dir");
        let trash = FolderTrash(dir.path().join("trash"));
        let mut tree = tree();
        let backup =
            |tree: &Node| auto_backup(&Vault::below(dir.path()), tree, "Console", None, settings(9), &trash);
        assert!(matches!(backup(&tree), AutoResult::Saved(_)));
        let index = tree.children_named("MIX").nth(4).map(|(i, _)| i).expect("cell");
        tree.children[index].set("mixLink", Value::Bool(false));
        tree.children[index].set("mixLevelWithAnchor", Value::String("0.2|0.7".into()));
        assert!(matches!(backup(&tree), AutoResult::Saved(_)), "{:?}", backup(&tree));
        assert_eq!(backup(&tree), AutoResult::Unchanged);
    }

    #[test]
    fn preferences_map_to_settings() {
        let prefs = Preferences { auto_backup: false, backups_kept: 0, ..Preferences::default() };
        assert_eq!(Settings::from(&prefs), Settings { enabled: false, kept: 1 });
    }

    #[test]
    fn each_console_has_its_own_backups_and_its_own_undo() {
        let key = |hex: &str| ConsoleKey::from_hex(hex).expect("key");
        let (a, b) = (key("0a"), key("0b"));
        let dir = tempfile::tempdir().expect("temp dir");
        let trash = FolderTrash(dir.path().join("trash"));
        let (home, other) = (Vault::of(dir.path(), a, true), Vault::of(dir.path(), b, false));
        assert_eq!(home.dir(), Vault::below(dir.path()).dir(), "what exists stays where it is");
        let saved = auto_backup(&home, &tree(), "Console", None, settings(5), &trash);
        assert!(matches!(saved, AutoResult::Saved(_)));
        assert!(list(&other, Kind::Auto).is_empty());
        let again = auto_backup(&other, &tree(), "Console", None, settings(5), &trash);
        assert!(matches!(again, AutoResult::Saved(_)), "the backup of one says nothing of the other");
        assert_eq!(list(&home, Kind::Auto).len(), 1);

        let mut backup = snapshot(&tree(), "Console", None, Kind::Safety, "Live");
        let path = save(&home, &mut backup, Kind::Safety).expect("save");
        let log = RestoreLog {
            backup: path,
            show: "Live".into(),
            touched: Vec::new(),
            custom_levels: false,
            complete: true,
        };
        write_log(&home, &log).expect("log");
        assert_eq!(read_log(&home), Some(log));
        assert_eq!(read_log(&other), None);
        let mistaken = Vault::of(dir.path(), b, true);
        assert_eq!(read_log(&mistaken), None, "the log names its console");
    }
}
