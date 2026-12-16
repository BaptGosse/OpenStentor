use std::path::PathBuf;

use crate::gui;

pub const USAGE: &str = "\
OpenCaster: unofficial companion for RØDECaster Pro II consoles

Usage:
  opencaster [--demo]                        Open the application
  opencaster save-show [--demo] [--include-credentials] [--output DIR]
                                             Save the current show to a file
  opencaster info [--demo]                   Show the console and freeze protection status
  opencaster watch [--demo]                  Print every change sent by the console
  opencaster recordings [--demo]             List the storage, the recorder state and the recordings
  opencaster set [--demo] PATH NAME VALUE    Change one property (PATH like 0,10), for development
  opencaster --help | --version

Options:
  --demo                 Use a simulated console instead of a real one
  --include-credentials  Keep Wi-Fi, network and account credentials in the saved show
  --output DIR           Folder for saved shows (default: the application data folder)
";

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Gui(gui::Options),
    SaveShow { demo: bool, include_sensitive: bool, output: Option<PathBuf> },
    Info { demo: bool },
    Watch { demo: bool },
    Realign { demo: bool },
    Pads { demo: bool },
    Recordings { demo: bool },
    Set { demo: bool, path: Vec<usize>, name: String, value: String },
    Help,
    Version,
}

pub fn parse<S: AsRef<str>>(args: &[S]) -> Result<Action, String> {
    let mut args = args.iter().map(AsRef::as_ref).peekable();
    let command = match args.peek() {
        Some(&c) if !c.starts_with('-') => {
            args.next();
            c
        }
        _ => "",
    };
    let mut demo = false;
    let mut include_sensitive = false;
    let mut output = None;
    let mut screenshot = None;
    let mut page = 0;
    let mut positional: Vec<String> = Vec::new();
    while let Some(arg) = args.next() {
        match arg {
            "-h" | "--help" => return Ok(Action::Help),
            "-V" | "--version" => return Ok(Action::Version),
            "--demo" => demo = true,
            "--include-credentials" if command == "save-show" => include_sensitive = true,
            "--output" if command == "save-show" => {
                output = Some(PathBuf::from(args.next().ok_or("--output needs a folder")?));
            }
            "--screenshot" if command.is_empty() => {
                screenshot = Some(PathBuf::from(args.next().ok_or("--screenshot needs a file")?));
            }
            "--page" if command.is_empty() => {
                page = match args.next() {
                    Some("console") => 0,
                    Some("shows") => 1,
                    Some("about") => 2,
                    Some("channels") => 3,
                    Some("pads") => 4,
                    Some("mixes") => 5,
                    Some("settings") => 6,
                    Some("recordings") => 7,
                    _ => {
                        return Err(
                            "--page expects console, channels, pads, mixes, recordings, shows, settings or about"
                                .into(),
                        );
                    }
                };
            }
            other if command == "set" && !other.starts_with("--") => positional.push(other.to_string()),
            other => return Err(format!("unexpected argument: {other}")),
        }
    }
    match command {
        "" => Ok(Action::Gui(gui::Options { demo, page, screenshot })),
        "save-show" => Ok(Action::SaveShow { demo, include_sensitive, output }),
        "info" => Ok(Action::Info { demo }),
        "watch" => Ok(Action::Watch { demo }),
        "realign" => Ok(Action::Realign { demo }),
        "pads" => Ok(Action::Pads { demo }),
        "recordings" => Ok(Action::Recordings { demo }),
        "set" => match <[String; 3]>::try_from(positional) {
            Ok([path, name, value]) => {
                let path = path
                    .split(',')
                    .filter(|p| !p.is_empty())
                    .map(|p| p.trim().parse::<usize>().map_err(|_| format!("bad path element: {p}")))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Action::Set { demo, path, name, value })
            }
            Err(_) => Err("set expects PATH NAME VALUE".into()),
        },
        other => Err(format!("unknown command: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands() {
        assert_eq!(parse::<&str>(&[]), Ok(Action::Gui(gui::Options::default())));
        assert_eq!(
            parse(&["--demo", "--page", "shows"]),
            Ok(Action::Gui(gui::Options { demo: true, page: 1, screenshot: None }))
        );
        assert_eq!(
            parse(&["save-show", "--include-credentials", "--output", "/tmp/x"]),
            Ok(Action::SaveShow { demo: false, include_sensitive: true, output: Some("/tmp/x".into()) })
        );
        assert_eq!(parse(&["info", "--demo"]), Ok(Action::Info { demo: true }));
        assert_eq!(parse(&["recordings", "--demo"]), Ok(Action::Recordings { demo: true }));
        assert_eq!(parse(&["recordings"]), Ok(Action::Recordings { demo: false }));
        assert_eq!(
            parse(&["--page", "recordings"]),
            Ok(Action::Gui(gui::Options { demo: false, page: 7, screenshot: None }))
        );
        assert_eq!(parse(&["--help"]), Ok(Action::Help));
        assert_eq!(parse(&["save-show", "-V"]), Ok(Action::Version));
    }

    #[test]
    fn mistakes() {
        assert!(parse(&["export"]).is_err());
        assert!(parse(&["--include-credentials"]).is_err());
        assert!(parse(&["save-show", "--output"]).is_err());
        assert!(parse(&["--page", "nowhere"]).is_err());
        assert!(parse(&["recordings", "--output", "x"]).is_err());
    }
}
