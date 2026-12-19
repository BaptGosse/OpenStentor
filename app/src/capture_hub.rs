//! One stream of the console's sound shared by every reader, for the systems where the sound is
//! read through the sound system and not by a program of its own (Windows and macOS).
//!
//! The first reader of a device opens its stream and the last one closes it. Each reader gets the
//! same interleaved 32-bit float samples, as bytes, that `pw-record` would write.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::capture::{AudioSource, Feed};

const QUEUE: usize = 256;

/// Interleaved samples as little-endian 32-bit float bytes.
pub fn bytes_of(samples: &[f32]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_le_bytes()).collect()
}

/// Where the stream of a device delivers its sound, and to whom.
#[derive(Default)]
pub struct Fanout {
    subs: Mutex<Vec<(u64, SyncSender<Vec<u8>>)>>,
    next: AtomicU64,
    ended: AtomicBool,
}

impl Fanout {
    fn lock(&self) -> MutexGuard<'_, Vec<(u64, SyncSender<Vec<u8>>)>> {
        self.subs.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Gives samples to every reader; a reader that is behind loses them rather than slowing the others.
    pub fn push(&self, samples: &[f32]) {
        if samples.is_empty() {
            return;
        }
        let bytes = bytes_of(samples);
        self.lock()
            .retain(|(_, tx)| !matches!(tx.try_send(bytes.clone()), Err(TrySendError::Disconnected(_))));
    }

    /// The stream is gone: every reader ends.
    pub fn end(&self) {
        self.ended.store(true, Ordering::SeqCst);
        self.lock().clear();
    }

    pub fn ended(&self) -> bool {
        self.ended.load(Ordering::SeqCst)
    }

    pub fn readers(&self) -> usize {
        self.lock().len()
    }

    fn join(&self) -> (u64, Receiver<Vec<u8>>) {
        let (tx, rx) = mpsc::sync_channel(QUEUE);
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        self.lock().push((id, tx));
        (id, rx)
    }

    fn leave(&self, id: u64) {
        self.lock().retain(|(i, _)| *i != id);
    }
}

/// Opens the stream of a device. Dropping what it returns closes the stream.
pub trait Opener: Send + Sync {
    fn open(&self, device: &str, fanout: Arc<Fanout>) -> Result<Box<dyn Send>, String>;
}

struct Entry {
    fanout: Arc<Fanout>,
    _stream: Box<dyn Send>,
}

/// The streams that are open, one for each device.
pub struct Hub {
    opener: Arc<dyn Opener>,
    open: Mutex<HashMap<String, Entry>>,
}

