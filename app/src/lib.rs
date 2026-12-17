//! OpenStentor desktop application: console view model, connection worker, show files,
//! user interface bridge and command line.

pub use openstentor_ui::*;
pub use window::AppWindow;

pub mod api;
pub mod backend;
pub mod background;
pub mod backups;
pub mod board;
pub mod bridge;
pub mod capture;
pub mod channel_names;
pub mod chord;
pub mod cli;
pub mod computer;
pub mod connection;
pub mod consoles;
pub mod copies;
pub mod desk;
pub mod desktop;
pub mod dialogs;
pub mod fader_layouts;
pub mod fleet;
pub mod gui;
mod held;
pub mod kept;
pub mod language;
pub mod library;
pub mod local;
pub mod meters;
pub mod mix_profiles;
pub mod notices;
pub mod pad_save;
pub mod pages;
pub mod paths;
pub mod platform;
pub mod portable;
pub mod prefs;
pub mod shortcuts;
pub mod shows;
pub mod soundboard;
pub mod theme;
pub mod transfers;
pub mod update;
pub mod view;
pub mod window;
pub mod worker;
