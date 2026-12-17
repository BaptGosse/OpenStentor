//! Keeps, from each catalogue of `translations/`, the header and the texts that Rust makes (the ones
//! flagged `rust-format`), so that the program does not carry the thousand texts of the interface a
//! second time: those are bundled by Slint.

use std::path::PathBuf;
use std::{env, fs};

const LANGUAGES: [&str; 9] = ["fr", "de", "nl", "it", "es", "zh", "ru", "da", "qps"];
const ROOT: &str = "../../translations";
const FILE: &str = "LC_MESSAGES/openstentor-ui.po";

fn main() {
    println!("cargo::rerun-if-changed={ROOT}");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    for code in LANGUAGES {
        let path = PathBuf::from(ROOT).join(code).join(FILE);
        println!("cargo::rerun-if-changed={}", path.display());
        let text = fs::read_to_string(&path).unwrap_or_default();
        let kept: Vec<&str> = text
            .split("\n\n")
            .enumerate()
            .filter(|(i, block)| {
                *i == 0 || block.lines().any(|l| l.starts_with("#,") && l.contains("rust-format"))
            })
            .map(|(_, block)| block)
            .collect();
        fs::write(out.join(format!("{code}.po")), kept.join("\n\n")).expect("the catalogue must be written");
    }
}
