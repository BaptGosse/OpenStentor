use super::Routing;

#[path = "unix.rs"]
mod unix;

pub use unix::is_executable;

pub const ROUTING: Routing = Routing {
    by_openstentor: false,
    title: "Not available on this system",
    explanation: "OpenStentor moves applications through PipeWire, which it only uses on Linux.",
    steps: &["Choose the console's device in the settings of each application."],
    settings: None,
};
