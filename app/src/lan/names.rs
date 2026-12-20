//! The names of other computers, looked for without ever holding the interface.

use std::collections::{HashMap, HashSet};
use std::net::{SocketAddr, ToSocketAddrs};
use std::sync::mpsc;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

/// How long a name is waited for on the thread of the interface; a slower answer is kept for the
/// next time.
const RESOLVE_WAIT: Duration = Duration::from_millis(1500);
const KEEP_NAMES: Duration = Duration::from_secs(5 * 60);
const MOST_NAMES: usize = 64;

/// A name and the port to reach there, unless the text ends with one.
type Key = (String, Option<u16>);

/// What is known of the names typed as a destination.
#[derive(Default)]
struct Names {
    found: HashMap<Key, (Instant, Vec<SocketAddr>)>,
    /// A search is under way for these.
    sought: HashSet<Key>,
    /// The last search of these found nothing in time.
    missed: HashSet<Key>,
}

impl Names {
    fn known(&self, key: &Key) -> Option<Vec<SocketAddr>> {
        self.found.get(key).filter(|(when, _)| when.elapsed() < KEEP_NAMES).map(|(_, found)| found.clone())
    }

    fn remember(&mut self, key: Key, found: Vec<SocketAddr>) {
        self.missed.remove(&key);
        if self.found.len() >= MOST_NAMES {
            self.found.retain(|_, (when, _)| when.elapsed() < KEEP_NAMES);
        }
        if self.found.len() < MOST_NAMES {
            self.found.insert(key, (Instant::now(), found));
        }
    }

    fn miss(&mut self, key: Key) {
        if self.known(&key).is_none() {
            if self.missed.len() >= MOST_NAMES {
                self.missed.clear();
            }
            self.missed.insert(key);
        }
    }
}

fn names() -> &'static Mutex<Names> {
    static NAMES: OnceLock<Mutex<Names>> = OnceLock::new();
    NAMES.get_or_init(Mutex::default)
}

fn locked(names: &Mutex<Names>) -> MutexGuard<'_, Names> {
    names.lock().unwrap_or_else(|e| e.into_inner())
}

/// The addresses of a name or of `name:port`. The names already found are kept for a few minutes,
/// and the lookup runs on a thread of its own that is waited for a moment only: a name server that
/// does not answer cannot freeze the interface.
pub fn find(text: &str, port: Option<u16>) -> Vec<SocketAddr> {
    search(names(), (text.to_string(), port), RESOLVE_WAIT, |(name, port)| {
        if let Ok(found) = name.to_socket_addrs() {
            return found.collect();
        }
        let found = port.and_then(|port| (name.as_str(), port).to_socket_addrs().ok());
        found.map(Iterator::collect).unwrap_or_default()
    })
}

#[cfg(test)]
pub fn remember(text: &str, port: Option<u16>, address: SocketAddr) {
    locked(names()).remember((text.to_string(), port), vec![address]);
}

/// A refused output is tried again every few seconds: a name that was not found is looked for again
/// without being waited for, and its answer serves the next try.
fn search(
    names: &'static Mutex<Names>,
    key: Key,
    wait: Duration,
    look_up: impl FnOnce(&Key) -> Vec<SocketAddr> + Send + 'static,
) -> Vec<SocketAddr> {
    let wait = {
        let mut names = locked(names);
        if let Some(found) = names.known(&key) {
            return found;
        }
        if !names.sought.insert(key.clone()) {
            return Vec::new();
        }
        if names.missed.contains(&key) { Duration::ZERO } else { wait }
    };
    let (tx, rx) = mpsc::channel();
    let asked = key.clone();
    thread::spawn(move || {
        let found = look_up(&asked);
        {
            let mut names = locked(names);
            names.sought.remove(&asked);
            if !found.is_empty() {
                names.remember(asked, found.clone());
            }
        }
        let _ = tx.send(found);
    });
    let found = rx.recv_timeout(wait).unwrap_or_default();
    if found.is_empty() {
        locked(names).miss(key);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_is_not_found_is_waited_for_only_once() {
        let names: &'static Mutex<Names> = Box::leak(Box::default());
        let key: Key = ("studio".into(), Some(6980));
        let there: SocketAddr = "192.168.1.30:6980".parse().expect("address");
        let long = Duration::from_secs(30);
        let ask = |wait: Duration| {
            let (answer, answered) = mpsc::channel();
            let began = Instant::now();
            let found = search(names, key.clone(), wait, move |_| answered.recv().unwrap_or_default());
            assert!(began.elapsed() < long / 2, "the interface was held");
            (answer, found)
        };
        let over = || {
            let began = Instant::now();
            while !locked(names).sought.is_empty() {
                assert!(began.elapsed() < long, "the search never ends");
                thread::sleep(Duration::from_millis(2));
            }
        };
        let (first, found) = ask(Duration::from_millis(20));
        assert!(found.is_empty(), "the name server is slow");
        assert!(ask(long).1.is_empty(), "one search at a time");
        first.send(Vec::new()).expect("a search");
        over();
        let (second, found) = ask(long);
        assert!(found.is_empty(), "it is looked for again, without waiting");
        second.send(vec![there]).expect("a search");
        over();
        assert_eq!(ask(long).1, [there], "what came meanwhile serves the next try");
    }

    #[test]
    fn a_port_is_needed_in_the_text_or_beside_it() {
        let at = |text: &str, port| find(text, port).first().map(ToString::to_string);
        assert_eq!(at("127.0.0.1:9000", None).as_deref(), Some("127.0.0.1:9000"));
        assert_eq!(at("127.0.0.1:9000", Some(1)).as_deref(), Some("127.0.0.1:9000"));
        assert_eq!(at("127.0.0.1", Some(6980)).as_deref(), Some("127.0.0.1:6980"));
        assert_eq!(at("127.0.0.1", None), None);
    }
}
