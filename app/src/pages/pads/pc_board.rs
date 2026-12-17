//! The soundboard of this computer on the Pads page: the tiles of the page shown, what plays and
//! how far it is, and what the person does to them. The board itself is [`crate::soundboard`];
//! nothing here reaches the console.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::Duration;

use openstentor_i18n::tr;
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};

use super::moves::Payload;
use super::sounds::library_files;
use crate::api::sounds::{self, Play, SoundMode};
use crate::pages::app_settings;
use crate::pages::pad_actions::{self, Output};
use crate::soundboard::{self, Gesture, Soundboard as Board, Tile};
use crate::window::{At, WeakWindow};
use crate::{AppWindow, PadsPage, SoundTile, Soundboard, ToastKind, Ui};

/// How often what plays is looked at, to move the bars of the tiles.
const TICK: Duration = Duration::from_millis(250);
/// What the progress of a tile must change by to be drawn again.
const STEP: f32 = 0.004;
/// Counts what was changed in the board, so that every window shows it again.
static GENERATION: AtomicU64 = AtomicU64::new(1);

/// What a window remembers of the board.
#[derive(Default)]
struct Shown {
    model: Option<Rc<VecModel<SoundTile>>>,
    outputs: Vec<Output>,
    /// The output of the board, to find what plays without asking the board.
    output: Option<String>,
    /// The pad of the console that each choice of the list stands for, after "No pad".
    pads: Vec<i32>,
    seen: u64,
    timer: Option<Timer>,
}

struct Job {
    id: u32,
    gesture: Gesture,
    window: WeakWindow,
}

/// Presses and releases are done in order by one thread: starting a sound can take a moment, and a
/// release must not overtake its press.
static JOBS: LazyLock<Mutex<mpsc::Sender<Job>>> = LazyLock::new(|| {
    let (sender, jobs) = mpsc::channel::<Job>();
    std::thread::spawn(move || {
        for job in jobs {
            let result = soundboard::trigger(job.id, job.gesture);
            let _ = job.window.upgrade_in_event_loop(move |ui| {
                if let Err(why) = result {
                    notify(&ui, why.to_string());
                }
                tick(&ui);
            });
        }
    });
    Mutex::new(sender)
});

fn notify(ui: &AppWindow, text: String) {
    ui.global::<Ui>().invoke_notify(ToastKind::Warning, text.as_str().into());
}

fn inform(ui: &AppWindow, text: String) {
    ui.global::<Ui>().invoke_notify(ToastKind::Success, text.as_str().into());
}

