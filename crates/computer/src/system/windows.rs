use std::path::Path;

use openstentor_i18n::tr_noop;

use super::Routing;

/// True for a file Windows would run.
pub fn is_executable(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .is_none_or(|e| ["exe", "com", "bat", "cmd"].iter().any(|x| e.eq_ignore_ascii_case(x)))
}

pub const ROUTING: Routing = Routing {
    by_openstentor: false,
    title: tr_noop!("Windows chooses where applications play"),
    explanation: tr_noop!(
        "Windows lets you give each application its own output and input, and remembers it, but \
                  offers no documented way for a program to make that choice for you."
    ),
    steps: &[
        tr_noop!("Open the volume mixer of the Windows settings."),
        tr_noop!("Start the application and let it play something, so that it appears in the list."),
        tr_noop!("Choose the console's device as its output, for example the Chat device for a call."),
    ],
    settings: Some("ms-settings:apps-volume"),
};
