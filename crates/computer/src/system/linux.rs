use openstentor_i18n::tr_noop;

use super::Routing;

#[path = "unix.rs"]
mod unix;

pub use unix::is_executable;

pub const ROUTING: Routing = Routing {
    by_openstentor: true,
    title: tr_noop!("Applications and console channels"),
    explanation: tr_noop!("OpenStentor moves applications between the console's channels through PipeWire."),
    steps: &[],
    settings: None,
};