impl Hub {
    pub fn new(opener: Arc<dyn Opener>) -> Arc<Hub> {
        Arc::new(Hub { opener, open: Mutex::new(HashMap::new()) })
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Entry>> {
        self.open.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Takes a place at the stream of `device`, opening it when nobody reads it.
    pub fn read(self: &Arc<Hub>, device: &str) -> Result<Reader, String> {
        let mut open = self.lock();
        if open.get(device).is_some_and(|e| e.fanout.ended()) {
            open.remove(device);
        }
        if !open.contains_key(device) {
            let fanout = Arc::new(Fanout::default());
            let stream = self.opener.open(device, fanout.clone())?;
            open.insert(device.to_string(), Entry { fanout, _stream: stream });
        }
        let fanout = open.get(device).map(|e| e.fanout.clone()).ok_or_else(|| "stream lost".to_string())?;
        let (id, rx) = fanout.join();
        Ok(Reader { rx, id, fanout, device: device.to_string(), hub: self.clone() })
    }

    fn release(&self, device: &str, fanout: &Arc<Fanout>, id: u64) {
        let mut open = self.lock();
        fanout.leave(id);
        if open.get(device).is_some_and(|e| Arc::ptr_eq(&e.fanout, fanout) && fanout.readers() == 0) {
            open.remove(device);
        }
    }

    /// Streams that are open.
    pub fn streams(&self) -> usize {
        self.lock().len()
    }
}

/// A place at a stream; leaving is dropping it.
pub struct Reader {
    rx: Receiver<Vec<u8>>,
    id: u64,
    fanout: Arc<Fanout>,
    device: String,
    hub: Arc<Hub>,
}

impl AudioSource for Reader {
    fn next(&mut self, wait: Duration) -> Feed {
        match self.rx.recv_timeout(wait) {
            Ok(data) => Feed::Data(data),
            Err(RecvTimeoutError::Timeout) => Feed::Idle,
            Err(RecvTimeoutError::Disconnected) => Feed::End,
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.hub.release(&self.device, &self.fanout, self.id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    struct Closing(Arc<AtomicUsize>);

    impl Drop for Closing {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[derive(Default)]
    struct Fake {
        opened: Arc<AtomicUsize>,
        closed: Arc<AtomicUsize>,
        last: Mutex<Option<Arc<Fanout>>>,
    }

    impl Opener for Arc<Fake> {
        fn open(&self, _device: &str, fanout: Arc<Fanout>) -> Result<Box<dyn Send>, String> {
            self.opened.fetch_add(1, Ordering::SeqCst);
            *self.last.lock().unwrap_or_else(|e| e.into_inner()) = Some(fanout);
            Ok(Box::new(Closing(self.closed.clone())))
        }
    }

    fn fanout(fake: &Fake) -> Arc<Fanout> {
        fake.last.lock().unwrap_or_else(|e| e.into_inner()).clone().expect("opened")
    }

    #[test]
    fn samples_become_little_endian_float_bytes() {
        let bytes = bytes_of(&[1.0, -0.5]);
        assert_eq!(bytes.len(), 8);
        assert_eq!(f32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]), -0.5);
    }

    #[test]
    fn the_stream_opens_for_the_first_reader_and_closes_for_the_last() {
        let fake = Arc::new(Fake::default());
        let hub = Hub::new(Arc::new(fake.clone()));
        let a = hub.read("console").expect("first");
        let b = hub.read("console").expect("second");
        assert_eq!(fake.opened.load(Ordering::SeqCst), 1);
        assert_eq!(fanout(&fake).readers(), 2);
        drop(a);
        assert_eq!(fake.closed.load(Ordering::SeqCst), 0);
        drop(b);
        assert_eq!(fake.closed.load(Ordering::SeqCst), 1);
        assert_eq!(hub.streams(), 0);
        let again = hub.read("console").expect("again");
        assert_eq!(fake.opened.load(Ordering::SeqCst), 2);
        drop(again);
    }

    #[test]
    fn every_reader_gets_the_same_sound() {
        let fake = Arc::new(Fake::default());
        let hub = Hub::new(Arc::new(fake.clone()));
        let mut a = hub.read("console").expect("first");
        let mut b = hub.read("console").expect("second");
        fanout(&fake).push(&[0.25, -0.25]);
        for reader in [&mut a, &mut b] {
            let Feed::Data(bytes) = reader.next(Duration::from_secs(1)) else { panic!("data") };
            assert_eq!(bytes, bytes_of(&[0.25, -0.25]));
        }
        assert!(matches!(a.next(Duration::ZERO), Feed::Idle));
    }

    #[test]
    fn a_lost_stream_ends_its_readers_and_is_opened_again_for_the_next() {
        let fake = Arc::new(Fake::default());
        let hub = Hub::new(Arc::new(fake.clone()));
        let mut a = hub.read("console").expect("first");
        fanout(&fake).end();
        assert!(matches!(a.next(Duration::ZERO), Feed::End));
        let b = hub.read("console").expect("again");
        assert_eq!(fake.opened.load(Ordering::SeqCst), 2);
        drop(a);
        assert_eq!(hub.streams(), 1);
        drop(b);
        assert_eq!(hub.streams(), 0);
    }

    #[test]
    fn each_device_has_its_own_stream() {
        let fake = Arc::new(Fake::default());
        let hub = Hub::new(Arc::new(fake.clone()));
        let _a = hub.read("one").expect("one");
        let _b = hub.read("two").expect("two");
        assert_eq!(hub.streams(), 2);
    }
}
