//! Lists, from the `.slint` files, everything a console puts in a window: the properties to carry
//! from one window to another and the callbacks to make again. A property or a callback added to a
//! page is in the list without anybody thinking of it.
//!
//! It also gives the Windows executables their icon and version details.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};

const UI: &str = "../crates/ui/ui";

/// Globals that belong to the window or to the application, whatever the console.
const COMMON: &[&str] = &[
    "Theme",
    "Hardware",
    "SoundColours",
    "Pages",
    "Consoles",
    "UnderTest",
    "Keyboard",
    "GoxlrUtility",
    "GoxlrDrawing",
    "MixerPage",
    "GoxlrPlan",
];

/// Parts of the other globals that belong to the window.
const COMMON_PARTS: &[(&str, &[&str])] = &[
    (
        "Ui",
        &[
            "advanced",
            "advanced-changed",
            "page",
            "compact",
            "wide",
            "demo-notice",
            "toast-text",
            "toast-action",
            "toast-kind",
            "toast-serial",
            "toast-open",
            "level-text",
            "level-number",
            "level-db",
            "parse-level",
        ],
    ),
    // Read aloud and copied when it changes: it is asked again instead of being carried.
    ("Connection", &["report"]),
    ("AppWindow", &["page", "version", "kernel-parameter", "kernel-command"]),
];

/// The settings of the application are the same in every window; only these parts of their page
/// come from a console.
const PREFERENCES: (&str, &[&str]) = (
    "PrefsPage",
    &[
        "protection-state",
        "protection-ok",
        "protection-command",
        "protection-parameter",
        "report",
        "report-loading",
    ],
);

#[derive(Default)]
struct Members {
    properties: Vec<String>,
    /// Name and number of arguments.
    callbacks: Vec<(String, usize)>,
}

/// The text without its comments nor what its strings hold, so that only code is left.
fn code_only(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            '"' => {
                while let Some(inside) = rest.next() {
                    match inside {
                        '\\' => {
                            rest.next();
                        }
                        '"' => break,
                        _ => {}
                    }
                }
                out.push_str("\"\"");
            }
            '/' if rest.peek() == Some(&'/') => while rest.next_if(|c| *c != '\n').is_some() {},
            '/' if rest.peek() == Some(&'*') => {
                let mut last = ' ';
                for inside in rest.by_ref().skip(1) {
                    if last == '*' && inside == '/' {
                        break;
                    }
                    last = inside;
                }
            }
            c => out.push(c),
        }
    }
    out
}

/// The text between the brace that opens at `open` and the one that closes it.
fn block(text: &str, open: usize) -> &str {
    let mut depth = 0usize;
    for (i, c) in text[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &text[open + 1..open + i];
                }
            }
            _ => {}
        }
    }
    panic!("a block of a .slint file does not end");
}

/// The statements directly inside a block, without what they contain.
fn statements(body: &str) -> Vec<String> {
    let (mut out, mut current, mut depth) = (Vec::new(), String::new(), 0usize);
    for c in body.chars() {
        match c {
            '{' => {
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    out.push(std::mem::take(&mut current));
                }
            }
            ';' if depth == 0 => out.push(std::mem::take(&mut current)),
            c if depth == 0 => current.push(c),
            _ => {}
        }
    }
    out.iter().map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ")).collect()
}

/// What follows the angle brackets that open at the start of `text`.
fn after_type(text: &str) -> &str {
    let mut depth = 0usize;
    for (i, c) in text.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    return &text[i + 1..];
                }
            }
            _ => {}
        }
    }
    text
}

fn identifier(text: &str) -> String {
    text.trim_start().chars().take_while(|c| c.is_alphanumeric() || matches!(c, '-' | '_')).collect()
}

fn arguments(text: &str) -> usize {
    let Some(inside) = text.split_once('(').map(|(_, rest)| rest) else { return 0 };
    let (mut depth, mut count, mut any) = (0usize, 0usize, false);
    for c in inside.chars() {
        match c {
            ')' if depth == 0 => break,
            '(' | '[' | '<' | '{' => depth += 1,
            ')' | ']' | '>' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => count += 1,
            c if !c.is_whitespace() => any = true,
            _ => {}
        }
    }
    if any { count + 1 } else { 0 }
}

fn members(body: &str) -> Members {
    let mut out = Members::default();
    for statement in statements(body) {
        let property = statement
            .strip_prefix("in-out property")
            .or_else(|| statement.strip_prefix("in property"))
            .map(|rest| after_type(rest.trim_start()));
        if let Some(rest) = property {
            out.properties.push(identifier(rest));
        }
        let callback =
            statement.strip_prefix("pure callback ").or_else(|| statement.strip_prefix("callback "));
        if let Some(rest) = callback {
            let name = identifier(rest);
            let declared = rest.trim_start().strip_prefix(name.as_str()).unwrap_or_default();
            out.callbacks.push((name, arguments(declared)));
        }
        let hidden = statement.starts_with("property") || statement.starts_with("private property");
        assert!(
            !hidden || !body.contains("public function"),
            "a global keeps \"{statement}\" for itself: a console could leave it behind in the window. \
             Make it in-out."
        );
    }
    out
}

fn slint_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> =
        fs::read_dir(dir).expect("the interface folder").flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            slint_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "slint") {
            out.push(path);
        }
    }
}

