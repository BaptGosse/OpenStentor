//! Every integration test of the application in one program: one link of the interface.

mod process_lock {
    use std::sync::Mutex;

    /// The language is one for the whole program: the tests that change it wait for each other.
    pub static LANGUAGE: Mutex<()> = Mutex::new(());
}

mod shows_common;

mod api;
mod app_settings_page;
mod arrange_page;
mod broadcast_page;
mod channels_page;
mod computer_page;
mod connection;
mod console_page;
mod demo_folders;
mod design_parts;
mod duo;
mod goxlr_page;
mod guide_page;
mod language;
mod library_board;
mod meters;
mod mixers;
mod mixes_page;
mod names_shown;
mod pad_computer_page;
mod pad_record_page;
mod pads_page;
mod pads_presentation;
mod recordings_copy;
mod recordings_detail;
mod recordings_page;
mod restore_page;
mod settings_page;
mod shows_page;
mod streaming;
mod theme;
mod transfer_page;
mod trim_page;
mod two_consoles;
mod two_windows;
mod ui;
mod ui_tree;
mod virtual_channels_page;
