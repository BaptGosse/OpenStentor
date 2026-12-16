//! A desktop that mounts the console's SD card by itself, for the code that has to unmount it.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use super::SimulatedVolume;
use crate::place::Thing;
use crate::sdcard::{CARD_LABEL, Candidate, Disks};
use crate::transfer::Error;
use crate::transfer::plugs::{Identity, Mounted, Plugs};

const DEVICE: &str = "/dev/simulated1";

#[derive(Debug, Default)]
struct Desk {
    /// Looks at the disks before the desktop mounts a card that was just lent; `None` when it
    /// never does.
    automount_after: Option<usize>,
    looks: usize,
    mounted_once: bool,
    writable: bool,
    busy: bool,
    unmounts: usize,
    read_only_mounts: usize,
}

/// The card reader of a simulated console, seen from a computer. It is there while the console
/// lends its card; clones are the same reader.
#[derive(Clone, Debug)]
pub struct SimulatedReader {
    card: SimulatedVolume,
    desk: Arc<Mutex<Desk>>,
}

impl SimulatedReader {
    /// A desktop that leaves the card alone.
    pub fn new(card: SimulatedVolume) -> Self {
        SimulatedReader { card, desk: Arc::default() }
    }

    /// The desktop mounts the card for writing at the look at the disks number `looks`, 0 being the
    /// first one after the console lends it.
    pub fn automount_after(self, looks: usize) -> Self {
        self.desk().automount_after = Some(looks);
        self
    }

    fn desk(&self) -> MutexGuard<'_, Desk> {
        self.desk.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Another program starts or stops using the card: it cannot be unmounted meanwhile.
    pub fn set_busy(&self, busy: bool) {
        self.desk().busy = busy;
    }

    /// True while the card is mounted in a way that allows writing.
    pub fn is_writable(&self) -> bool {
        self.card.is_mounted() && self.desk().writable
    }

    pub fn unmounts(&self) -> usize {
        self.desk().unmounts
    }

    pub fn read_only_mounts(&self) -> usize {
        self.desk().read_only_mounts
    }
}

/// Nothing tells where a simulated reader is plugged in.
impl Plugs for SimulatedReader {
    fn present() -> Vec<Identity> {
        Vec::new()
    }

    fn thing(_: &str, _: &[Identity]) -> Thing {
        Thing::default()
    }

    fn mounted(_: &Path) -> Result<Mounted, Error> {
        Ok(Mounted::default())
    }
}

impl Disks for SimulatedReader {
    fn candidates(&mut self) -> Result<Vec<Candidate>, Error> {
        let mut desk = self.desk();
        if !self.card.is_exposed() {
            desk.looks = 0;
            desk.mounted_once = false;
            return Ok(Vec::new());
        }
        if !desk.mounted_once && desk.automount_after.is_some_and(|after| desk.looks >= after) {
            desk.mounted_once = true;
            if !self.card.is_mounted() {
                desk.writable = true;
                self.card.state().mounted = true;
            }
        }
        desk.looks += 1;
        Ok(vec![Candidate {
            device: DEVICE.into(),
            label: CARD_LABEL.into(),
            mountpoint: self.card.is_mounted().then(|| self.card.root().to_path_buf()),
        }])
    }

    fn reader_present(&mut self) -> Result<bool, Error> {
        Ok(self.card.is_exposed())
    }

    fn mounted_for_writing(&mut self, _: &str) -> bool {
        self.is_writable()
    }

    fn sync(&mut self, _: &Path) {}

    fn mount_read_only(&mut self, _: &str) -> Result<(), Error> {
        if self.card.is_mounted() {
            return Err(Error::Command("the device is already mounted".into()));
        }
        let mut desk = self.desk();
        desk.writable = false;
        desk.read_only_mounts += 1;
        self.card.state().mounted = true;
        Ok(())
    }

    fn unmount(&mut self, _: &str) -> Result<(), Error> {
        let mut desk = self.desk();
        if desk.busy {
            return Err(Error::Command("target is busy".into()));
        }
        desk.unmounts += 1;
        self.card.state().mounted = false;
        Ok(())
    }
}
