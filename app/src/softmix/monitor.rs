//! Listens to one mix while the page shows its meters: a place at the bus of the mix, so that the
//! mix is computed and its meters move. Nothing is sent anywhere.

use std::sync::Arc;
use std::sync::mpsc::TryRecvError;
use std::time::{Duration, Instant};

use crate::lan::bus::{Bus, ChannelSet, PipeWireProvider, Subscription, mix_source};

/// How long to wait after a failure before trying again.
const RETRY: Duration = Duration::from_secs(3);

/// What listens, if anything.
#[derive(Default)]
pub struct Monitor {
    held: Option<(u16, Subscription)>,
    next_try: Option<Instant>,
}

impl Monitor {
    /// Listens to `wanted` and to nothing else; `None` stops. Call it often: it is cheap, and it
    /// opens the mix again when it ended.
    pub fn follow(&mut self, wanted: Option<u16>) {
        if let Some((id, subscription)) = &self.held {
            let alive = Some(*id) == wanted
                && loop {
                    match subscription.rx.try_recv() {
                        Ok(_) => {}
                        Err(TryRecvError::Empty) => break true,
                        Err(TryRecvError::Disconnected) => break false,
                    }
                };
            if alive {
                return;
            }
            self.held = None;
        }
        let Some(id) = wanted else {
            self.next_try = None;
            return;
        };
        if self.next_try.is_some_and(|at| Instant::now() < at) {
            return;
        }
        let bus: Arc<Bus> = Bus::new(ChannelSet(vec![mix_source(id)]), Arc::new(PipeWireProvider));
        match bus.subscribe() {
            Ok(subscription) => {
                self.held = Some((id, subscription));
                self.next_try = None;
            }
            Err(_) => self.next_try = Some(Instant::now() + RETRY),
        }
    }

    pub fn listening(&self) -> bool {
        self.held.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_listens_until_a_mix_is_asked_for_and_stopping_is_always_possible() {
        let mut monitor = Monitor::default();
        monitor.follow(None);
        assert!(!monitor.listening());
        monitor.follow(None);
        assert!(!monitor.listening());
    }
}
