//! The sound library of this computer on the Pads page: folders, search, tags, favourites and a
//! preview, over [`crate::library`].

use openstentor_i18n::tr;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use super::picker::{Picker, Request};
use super::session;
use crate::library::{self, Library, LibraryConfig, PreviewSettings, Query, Sort, Sound};
use crate::pages::pads::Sender;
use crate::pages::trim::peaks_path;
use crate::prefs::{self, Preferences};
use crate::window::At;
use crate::{AppWindow, LibrarySound, PadsPage, ToastKind, Ui, paths};

const MAX_ROWS: usize = 400;

/// The sounds of this computer, common to every console.
struct Lib {
    folders: Vec<PathBuf>,
    library: Arc<Mutex<Library>>,
    scanning: Arc<AtomicBool>,
}

/// What the page of one console shows and plays.
#[derive(Default)]
struct Shown {
    rows: Vec<String>,
    playing: Arc<Playing>,
}

#[derive(Default)]
struct Playing {
    child: Mutex<Option<Child>>,
    generation: AtomicU64,
}

thread_local! {
    static LIB: RefCell<Option<Lib>> = const { RefCell::new(None) };
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn config(folders: Vec<PathBuf>) -> LibraryConfig {
    LibraryConfig {
        folders,
        index_file: paths::cache_dir().join("library").join("index.json"),
        meta_file: paths::data_dir().join("library").join("meta.json"),
    }
}

fn folder_name(path: &Path) -> String {
    path.parent().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn short_time(seconds: f64) -> String {
    let whole = if seconds.is_finite() { seconds.max(0.0).round() as u64 } else { 0 };
    format!("{}:{:02}", whole / 60, whole % 60)
}

fn row(library: &Library, sound: &Sound) -> LibrarySound {
    let tags = library.tags_of(&sound.path);
    let folder = folder_name(&sound.path);
    let detail = if sound.problem.is_some() {
        folder.clone()
    } else {
        format!("{folder}, {}", short_time(sound.duration))
    };
    LibrarySound {
        path: sound.path.to_string_lossy().as_ref().into(),
        name: sound.name.as_str().into(),
        folder: folder.as_str().into(),
        detail: detail.as_str().into(),
        duration: sound.duration as f32,
        favourite: library.is_favourite(&sound.path),
        tags: ModelRc::new(VecModel::from(
            tags.iter().map(|t| SharedString::from(t.as_str())).collect::<Vec<_>>(),
        )),
        wave: peaks_path(&sound.peaks).into(),
        problem: sound.problem.clone().unwrap_or_default().as_str().into(),
    }
}

fn query(page: &PadsPage<'_>) -> Query {
    let tag = page.get_library_tag().to_string();
    Query {
        text: page.get_library_search().to_string(),
        favourites_only: page.get_library_favourites(),
        tag: (!tag.is_empty()).then_some(tag),
        sort: Sort::Name,
        ..Query::default()
    }
}

fn model_of<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

/// Lists what matches the search; nothing while a scan holds the library.
pub fn refresh(ui: &AppWindow) {
    let page = ui.global::<PadsPage>();
    let Some((library, scanning)) =
        LIB.with_borrow(|l| l.as_ref().map(|l| (l.library.clone(), l.scanning.load(Ordering::SeqCst))))
    else {
        return;
    };
    page.set_library_scanning(scanning);
    if scanning {
        return;
    }
    let lib = lock(&library);
    let found = lib.search(&query(&page));
    let total = lib.sounds().len();
    let rows: Vec<LibrarySound> = found.iter().take(MAX_ROWS).map(|s| row(&lib, s)).collect();
    let paths: Vec<String> = rows.iter().map(|r| r.path.to_string()).collect();
    let selected = page.get_library_selected().to_string();
    let tags: Vec<SharedString> = lib.all_tags().iter().map(|t| SharedString::from(t.as_str())).collect();
    let chosen_tags: Vec<SharedString> =
        lib.tags_of(Path::new(&selected)).iter().map(|t| SharedString::from(t.as_str())).collect();
    let status = if found.len() == total {
        match total {
            0 => String::new(),
            1 => "1 sound".to_string(),
            n => format!("{n} sounds"),
        }
    } else {
        format!("{} of {total} sounds", found.len())
    };
    drop(lib);
    let shown = ui.state::<Shown>();
    let same = shown.borrow().rows == paths;
    match page.get_library_rows().as_any().downcast_ref::<VecModel<LibrarySound>>() {
        Some(model) if same && model.row_count() == rows.len() => {
            for (i, r) in rows.into_iter().enumerate() {
                model.set_row_data(i, r);
            }
        }
        _ => page.set_library_rows(model_of(rows)),
    }
    shown.borrow_mut().rows = paths;
    page.set_library_tags(model_of(tags));
    page.set_library_selected_tags(model_of(chosen_tags));
    page.set_library_status(status.as_str().into());
}

fn show_folders(ui: &AppWindow, folders: &[PathBuf]) {
    let names: Vec<SharedString> =
        folders.iter().map(|f| SharedString::from(f.to_string_lossy().as_ref())).collect();
    ui.global::<PadsPage>().set_library_folders(model_of(names));
}

fn scan(ui: &AppWindow) {
    let Some((library, scanning)) =
        LIB.with_borrow(|l| l.as_ref().map(|l| (l.library.clone(), l.scanning.clone())))
    else {
        return;
    };
    if scanning.swap(true, Ordering::SeqCst) {
        return;
    }
    let page = ui.global::<PadsPage>();
    page.set_library_scanning(true);
    page.set_library_error(SharedString::new());
    page.set_library_status(tr!("Reading your folders…").into());
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let progress_weak = weak.clone();
        let mut last = 0;
        let result = lock(&library).scan(&|| false, &mut |seen, total| {
            if seen >= last + 20 || seen == total {
                last = seen;
                let text = format!("Reading {seen} of {total} files…");
                let _ = progress_weak.upgrade_in_event_loop(move |ui| {
                    ui.global::<PadsPage>().set_library_status(text.as_str().into());
                });
            }
        });
        scanning.store(false, Ordering::SeqCst);
        let _ = weak.upgrade_in_event_loop(move |ui| {
            if let Err(e) = result {
                ui.global::<PadsPage>().set_library_error(format!("{e}").as_str().into());
            }
            refresh(&ui);
        });
    });
}