/// Names `app.slint` exports, the only ones the application can reach.
fn exported(app: &str) -> Vec<String> {
    app.match_indices("export {")
        .flat_map(|(i, _)| block(app, i + "export ".len()).split(',').map(|n| n.trim().to_string()))
        .filter(|n| !n.is_empty())
        .collect()
}

fn keep(name: &str, found: Members) -> Members {
    let left_out = COMMON_PARTS.iter().find(|(n, _)| *n == name).map_or(&[][..], |(_, parts)| *parts);
    for part in left_out {
        let known = found.properties.iter().chain(found.callbacks.iter().map(|(n, _)| n)).any(|n| n == part);
        assert!(known, "{name} has no \"{part}\" any more: correct the list in app/build.rs");
    }
    let mut kept = Members::default();
    if name == PREFERENCES.0 {
        kept.properties =
            found.properties.into_iter().filter(|p| PREFERENCES.1.contains(&p.as_str())).collect();
        assert_eq!(kept.properties.len(), PREFERENCES.1.len(), "correct PREFERENCES in app/build.rs");
        return kept;
    }
    kept.properties = found.properties.into_iter().filter(|p| !left_out.contains(&p.as_str())).collect();
    kept.callbacks = found.callbacks.into_iter().filter(|(n, _)| !left_out.contains(&n.as_str())).collect();
    kept
}

#[cfg(windows)]
fn describe_executables() {
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    winresource::WindowsResource::new()
        .set_icon("../assets/icons/openstentor.ico")
        .set("ProductName", "OpenStentor")
        .set("FileDescription", "OpenStentor")
        .set("LegalCopyright", "OpenStentor contributors, MPL-2.0")
        .compile()
        .expect("the Windows resources must compile");
}

/// The window system of Windows builds the whole interface on the main thread, whose stack is 1 MiB by
/// default: the program ended with a stack overflow before showing anything.
fn enlarge_stack() {
    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows")
        && env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "msvc")
    {
        println!("cargo::rustc-link-arg-bins=/STACK:16777216");
    }
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    enlarge_stack();
    println!("cargo::rerun-if-changed=../assets/icons/openstentor.ico");
    #[cfg(windows)]
    describe_executables();
    println!("cargo::rerun-if-changed={UI}");
    let mut files = Vec::new();
    slint_files(Path::new(UI), &mut files);
    let app = code_only(&fs::read_to_string(Path::new(UI).join("app.slint")).expect("app.slint"));
    let names = exported(&app);

    let mut found: BTreeMap<String, Members> = BTreeMap::new();
    for file in &files {
        let text = code_only(&fs::read_to_string(file).expect("a .slint file"));
        for (i, declaration) in text.match_indices("export global ") {
            let name = identifier(&text[i + declaration.len()..]);
            if COMMON.contains(&name.as_str()) {
                continue;
            }
            let open = i + text[i..].find('{').expect("a global has a body");
            if !names.contains(&name) {
                assert!(
                    members(block(&text, open)).properties.is_empty(),
                    "the global {name} remembers something and app.slint does not export it: a console could \
                     leave it behind in the window. Export it."
                );
                continue;
            }
            found.insert(name.clone(), keep(&name, members(block(&text, open))));
        }
    }
    let window = app.find("export component AppWindow").expect("the window");
    let open = window + app[window..].find('{').expect("the window has a body");
    let root: String = {
        let body = block(&app, open);
        let first_child = body.find("HorizontalLayout").unwrap_or(body.len());
        body[..first_child]
            .lines()
            .filter(|l| !l.trim_start().starts_with("property"))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let mut code = String::from(
        "/// Takes what the console of this window put in it. Each step puts a part back, in this\n\
         /// window or in another.\n\
         pub(crate) fn take(ui: &Component) -> Vec<Step> {\n    let mut steps: Vec<Step> = Vec::new();\n",
    );
    let mut silence = String::from(
        "/// Makes every callback of the window do nothing, until the pages of a console are connected.\n\
         pub(crate) fn silence(ui: &Component) {\n",
    );
    let all = found.into_iter().map(|(n, m)| (format!("ui.global::<openstentor_ui::{n}>()"), m));
    for (target, members) in all.chain([("ui".to_string(), keep("AppWindow", members(&root)))]) {
        let rust = |name: &str| name.replace('-', "_");
        if !members.properties.is_empty() {
            let gets: String =
                members.properties.iter().map(|p| format!("page.get_{}(), ", rust(p))).collect();
            let sets: String = members
                .properties
                .iter()
                .enumerate()
                .map(|(i, p)| format!("            page.set_{}(v.{i}.clone());\n", rust(p)))
                .collect();
            let _ = write!(
                code,
                "    {{\n        let page = {target};\n        let v = ({gets});\n        \
                 steps.push(Box::new(move |ui: &Component| {{\n            let page = {target};\n{sets}        }}));\n    }}\n"
            );
        }
        if !members.callbacks.is_empty() {
            let _ = write!(silence, "    {{\n        let page = {target};\n");
            for (name, count) in &members.callbacks {
                let arguments = vec!["_"; *count].join(", ");
                let _ =
                    writeln!(silence, "        page.on_{}(|{arguments}| Default::default());", rust(name));
            }
            silence.push_str("    }\n");
        }
    }
    code.push_str("    steps\n}\n\n");
    silence.push_str("}\n");
    code.push_str(&silence);
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    fs::write(out.join("content.rs"), code).expect("the list must be written");
}
