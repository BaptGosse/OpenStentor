use openstentor_i18n::tr_noop;

use super::Routing;

#[path = "unix.rs"]
mod unix;

pub use unix::is_executable;

pub const ROUTING: Routing = Routing {
    by_openstentor: false,
    title: tr_noop!("Not available on this system"),
    explanation: tr_noop!("OpenStentor moves applications through PipeWire, which it only uses on Linux."),
    steps: &[tr_noop!("Choose the console's device in the settings of each application.")],
    settings: None,
};