/// Opens the library of `folders`, unless it is the one that is open.
fn open(folders: &[PathBuf]) {
    LIB.with_borrow_mut(|lib| {
        if lib.as_ref().is_none_or(|l| l.folders != folders) {
            *lib = Some(Lib {
                folders: folders.to_vec(),
                library: Arc::new(Mutex::new(Library::open(config(folders.to_vec())))),
                scanning: Arc::default(),
            });
        }
    });
}

fn save_folders(ui: &AppWindow, folders: Vec<PathBuf>) {
    let path = prefs::path();
    let preferences = Preferences { library_folders: folders.clone(), ..Preferences::load(&path) };
    if let Err(e) = preferences.save(&path) {
        ui.global::<Ui>().invoke_notify(
            ToastKind::Warning,
            tr!("The list of folders could not be saved: {error}", error = e).as_str().into(),
        );
    }
    open(&folders);
    show_folders(ui, &folders);
    refresh(ui);
    scan(ui);
}

fn stop_preview(playing: &Playing) {
    playing.generation.fetch_add(1, Ordering::SeqCst);
    if let Some(mut child) = lock(&playing.child).take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn preview(ui: &AppWindow, path: &str) {
    let page = ui.global::<PadsPage>();
    let playing = ui.state::<Shown>().borrow().playing.clone();
    let was = page.get_library_playing().to_string();
    stop_preview(&playing);
    page.set_library_playing(SharedString::new());
    page.set_library_error(SharedString::new());
    if was == path {
        return;
    }
    let Some(program) = library::player() else {
        page.set_library_error(openstentor_i18n::t(crate::platform::PLAYER_MISSING).into());
        return;
    };
    page.set_library_playing(path.into());
    let generation = playing.generation.load(Ordering::SeqCst);
    let (weak, path) = (ui.as_weak(), PathBuf::from(path));
    std::thread::spawn(move || {
        let fail = |text: String| {
            let _ = weak.upgrade_in_event_loop(move |ui| {
                let page = ui.global::<PadsPage>();
                page.set_library_playing(SharedString::new());
                page.set_library_error(text.as_str().into());
            });
        };
        let dir = paths::cache_dir().join("library");
        let file = match library::prepare_preview(&path, &PreviewSettings::default(), &dir) {
            Ok(f) => f,
            Err(e) => return fail(format!("{e}")),
        };
        if playing.generation.load(Ordering::SeqCst) != generation {
            return;
        }
        match library::play(&program, &file) {
            Ok(child) => *lock(&playing.child) = Some(child),
            Err(e) => {
                return fail(tr!("Cannot start {program}: {error}", program = program.display(), error = e));
            }
        }
        loop {
            std::thread::sleep(Duration::from_millis(120));
            if playing.generation.load(Ordering::SeqCst) != generation {
                return;
            }
            let ended = lock(&playing.child)
                .as_mut()
                .is_none_or(|c| c.try_wait().map(|s| s.is_some()).unwrap_or(true));
            if ended {
                break;
            }
        }
        let _ = weak.upgrade_in_event_loop(move |ui| {
            if playing.generation.load(Ordering::SeqCst) == generation {
                ui.global::<PadsPage>().set_library_playing(SharedString::new());
            }
        });
    });
}

/// Connects the library panel. Folders come from the preferences; nothing is read before the user
/// has chosen a folder.
pub fn wire(ui: &AppWindow, send: Sender, picker: Option<Picker>) {
    let folders = Preferences::load(&prefs::path()).library_folders;
    open(&folders);
    show_folders(ui, &folders);
    refresh(ui);
    let page = ui.global::<PadsPage>();
    let weak = ui.as_weak();
    page.on_library_changed(move || {
        if let Some(ui) = weak.upgrade() {
            refresh(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_library_add_folder(move || {
        let Some(picker) = picker.clone() else {
            if let Some(ui) = weak.upgrade() {
                session::no_dialog(&ui);
            }
            return;
        };
        let weak = weak.clone();
        std::thread::spawn(move || {
            let Some(folder) = picker.ask(&Request::Folder).into_iter().next() else { return };
            let _ = weak.upgrade_in_event_loop(move |ui| {
                let mut folders = Preferences::load(&prefs::path()).library_folders;
                if !folders.contains(&folder) {
                    folders.push(folder);
                    save_folders(&ui, folders);
                }
            });
        });
    });
    let weak = ui.as_weak();
    page.on_library_remove_folder(move |index| {
        let Some(ui) = weak.upgrade() else { return };
        let mut folders = Preferences::load(&prefs::path()).library_folders;
        if let Ok(i) = usize::try_from(index)
            && i < folders.len()
        {
            folders.remove(i);
            save_folders(&ui, folders);
        }
    });
    let weak = ui.as_weak();
    page.on_library_rescan(move || {
        if let Some(ui) = weak.upgrade() {
            scan(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_library_favourite(move |path, on| {
        let Some(ui) = weak.upgrade() else { return };
        if let Some(library) = LIB.with_borrow(|l| l.as_ref().map(|l| l.library.clone())) {
            let _ = lock(&library).set_favourite(Path::new(path.as_str()), on);
        }
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_library_add_tag(move |path, tag| {
        let Some(ui) = weak.upgrade() else { return };
        if tag.trim().is_empty() {
            return;
        }
        if let Some(library) = LIB.with_borrow(|l| l.as_ref().map(|l| l.library.clone())) {
            let _ = lock(&library).add_tag(Path::new(path.as_str()), tag.trim());
        }
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_library_remove_tag(move |path, tag| {
        let Some(ui) = weak.upgrade() else { return };
        if let Some(library) = LIB.with_borrow(|l| l.as_ref().map(|l| l.library.clone())) {
            let _ = lock(&library).remove_tag(Path::new(path.as_str()), tag.as_str());
        }
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_library_preview(move |path| {
        if let Some(ui) = weak.upgrade() {
            preview(&ui, path.as_str());
        }
    });
    let weak = ui.as_weak();
    page.on_library_queue(move |path| {
        if let Some(ui) = weak.upgrade() {
            session::add_waiting(&ui, vec![PathBuf::from(path.as_str())]);
        }
    });
    let weak = ui.as_weak();
    page.on_library_send(move |path, pad| {
        if let Some(ui) = weak.upgrade() {
            session::begin_send(&ui, &send, vec![(pad, PathBuf::from(path.as_str()))], false);
        }
    });
}

/// The files of the sound library of this computer, as it holds them now.
pub fn library_files() -> Vec<PathBuf> {
    LIB.with_borrow(|l| {
        l.as_ref()
            .map(|l| lock(&l.library).sounds().iter().map(|s| s.path.clone()).collect())
            .unwrap_or_default()
    })
}

/// Lists again what another console's page may have changed meanwhile: folders, tags, favourites.
pub fn shown(ui: &AppWindow) {
    show_folders(ui, &Preferences::load(&prefs::path()).library_folders);
    refresh(ui);
}

/// Starts reading the folders, if any was chosen.
pub fn scan_at_start(ui: &AppWindow) {
    if !Preferences::load(&prefs::path()).library_folders.is_empty() {
        scan(ui);
    }
}
