//! What is taken out of a recording on this computer: a short list of passages kept beside the
//! copy, never in the original, with undo and redo. The export applies it.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Name of the file kept in the recording's folder.
pub const FILE: &str = ".openstentor-edits.json";
/// Length of the fade at each join, in seconds.
pub const FADE_S: f64 = 0.04;
/// A passage shorter than this is not worth a cut.
pub const LEAST_S: f64 = 0.05;

/// A passage taken out, in seconds of the original.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cut {
    pub start: f64,
    pub end: f64,
}

impl Cut {
    pub fn length(&self) -> f64 {
        (self.end - self.start).max(0.0)
    }
}

/// Where a cut is in the recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Start,
    Middle,
    End,
}

/// The cuts of one recording, and what can be undone or redone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cuts {
    list: Vec<Cut>,
    undo: Vec<Vec<Cut>>,
    redo: Vec<Vec<Cut>>,
}

fn merged(mut list: Vec<Cut>) -> Vec<Cut> {
    list.retain(|c| c.start.is_finite() && c.end.is_finite() && c.length() > 0.0);
    list.sort_by(|a, b| a.start.total_cmp(&b.start));
    let mut out: Vec<Cut> = Vec::with_capacity(list.len());
    for cut in list {
        match out.last_mut() {
            Some(last) if cut.start <= last.end => last.end = last.end.max(cut.end),
            _ => out.push(cut),
        }
    }
    out
}

impl Cuts {
    pub fn new(list: Vec<Cut>) -> Cuts {
        Cuts { list: merged(list), undo: Vec::new(), redo: Vec::new() }
    }

    pub fn list(&self) -> &[Cut] {
        &self.list
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    fn change(&mut self, next: Vec<Cut>) -> bool {
        if next == self.list {
            return false;
        }
        self.undo.push(std::mem::replace(&mut self.list, next));
        self.redo.clear();
        true
    }

    /// Takes out `start..end` of a recording that lasts `duration`; passages that touch are joined.
    /// False when nothing changed: the passage is too short or already out.
    pub fn remove(&mut self, start: f64, end: f64, duration: f64) -> bool {
        if !start.is_finite() || !end.is_finite() {
            return false;
        }
        let (start, end) = (start.max(0.0), end.min(duration));
        if end - start < LEAST_S {
            return false;
        }
        let mut next = self.list.clone();
        next.push(Cut { start, end });
        self.change(merged(next))
    }

    /// Puts back the passage number `index` of [`Cuts::list`].
    pub fn restore(&mut self, index: usize) -> bool {
        if index >= self.list.len() {
            return false;
        }
        let mut next = self.list.clone();
        next.remove(index);
        self.change(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        let Some(before) = self.undo.pop() else { return false };
        self.redo.push(std::mem::replace(&mut self.list, before));
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(after) = self.redo.pop() else { return false };
        self.undo.push(std::mem::replace(&mut self.list, after));
        true
    }

    /// The passages that stay, as `(start, end)` in seconds of the original.
    pub fn kept(&self, duration: f64) -> Vec<(f64, f64)> {
        let mut out = Vec::with_capacity(self.list.len() + 1);
        let mut from = 0.0;
        for cut in &self.list {
            if cut.start > from {
                out.push((from, cut.start.min(duration)));
            }
            from = from.max(cut.end);
        }
        if from < duration {
            out.push((from, duration));
        }
        out.retain(|(s, e)| e - s > 0.0);
        out
    }

    /// How long the recording lasts once the cuts are applied.
    pub fn kept_length(&self, duration: f64) -> f64 {
        self.kept(duration).iter().map(|(s, e)| e - s).sum()
    }

    /// Where playback jumps to when it reaches a passage that is out: the end of that passage.
    pub fn skip_to(&self, position: f64) -> Option<f64> {
        self.list.iter().find(|c| position >= c.start && position < c.end).map(|c| c.end)
    }

    /// The time of a moment of the original in the recording with the cuts applied.
    pub fn edited_time(&self, t: f64) -> f64 {
        let taken: f64 = self.list.iter().map(|c| (c.end.min(t) - c.start).max(0.0)).sum();
        (t - taken).max(0.0)
    }

    pub fn place(&self, index: usize, duration: f64) -> Place {
        match self.list.get(index) {
            Some(c) if c.start <= 0.0005 => Place::Start,
            Some(c) if c.end >= duration - 0.0005 => Place::End,
            _ => Place::Middle,
        }
    }
}

/// What is kept beside a copy: the cuts, the title written in the exported files, the cover.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sidecar {
    pub cuts: Vec<Cut>,
    /// Cuts of the files that were not recorded together with the first one, by their path.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub apart: BTreeMap<String, Vec<Cut>>,
    /// Title for the exported files; empty means the name of the recording.
    pub title: String,
    /// File name of the cover, in the same folder; empty when there is none.
    pub cover: String,
}

impl Sidecar {
    /// The cuts of the recording, or those of `file` when it has its own.
    pub fn cuts_of(&self, file: Option<&str>) -> Vec<Cut> {
        match file {
            None => self.cuts.clone(),
            Some(file) => self.apart.get(file).cloned().unwrap_or_default(),
        }
    }

