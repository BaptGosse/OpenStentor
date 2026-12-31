//! Files dragged from the file manager onto the window.
//!
//! The winit backend of Slint 1.18 does not hand drops from other applications to the `DropArea`
//! items, but winit reports every dropped file. They are gathered here and given to the window
//! as the drop a `DropArea` receives, at the last place the pointer was seen. When no drop area
//! is there (the window does not know where the pointer is during such a drag on some systems),
//! the sounds go to the selected pad of the Pads page, or to the end of the soundboard.

use std::cell::RefCell;
use std::path::PathBuf;
use std::time::Duration;

use i_slint_core::input::BackendDragEvent;
use i_slint_core::items::{AllowedDragActions, DragAction, DropEvent};
use i_slint_core::window::WindowInner;
use slint::winit_030::winit::event::WindowEvent;
use slint::{ComponentHandle, LogicalPosition, Timer};

use crate::cli::Page;
use crate::pages::pads::{pc_board, session};
use crate::window::{Component, showing};
use crate::{AppWindow, PadsPage, Soundboard};

/// Files of one drop arrive as separate events in a row; this is how long the last is waited for.
const GATHER: Duration = Duration::from_millis(60);

#[derive(Default)]
struct Gathering {
    files: Vec<PathBuf>,
    pointer: LogicalPosition,
    round: u64,
}

thread_local! {
    static GATHERING: RefCell<Gathering> = RefCell::new(Gathering::default());
}

/// Follows the events of the window: the pointer, and the files dropped on it.
pub fn follow(ui: &slint::Weak<Component>, window: &slint::Window, event: &WindowEvent) {
    match event {
        WindowEvent::CursorMoved { position, .. } => {
            let scale = window.scale_factor().max(0.1);
            GATHERING.with(|g| {
                g.borrow_mut().pointer =
                    LogicalPosition::new(position.x as f32 / scale, position.y as f32 / scale);
            });
        }
        WindowEvent::DroppedFile(path) => {
            let round = GATHERING.with(|g| {
                let mut g = g.borrow_mut();
                g.files.push(path.clone());
                g.round += 1;
                g.round
            });
            let weak = ui.clone();
            Timer::single_shot(GATHER, move || {
                let ready = GATHERING.with(|g| {
                    let mut g = g.borrow_mut();
                    (g.round == round).then(|| (std::mem::take(&mut g.files), g.pointer))
                });
                if let (Some((files, pointer)), Some(ui)) = (ready, weak.upgrade().and_then(|c| showing(&c)))
                {
                    deliver(&ui, files, pointer);
                }
            });
        }
        _ => {}
    }
}

fn deliver(ui: &AppWindow, files: Vec<PathBuf>, pointer: LogicalPosition) {
    if files.is_empty() {
        return;
    }
    let mut event = DropEvent::default();
    event.data.set_file_paths(&files);
    event.position = pointer;
    event.proposed_action = DragAction::Copy;
    let allowed = AllowedDragActions { copy: true, move_: false, link: false };
    let inner = WindowInner::from_pub(ui.window());
    let accepted = inner
        .process_drag_event(BackendDragEvent::Move { event: event.clone(), allowed })
        .is_some_and(|a| a != DragAction::None);
    if accepted {
        inner.process_drag_event(BackendDragEvent::Drop { event, allowed });
    } else {
        inner.process_drag_event(BackendDragEvent::Leave);
        unplaced(ui, files);
    }
}

/// A drop that no drop area took: the pads page or the soundboard gets it, nothing else.
fn unplaced(ui: &AppWindow, files: Vec<PathBuf>) {
    if Page::of(ui.get_page()) != Some(Page::Pads) {
        return;
    }
    if ui.global::<Soundboard>().get_open() {
        return pc_board::drop_unplaced(ui, files);
    }
    let page = ui.global::<PadsPage>();
    if page.get_presenting() {
        return;
    }
    let slot = page.get_selected_slot().max(0);
    session::drop_unplaced(ui, files, page.get_bank() * page.get_pads_per_bank() + slot);
}
