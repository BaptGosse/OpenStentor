//! The size of the interface: one factor over the whole window, applied as the scale factor of the
//! window, so that text, spacing and drawings grow together.
//!
//! The winit backend gives the window the factor of its screen when the window is made and each
//! time the screen changes, and never asks anybody else. So the factor wanted is applied on top of
//! the one of the screen at each event that can follow such a change, and the logical size of the
//! window is told again, since it is the physical size divided by the new factor.

use std::time::Duration;

use slint::platform::WindowEvent as Told;
use slint::winit_030::WinitWindowAccessor;
use slint::winit_030::winit::event::WindowEvent;
use slint::{ComponentHandle, Timer};

use crate::window::Component;
use crate::{PrefsPage, Theme};

/// The sizes offered, in percent.
pub const SIZES: [u32; 6] = [90, 100, 115, 130, 150, 175];

pub const DEFAULT: u32 = 100;

/// The size offered that is nearest to `percent`, so that a value written by hand still means something.
pub fn nearest(percent: u32) -> u32 {
    SIZES.iter().copied().min_by_key(|size| size.abs_diff(percent)).unwrap_or(DEFAULT)
}

/// Place of `percent` in [`SIZES`], 100 % when it is not there.
pub fn index(percent: u32) -> i32 {
    let at = SIZES.iter().position(|size| *size == nearest(percent)).unwrap_or(1);
    at as i32
}

pub fn from_index(index: i32) -> u32 {
    usize::try_from(index).ok().and_then(|i| SIZES.get(i)).copied().unwrap_or(DEFAULT)
}

/// The size after a key: one step up, one step down, or back to 100 % for `0`.
pub fn step(percent: u32, direction: i32) -> u32 {
    if direction == 0 {
        return DEFAULT;
    }
    let at = i64::from(index(percent)) + i64::from(direction.signum());
    let at = at.clamp(0, SIZES.len() as i64 - 1);
    SIZES[at as usize]
}

pub fn factor(percent: u32) -> f32 {
    nearest(percent) as f32 / 100.0
}

/// A size written as `130` or `130%`.
pub fn parse(word: &str) -> Option<u32> {
    word.trim().trim_end_matches('%').trim().parse().ok().map(nearest)
}

/// The words of the choices.
pub fn names() -> Vec<String> {
    SIZES.iter().map(|size| format!("{size} %")).collect()
}

/// The size of this window in percent.
pub fn percent(ui: &Component) -> u32 {
    nearest((ui.global::<Theme>().get_zoom() * 100.0).round() as u32)
}

/// Puts the size in this window, now.
pub fn dress(ui: &Component, percent: u32) {
    ui.global::<Theme>().set_zoom(factor(percent));
    ui.global::<PrefsPage>().set_size(index(percent));
    apply(ui.window(), factor(percent));
}

/// Makes the scale factor of `window` the one of its screen times `zoom`.
fn apply(window: &slint::Window, zoom: f32) {
    let Some(screen) = window.with_winit_window(|frame| frame.scale_factor() as f32) else { return };
    let wanted = screen * zoom;
    if (window.scale_factor() - wanted).abs() < 0.001 {
        return;
    }
    let _ = window.dispatch_event_with_result(Told::ScaleFactorChanged { scale_factor: wanted });
    let _ = window.dispatch_event_with_result(Told::Resized { size: window.size().to_logical(wanted) });
}

/// What to do with an event of the window before Slint handles it. A change of screen is handled by
/// Slint with the factor of the screen alone, so the right one is put back right after.
pub fn follow(ui: &slint::Weak<Component>, window: &slint::Window, event: &WindowEvent) {
    let Some(strong) = ui.upgrade() else { return };
    let zoom = strong.global::<Theme>().get_zoom();
    match event {
        WindowEvent::ScaleFactorChanged { .. } => {
            let weak = ui.clone();
            Timer::single_shot(Duration::ZERO, move || {
                if let Some(ui) = weak.upgrade() {
                    apply(ui.window(), ui.global::<Theme>().get_zoom());
                }
            });
        }
        WindowEvent::Resized(_)
        | WindowEvent::Moved(_)
        | WindowEvent::Focused(_)
        | WindowEvent::Occluded(_) => {
            apply(window, zoom);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_that_is_not_offered_becomes_the_nearest_one() {
        assert_eq!(nearest(100), 100);
        assert_eq!(nearest(0), 90);
        assert_eq!(nearest(121), 115);
        assert_eq!(nearest(125), 130);
        assert_eq!(nearest(900), 175);
    }

    #[test]
    fn the_keys_step_through_the_list_and_stop_at_its_ends() {
        assert_eq!(step(100, 1), 115);
        assert_eq!(step(115, 1), 130);
        assert_eq!(step(175, 1), 175);
        assert_eq!(step(100, -1), 90);
        assert_eq!(step(90, -1), 90);
        assert_eq!(step(150, 0), 100);
    }

    #[test]
    fn the_places_and_the_sizes_match() {
        for (i, size) in SIZES.iter().enumerate() {
            assert_eq!(index(*size), i as i32);
            assert_eq!(from_index(i as i32), *size);
        }
        assert_eq!(from_index(-1), 100);
        assert_eq!(from_index(6), 100);
        assert_eq!(names().len(), SIZES.len());
    }

    #[test]
    fn a_size_is_read_with_or_without_its_sign() {
        assert_eq!(parse("130"), Some(130));
        assert_eq!(parse(" 150 % "), Some(150));
        assert_eq!(parse("big"), None);
        assert!((factor(130) - 1.3).abs() < f32::EPSILON);
    }
}