fn strings(items: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(items.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

fn id_of(id: u32) -> i32 {
    i32::try_from(id).unwrap_or(i32::MAX)
}

fn tile_id(id: i32) -> Option<u32> {
    u32::try_from(id).ok()
}

fn colour(index: u8) -> Color {
    let rgb = super::PALETTE.get(usize::from(index)).copied().unwrap_or(0x5a5a64);
    Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

fn file_name(file: &Path) -> String {
    file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn page_label(number: usize, name: &str) -> String {
    if name.is_empty() { tr!("Page {number}", number = number + 1) } else { name.to_string() }
}

fn row(tile: &Tile, board: &Board, running: &[(String, Duration)], per_bank: i32) -> SoundTile {
    let status = soundboard::status_of(&board.play_of(tile), running);
    SoundTile {
        id: id_of(tile.id),
        name: tile.name.as_str().into(),
        colour: colour(tile.colour),
        colour_index: i32::from(tile.colour),
        file: tile.file.to_string_lossy().as_ref().into(),
        file_name: file_name(&tile.file).into(),
        volume: i32::from(tile.volume),
        mode: tile.mode.index(),
        pad_text: tile.pad.map(|p| soundboard::pad_words(p, per_bank)).unwrap_or_default().into(),
        gone: soundboard::is_gone(&tile.file),
        playing: status.playing,
        progress: status.progress,
        shortcut: tile.shortcut,
    }
}

fn none_chosen() -> SoundTile {
    SoundTile { id: -1, ..SoundTile::default() }
}

/// Puts `rows` in the model. A model that keeps the same tiles in the same order is changed row by
/// row, so that the tiles on the screen stay where they are, under a finger that is still on one.
fn sync(model: &VecModel<SoundTile>, rows: Vec<SoundTile>) {
    let same = model.row_count() == rows.len()
        && rows.iter().enumerate().all(|(i, r)| model.row_data(i).is_some_and(|m| m.id == r.id));
    if !same {
        model.set_vec(rows);
        return;
    }
    for (i, r) in rows.into_iter().enumerate() {
        if model.row_data(i).is_some_and(|m| m != r) {
            model.set_row_data(i, r);
        }
    }
}

fn current_page(board: &Board, page: i32) -> usize {
    usize::try_from(page).unwrap_or(0).min(board.pages.len().saturating_sub(1))
}

/// The list of the pads that can play the tile `tile`, and which is its own.
fn show_pads(ui: &AppWindow, tile: Option<&Tile>) {
    let page = ui.global::<Soundboard>();
    let per_bank = ui.global::<PadsPage>().get_pads_per_bank().max(1);
    let own = tile.and_then(|t| t.pad);
    let pads = app_settings::trigger_pads(ui, own);
    let mut labels = vec![tr!("No pad")];
    let mut indexes: Vec<i32> = Vec::new();
    for (index, busy) in &pads {
        let words = soundboard::pad_words(*index, per_bank);
        labels.push(if *busy { tr!("{pad}, already set", pad = words) } else { words });
        indexes.push(*index);
    }
    let mut chosen = own.and_then(|p| indexes.iter().position(|i| *i == p)).map_or(0, |i| i + 1);
    if let Some(p) = own.filter(|p| !indexes.contains(p)) {
        labels.push(tr!("{name} (not connected)", name = soundboard::pad_words(p, per_bank)));
        indexes.push(p);
        chosen = labels.len() - 1;
    }
    page.set_pad_offered(!pads.is_empty());
    page.set_pad_choices(strings(labels));
    page.set_pad_choice(i32::try_from(chosen).unwrap_or(0));
    ui.state::<Shown>().borrow_mut().pads = indexes;
}

/// Shows the whole board again, from the file.
pub fn refresh(ui: &AppWindow) {
    let page = ui.global::<Soundboard>();
    let (board, damaged) = soundboard::with(|s| (s.board().clone(), s.damaged()));
    let generation = GENERATION.load(Ordering::Relaxed);
    let per_bank = ui.global::<PadsPage>().get_pads_per_bank().max(1);
    let at = current_page(&board, page.get_page());
    page.set_page(i32::try_from(at).unwrap_or(0));
    page.set_pages(strings(board.pages.iter().enumerate().map(|(i, p)| page_label(i, &p.name))));
    page.set_page_name(board.pages[at].name.as_str().into());
    page.set_damaged(damaged);

    let running = soundboard::running();
    let tiles = &board.pages[at].tiles;
    let rows: Vec<SoundTile> = tiles.iter().map(|t| row(t, &board, &running, per_bank)).collect();
    let chosen = tile_id(page.get_selected()).and_then(|id| tiles.iter().find(|t| t.id == id));
    page.set_selected(chosen.map_or(-1, |t| id_of(t.id)));
    page.set_chosen(chosen.map_or_else(none_chosen, |t| row(t, &board, &running, per_bank)));
    page.set_any_playing(!running.is_empty());

    let state = ui.state::<Shown>();
    {
        let mut shown = state.borrow_mut();
        shown.output = board.output.clone();
        shown.seen = generation;
    }
    let kept = state.borrow().model.clone();
    let model = match kept {
        Some(model) => model,
        None => {
            let model = Rc::new(VecModel::<SoundTile>::default());
            page.set_tiles(ModelRc::from(model.clone()));
            state.borrow_mut().model = Some(model.clone());
            model
        }
    };
    sync(&model, rows);

    let mut outputs = crate::pages::computer::outputs(ui);
    if !crate::platform::SOUND_OUTPUT {
        outputs.truncate(1);
    }
    let output =
        if crate::platform::SOUND_OUTPUT { pad_actions::with_output(&mut outputs, &board.output) } else { 0 };
    page.set_outputs(strings(outputs.iter().map(|o| o.label.clone())));
    page.set_output(i32::try_from(output).unwrap_or(0));
    page.set_output_ok(crate::platform::SOUND_OUTPUT);
    page.set_volume_ok(crate::platform::SOUND_VOLUME);
    state.borrow_mut().outputs = outputs;
    show_pads(ui, chosen);
}

/// Moves the bars of the tiles and tells what plays. Shows the board again first when another
/// window or a command changed it.
pub fn tick(ui: &AppWindow) {
    let page = ui.global::<Soundboard>();
    if !page.get_open() {
        return;
    }
    let state = ui.state::<Shown>();
    if state.borrow().seen != GENERATION.load(Ordering::Relaxed) {
        refresh(ui);
        return;
    }
    let output = state.borrow().output.clone();
    let running = soundboard::running();
    page.set_any_playing(!running.is_empty());
    let follow = |row: &mut SoundTile| {
        let play = Play {
            file: PathBuf::from(row.file.as_str()),
            output: output.clone(),
            volume: 100,
            mode: SoundMode::Toggle,
        };
        let status = soundboard::status_of(&play, &running);
        let changed = row.playing != status.playing || (row.progress - status.progress).abs() > STEP;
        row.playing = status.playing;
        row.progress = status.progress;
        changed
    };
    let tiles = page.get_tiles();
    for i in 0..tiles.row_count() {
        let Some(mut row) = tiles.row_data(i) else { continue };
        if follow(&mut row) {
            tiles.set_row_data(i, row);
        }
    }
    let mut chosen = page.get_chosen();
    if chosen.id >= 0 && follow(&mut chosen) {
        page.set_chosen(chosen);
    }
}

/// Applies `change` to the board and keeps it; says why when it could not be kept.
fn edit<R>(ui: &AppWindow, change: impl FnOnce(&mut Board) -> R) -> R {
    let (result, problem) = soundboard::with(|s| s.edit(change));
    GENERATION.fetch_add(1, Ordering::Relaxed);
    if let Some(why) = problem {
        notify(ui, tr!("The soundboard could not be kept: {error}", error = why));
    }
    result
}

fn trigger(ui: &AppWindow, id: i32, gesture: Gesture) {
    let Some(id) = tile_id(id) else { return };
    let sender = JOBS.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = sender.send(Job { id, gesture, window: ui.as_weak() });
}

/// Chooses the tile `id`, without showing the whole board again: a tile that is pressed is chosen
/// while the finger is still on it.
fn choose(ui: &AppWindow, id: i32) {
    let page = ui.global::<Soundboard>();
    let board = soundboard::snapshot();
    let at = current_page(&board, page.get_page());
    let tile = tile_id(id).and_then(|id| board.pages[at].tiles.iter().find(|t| t.id == id));
    page.set_selected(tile.map_or(-1, |t| id_of(t.id)));
    let per_bank = ui.global::<PadsPage>().get_pads_per_bank().max(1);
    let running = soundboard::running();
    page.set_chosen(tile.map_or_else(none_chosen, |t| row(t, &board, &running, per_bank)));
    show_pads(ui, tile);
}

/// Makes the pad of the tile `id` play what the tile plays now, or stops it from doing so.
fn follow_pad(ui: &AppWindow, id: u32) {
    let Some((pad, play)) = soundboard::with(|s| {
        let board = s.board();
        board.tile(id).and_then(|t| t.pad.map(|p| (p, board.play_of(t))))
    }) else {
        return;
    };
    if let Err(why) = app_settings::bind_tile(ui, pad, Some(play)) {
        notify(ui, why);
    }
}

fn follow_every_pad(ui: &AppWindow) {
    let ids: Vec<u32> =
        soundboard::with(|s| s.board().tiles().filter(|t| t.pad.is_some()).map(|t| t.id).collect());
    for id in ids {
        follow_pad(ui, id);
    }
}

fn let_go_of_pad(ui: &AppWindow, pad: Option<i32>) {
    if let Some(pad) = pad
        && let Err(why) = app_settings::bind_tile(ui, pad, None)
    {
        notify(ui, why);
    }
}

fn warm_up(file: &Path) {
    if crate::paths::is_demo() || !file.is_file() {
        return;
    }
    let file = file.to_path_buf();
    std::thread::spawn(move || {
        let _ = sounds::playable(&file);
    });
}

fn add_files(ui: &AppWindow, files: &[PathBuf], before: Option<u32>) {
    let page = current_page(&soundboard::snapshot(), ui.global::<Soundboard>().get_page());
    let kept: Vec<&PathBuf> = files.iter().filter(|f| soundboard::is_sound_file(f)).collect();
    if kept.is_empty() {
        notify(ui, tr!("Only sound files can be added to the soundboard."));
        return;
    }
    let last = edit(ui, |b| kept.iter().filter_map(|f| b.add_tile(page, before, f)).last());
    for file in &kept {
        warm_up(file);
    }
    if let Some(id) = last {
        ui.global::<Soundboard>().set_selected(id_of(id));
    }
    refresh(ui);
    if kept.len() < files.len() {
        notify(ui, tr!("Only the sound files were added to the soundboard."));
    }
}

fn dropped(ui: &AppWindow, data: &slint::DataTransfer, before: i32) {
    let before = tile_id(before);
    if data.has_file_paths() {
        let files: Vec<PathBuf> =
            data.file_paths().map(|p| p.map(Path::to_path_buf).collect()).unwrap_or_default();
        return add_files(ui, &files, before);
    }
    let text = data.plain_text().unwrap_or_default();
    if let Some(id) = text.as_str().strip_prefix("tile:").and_then(|n| n.parse::<u32>().ok()) {
        let page = current_page(&soundboard::snapshot(), ui.global::<Soundboard>().get_page());
        edit(ui, |b| b.move_before(id, page, before));
        refresh(ui);
        return;
    }
    if let Some(Payload::Sound(file)) = Payload::parse(text.as_str()) {
        add_files(ui, &[file], before);
    }
}

/// What a drag carries: 1 a tile of the board, 2 sounds, 0 anything else.
fn drag_kind(data: &slint::DataTransfer) -> i32 {
    if data.has_file_paths() {
        return 2;
    }
    let text = data.plain_text().unwrap_or_default();
    if text.as_str().strip_prefix("tile:").is_some_and(|n| n.parse::<u32>().is_ok()) {
        return 1;
    }
    if matches!(Payload::parse(text.as_str()), Some(Payload::Sound(_))) { 2 } else { 0 }
}

fn add_from_pad(ui: &AppWindow, index: i32) {
    let pads = ui.global::<PadsPage>().get_pads();
    let Some(pad) = usize::try_from(index).ok().and_then(|i| pads.row_data(i)) else { return };
    let library = library_files();
    let Some(file) = soundboard::library_match(pad.file_path.as_str(), &library) else {
        notify(
            ui,
            tr!(
                "This sound is not in your library. Save it to this computer from the pad, add its folder to the library, then try again."
            ),
        );
        return;
    };
    let page = current_page(&soundboard::snapshot(), ui.global::<Soundboard>().get_page());
    let name = pad.name.to_string();
    let hue = u8::try_from(pad.colour_index).ok().filter(|c| *c < soundboard::COLOURS);
    let id = edit(ui, |b| {
        let id = b.add_tile(page, None, &file)?;
        if !name.trim().is_empty() {
            b.rename_tile(id, &name);
        }
        if let Some(hue) = hue {
            b.edit_tile(id, |t| t.colour = hue);
        }
        Some(id)
    });
    let Some(id) = id else { return };
    warm_up(&file);
    ui.global::<Soundboard>().set_selected(id_of(id));
    refresh(ui);
    let shown = soundboard::with(|s| s.board().tile(id).map(|t| t.name.clone())).unwrap_or_default();
    inform(ui, tr!("{name} is on the soundboard.", name = shown));
}

/// Opens the board from a demonstration state: `soundboard`, with `-edit` for the editor of a tile,
/// `-library` for the library beside it, or `-empty` for a board with nothing on it.
pub fn demo(ui: &AppWindow, word: &str) {
    let page = ui.global::<Soundboard>();
    page.set_open(true);
    if word == "soundboard-empty" {
        soundboard::demo_empty();
        GENERATION.fetch_add(1, Ordering::Relaxed);
    }
    refresh(ui);
    match word {
        "soundboard-edit" => {
            let first = page.get_tiles().row_data(2).map_or(-1, |t| t.id);
            choose(ui, first);
            page.set_editing(true);
        }
        "soundboard-library" => page.set_library(true),
        _ => {}
    }
}

/// Connects the soundboard of one window.
pub fn wire(ui: &AppWindow) {
    let page = ui.global::<Soundboard>();
    let state = ui.state::<Shown>();
    let model = Rc::new(VecModel::<SoundTile>::default());
    page.set_tiles(ModelRc::from(model.clone()));
    {
        let mut state = state.borrow_mut();
        state.model = Some(model);
        state.seen = 0;
        let weak = ui.as_weak();
        let timer = Timer::default();
        timer.start(TimerMode::Repeated, TICK, move || {
            if let Some(ui) = weak.upgrade() {
                tick(&ui);
            }
        });
        state.timer = Some(timer);
    }

    let weak = ui.as_weak();
    page.on_refresh(move || {
        if let Some(ui) = weak.upgrade() {
            refresh(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_press(move |id| {
        if let Some(ui) = weak.upgrade() {
            trigger(&ui, id, Gesture::Press);
        }
    });
    let weak = ui.as_weak();
    page.on_release(move |id| {
        if let Some(ui) = weak.upgrade() {
            trigger(&ui, id, Gesture::Release);
        }
    });
    let weak = ui.as_weak();
    page.on_test(move |id| {
        let Some(ui) = weak.upgrade() else { return };
        let playing = ui.global::<Soundboard>().get_tiles().iter().any(|t| t.id == id && t.playing);
        if let Some(tile) = tile_id(id).filter(|_| playing) {
            soundboard::stop(Some(tile));
            tick(&ui);
        } else {
            trigger(&ui, id, Gesture::Whole);
        }
    });
    let weak = ui.as_weak();
    page.on_stop_all(move || {
        if let Some(ui) = weak.upgrade() {
            soundboard::stop(None);
            tick(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_select(move |id| {
        if let Some(ui) = weak.upgrade() {
            choose(&ui, id);
        }
    });
    let weak = ui.as_weak();
    page.on_cursor(move |dx, dy, columns| {
        let Some(ui) = weak.upgrade() else { return };
        let page = ui.global::<Soundboard>();
        let ids: Vec<i32> = page.get_tiles().iter().map(|t| t.id).collect();
        if ids.is_empty() {
            return;
        }
        let from = ids.iter().position(|i| *i == page.get_selected());
        let last = ids.len() - 1;
        let to = match from {
            None => 0,
            Some(at) => {
                let moved = i64::try_from(at).unwrap_or(0)
                    + i64::from(dx)
                    + i64::from(dy) * i64::from(columns.max(1));
                usize::try_from(moved.clamp(0, i64::try_from(last).unwrap_or(0))).unwrap_or(at)
            }
        };
        choose(&ui, ids[to]);
    });
    let weak = ui.as_weak();
    page.on_step(move |id, step| {
        let (Some(ui), Some(id)) = (weak.upgrade(), tile_id(id)) else { return };
        if edit(&ui, |b| b.step_tile(id, step)) {
            refresh(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_rename_tile(move |id, name| {
        let (Some(ui), Some(id)) = (weak.upgrade(), tile_id(id)) else { return };
        let same = soundboard::with(|s| s.board().tile(id).is_none_or(|t| t.name == name.trim()));
        if same {
            return;
        }
        edit(&ui, |b| b.rename_tile(id, &name));
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_set_colour(move |id, index| {
        let (Some(ui), Some(id), Ok(index)) = (weak.upgrade(), tile_id(id), u8::try_from(index)) else {
            return;
        };
        if index < soundboard::COLOURS {
            edit(&ui, |b| b.edit_tile(id, |t| t.colour = index));
            refresh(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_set_volume(move |id, volume| {
        let (Some(ui), Some(id)) = (weak.upgrade(), tile_id(id)) else { return };
        let volume = u8::try_from(volume.clamp(0, 100)).unwrap_or(100);
        edit(&ui, |b| b.edit_tile(id, |t| t.volume = volume));
        follow_pad(&ui, id);
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_set_mode(move |id, mode| {
        let (Some(ui), Some(id)) = (weak.upgrade(), tile_id(id)) else { return };
        let mode = SoundMode::from_index(mode);
        edit(&ui, |b| b.edit_tile(id, |t| t.mode = mode));
        follow_pad(&ui, id);
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_set_shortcut(move |id, on| {
        let (Some(ui), Some(id)) = (weak.upgrade(), tile_id(id)) else { return };
        edit(&ui, |b| b.edit_tile(id, |t| t.shortcut = on));
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_set_pad(move |id, choice| {
        let (Some(ui), Some(id)) = (weak.upgrade(), tile_id(id)) else { return };
        let wanted: Option<i32> = usize::try_from(choice)
            .ok()
            .and_then(|c| c.checked_sub(1))
            .and_then(|c| ui.state::<Shown>().borrow().pads.get(c).copied());
        let before = soundboard::with(|s| s.board().tile(id).and_then(|t| t.pad));
        if before == wanted {
            refresh(&ui);
            return;
        }
        if let Some(pad) = wanted {
            let play = soundboard::with(|s| s.board().tile(id).map(|t| s.board().play_of(t)));
            let Some(play) = play else { return };
            match app_settings::bind_tile(&ui, pad, Some(play)) {
                Ok(None) => {}
                Ok(Some(note)) => notify(&ui, note),
                Err(why) => {
                    notify(&ui, why);
                    refresh(&ui);
                    return;
                }
            }
        }
        let_go_of_pad(&ui, before);
        edit(&ui, |b| b.edit_tile(id, |t| t.pad = wanted));
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_move_to_page(move |id, to| {
        let (Some(ui), Some(id), Ok(to)) = (weak.upgrade(), tile_id(id), usize::try_from(to)) else { return };
        if edit(&ui, |b| b.move_before(id, to, None)) {
            refresh(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_remove_tile(move |id| {
        let (Some(ui), Some(id)) = (weak.upgrade(), tile_id(id)) else { return };
        soundboard::stop(Some(id));
        let gone = edit(&ui, |b| b.remove_tile(id));
        let_go_of_pad(&ui, gone.and_then(|t| t.pad));
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_sound_chosen(move |path| {
        let Some(ui) = weak.upgrade() else { return };
        let Some(id) = tile_id(ui.global::<Soundboard>().get_library_tile()) else { return };
        let file = PathBuf::from(path.as_str());
        warm_up(&file);
        soundboard::stop(Some(id));
        edit(&ui, |b| b.edit_tile(id, |t| t.file = file.clone()));
        follow_pad(&ui, id);
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_add_sound(move |path| {
        if let Some(ui) = weak.upgrade() {
            add_files(&ui, &[PathBuf::from(path.as_str())], None);
        }
    });
    let weak = ui.as_weak();
    page.on_dropped(move |data, before| {
        if let Some(ui) = weak.upgrade() {
            dropped(&ui, &data, before);
        }
    });
    let weak = ui.as_weak();
    page.on_add_page(move || {
        let Some(ui) = weak.upgrade() else { return };
        let at = edit(&ui, |b| b.add_page(""));
        let page = ui.global::<Soundboard>();
        page.set_page(i32::try_from(at).unwrap_or(0));
        page.set_selected(-1);
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_select_page(move |at| {
        let Some(ui) = weak.upgrade() else { return };
        let page = ui.global::<Soundboard>();
        page.set_page(at);
        page.set_selected(-1);
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_rename_page(move |at, name| {
        let (Some(ui), Ok(at)) = (weak.upgrade(), usize::try_from(at)) else { return };
        let same = soundboard::with(|s| s.board().pages.get(at).is_none_or(|p| p.name == name.trim()));
        if same {
            return;
        }
        edit(&ui, |b| b.rename_page(at, &name));
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_remove_page(move |at| {
        let (Some(ui), Ok(at)) = (weak.upgrade(), usize::try_from(at)) else { return };
        let ids: Vec<u32> = soundboard::with(|s| {
            s.board().pages.get(at).map(|p| p.tiles.iter().map(|t| t.id).collect()).unwrap_or_default()
        });
        for id in ids {
            soundboard::stop(Some(id));
        }
        let gone = edit(&ui, |b| b.remove_page(at));
        for tile in gone.iter().flat_map(|p| p.tiles.iter()) {
            let_go_of_pad(&ui, tile.pad);
        }
        let page = ui.global::<Soundboard>();
        page.set_selected(-1);
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_set_output(move |choice| {
        let Some(ui) = weak.upgrade() else { return };
        let node = usize::try_from(choice)
            .ok()
            .and_then(|c| ui.state::<Shown>().borrow().outputs.get(c).map(|o| o.node.clone()));
        let Some(node) = node else { return };
        edit(&ui, |b| b.output = node);
        follow_every_pad(&ui);
        refresh(&ui);
    });
    let weak = ui.as_weak();
    page.on_add_from_pad(move |index| {
        if let Some(ui) = weak.upgrade() {
            add_from_pad(&ui, index);
        }
    });
    page.on_drag_kind(|data| drag_kind(&data));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unnamed_page_is_called_by_its_number() {
        assert_eq!(page_label(0, ""), "Page 1");
        assert_eq!(page_label(2, "Intros"), "Intros");
    }

    #[test]
    fn a_colour_outside_the_palette_is_grey() {
        assert_eq!(colour(200), Color::from_rgb_u8(0x5a, 0x5a, 0x64));
        assert_ne!(colour(0), colour(1));
    }

    #[test]
    fn ids_cross_into_the_interface_and_back() {
        assert_eq!(id_of(7), 7);
        assert_eq!(id_of(u32::MAX), i32::MAX);
        assert_eq!(tile_id(7), Some(7));
        assert_eq!(tile_id(-1), None);
    }

    #[test]
    fn the_name_of_a_file_is_what_follows_the_last_separator() {
        assert_eq!(file_name(Path::new("/s/horn.wav")), "horn.wav");
        assert_eq!(file_name(Path::new("")), "");
    }

    #[test]
    fn the_page_shown_stays_inside_the_board() {
        let mut board = Board::default();
        board.add_page("two");
        assert_eq!(current_page(&board, 0), 0);
        assert_eq!(current_page(&board, 1), 1);
        assert_eq!(current_page(&board, 9), 1);
        assert_eq!(current_page(&board, -3), 0);
    }

    #[test]
    fn a_model_with_the_same_tiles_is_changed_in_place() {
        let tile = |id: i32, playing: bool| SoundTile { id, playing, ..SoundTile::default() };
        let model = VecModel::from(vec![tile(1, false), tile(2, false)]);
        sync(&model, vec![tile(1, false), tile(2, true)]);
        assert_eq!(model.row_data(1).map(|t| t.playing), Some(true));
        sync(&model, vec![tile(2, true), tile(1, false)]);
        assert_eq!(model.row_data(0).map(|t| t.id), Some(2));
        sync(&model, Vec::new());
        assert_eq!(model.row_count(), 0);
    }
}