    pub fn set_cuts(&mut self, file: Option<&str>, cuts: Vec<Cut>) {
        match file {
            None => self.cuts = cuts,
            Some(file) if cuts.is_empty() => {
                self.apart.remove(file);
            }
            Some(file) => {
                self.apart.insert(file.to_string(), cuts);
            }
        }
    }
}

pub fn load(dir: &Path) -> Sidecar {
    fs::read_to_string(dir.join(FILE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Writes through a temporary file, so that it is never half written.
pub fn save(dir: &Path, sidecar: &Sidecar) -> io::Result<()> {
    let text = serde_json::to_string_pretty(sidecar).map_err(io::Error::other)?;
    let partial = dir.join(format!("{FILE}.new"));
    fs::write(&partial, text)?;
    fs::rename(&partial, dir.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(start: f64, end: f64) -> Cut {
        Cut { start, end }
    }

    #[test]
    fn passages_that_touch_become_one_and_short_ones_are_refused() {
        let mut cuts = Cuts::default();
        assert!(cuts.remove(10.0, 20.0, 100.0));
        assert!(cuts.remove(20.0, 30.0, 100.0));
        assert!(cuts.remove(5.0, 12.0, 100.0));
        assert_eq!(cuts.list(), [cut(5.0, 30.0)]);
        assert!(!cuts.remove(50.0, 50.01, 100.0), "too short");
        assert!(!cuts.remove(6.0, 7.0, 100.0), "already out");
        assert!(cuts.remove(90.0, 400.0, 100.0));
        assert_eq!(cuts.list(), [cut(5.0, 30.0), cut(90.0, 100.0)]);
    }

    #[test]
    fn what_stays_is_the_rest_in_order() {
        let cuts = Cuts::new(vec![cut(40.0, 50.0), cut(0.0, 10.0), cut(90.0, 100.0)]);
        assert_eq!(cuts.kept(100.0), [(10.0, 40.0), (50.0, 90.0)]);
        assert!((cuts.kept_length(100.0) - 70.0).abs() < 1e-9);
        assert_eq!(Cuts::default().kept(30.0), [(0.0, 30.0)]);
        assert!(Cuts::new(vec![cut(0.0, 30.0)]).kept(30.0).is_empty());
    }

    #[test]
    fn undo_and_redo_walk_the_history_and_a_new_cut_ends_the_redo() {
        let mut cuts = Cuts::default();
        assert!(!cuts.can_undo() && !cuts.undo() && !cuts.redo());
        cuts.remove(10.0, 20.0, 100.0);
        cuts.remove(30.0, 40.0, 100.0);
        assert!(cuts.undo());
        assert_eq!(cuts.list(), [cut(10.0, 20.0)]);
        assert!(cuts.can_redo());
        assert!(cuts.redo());
        assert_eq!(cuts.list().len(), 2);
        assert!(cuts.undo() && cuts.undo());
        assert!(cuts.is_empty());
        cuts.remove(1.0, 2.0, 100.0);
        assert!(!cuts.can_redo());
    }

    #[test]
    fn a_passage_is_put_back_and_that_too_can_be_undone() {
        let mut cuts = Cuts::new(vec![cut(10.0, 20.0), cut(30.0, 40.0)]);
        assert!(cuts.restore(0));
        assert_eq!(cuts.list(), [cut(30.0, 40.0)]);
        assert!(!cuts.restore(5));
        assert!(cuts.undo());
        assert_eq!(cuts.list().len(), 2);
    }

    #[test]
    fn playback_skips_what_is_out_and_times_follow_the_cuts() {
        let cuts = Cuts::new(vec![cut(10.0, 20.0), cut(50.0, 60.0)]);
        assert_eq!(cuts.skip_to(9.9), None);
        assert_eq!(cuts.skip_to(10.0), Some(20.0));
        assert_eq!(cuts.skip_to(20.0), None);
        assert!((cuts.edited_time(5.0) - 5.0).abs() < 1e-9);
        assert!((cuts.edited_time(15.0) - 10.0).abs() < 1e-9);
        assert!((cuts.edited_time(30.0) - 20.0).abs() < 1e-9);
        assert!((cuts.edited_time(70.0) - 50.0).abs() < 1e-9);
    }

    #[test]
    fn cuts_are_told_apart_by_where_they_are() {
        let cuts = Cuts::new(vec![cut(0.0, 5.0), cut(40.0, 50.0), cut(95.0, 100.0)]);
        assert_eq!(cuts.place(0, 100.0), Place::Start);
        assert_eq!(cuts.place(1, 100.0), Place::Middle);
        assert_eq!(cuts.place(2, 100.0), Place::End);
    }

    #[test]
    fn the_sidecar_stays_beside_the_copy_and_a_missing_one_is_empty() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert_eq!(load(dir.path()), Sidecar::default());
        let mut sidecar = Sidecar {
            cuts: vec![cut(1.0, 2.5)],
            title: "Pilot".into(),
            cover: "cover.png".into(),
            ..Sidecar::default()
        };
        save(dir.path(), &sidecar).expect("save");
        assert_eq!(load(dir.path()), sidecar);
        sidecar.set_cuts(Some("Other.wav"), vec![cut(3.0, 4.0)]);
        save(dir.path(), &sidecar).expect("save");
        let read = load(dir.path());
        assert_eq!(read.cuts_of(None), [cut(1.0, 2.5)]);
        assert_eq!(read.cuts_of(Some("Other.wav")), [cut(3.0, 4.0)]);
        assert!(read.cuts_of(Some("Third.wav")).is_empty());
        fs::write(dir.path().join(FILE), "not json").expect("damage");
        assert_eq!(load(dir.path()), Sidecar::default());
    }
}
