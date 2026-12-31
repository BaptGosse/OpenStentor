//! One line for each sound of an application, for the applications the user wants taken apart.

use std::collections::HashSet;

use openstentor_i18n::tr;

use crate::apps::{Application, Overview, Stream};

/// Between the key of an application and the serial of one of its sounds.
const MARK: char = '\u{1f}';

/// The key of the application a line belongs to.
pub fn owner(key: &str) -> &str {
    key.split(MARK).next().unwrap_or(key)
}

/// Whether a line stands for one sound and not for a whole application.
pub fn is_sound(key: &str) -> bool {
    key.contains(MARK)
}

/// What a line stands for: an application, with one of its sounds only when the line is about it.
pub fn find(overview: &Overview, key: &str) -> Option<Application> {
    let app = overview.application(owner(key))?;
    if is_sound(key) { each(app).into_iter().find(|line| line.key == key) } else { Some(app.clone()) }
}

/// The lines of an application: one for all its sounds, or one for each when it is `apart`.
pub fn lines(app: &Application, apart: &HashSet<String>) -> Vec<Application> {
    if app.playback.len() > 1 && apart.contains(&app.key) { each(app) } else { vec![app.clone()] }
}

fn each(app: &Application) -> Vec<Application> {
    let line = |(i, sound): (usize, &Stream)| Application {
        key: format!("{}{MARK}{}", app.key, sound.serial),
        display_name: name(app, i, sound),
        playback: vec![sound.clone()],
        capture: Vec::new(),
        ..app.clone()
    };
    app.playback.iter().enumerate().map(line).collect()
}

/// "Zen: Some video" when the title tells the sound from the others, else "Zen, sound 2".
fn name(app: &Application, index: usize, sound: &Stream) -> String {
    let title = |s: &Stream| s.media_name.as_deref().unwrap_or_default().trim().to_owned();
    let mine = title(sound);
    let alone = app.playback.iter().filter(|s| title(s) == mine).count() == 1;
    if alone && !mine.is_empty() && mine != app.display_name {
        format!("{}: {mine}", app.display_name)
    } else {
        tr!("{app}, sound {n}", app = app.display_name, n = index + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::Graph;

    fn overview() -> Overview {
        Overview::from_graph(
            &Graph::from_dump(include_str!("../tests/fixtures/dynamic.json")).expect("graph"),
        )
    }

    fn several(overview: &Overview) -> &Application {
        overview.applications.iter().find(|a| a.playback.len() > 1).expect("an application with two sounds")
    }

    #[test]
    fn an_application_is_one_line_until_it_is_taken_apart() {
        let overview = overview();
        let app = several(&overview);
        assert_eq!(lines(app, &HashSet::new()), std::slice::from_ref(app));
        let apart = lines(app, &HashSet::from([app.key.clone()]));
        assert_eq!(apart.len(), app.playback.len());
        let names: HashSet<&str> = apart.iter().map(|line| line.display_name.as_str()).collect();
        assert_eq!(names.len(), apart.len(), "each line has a name of its own: {names:?}");
        for (line, sound) in apart.iter().zip(&app.playback) {
            assert!(is_sound(&line.key) && owner(&line.key) == app.key);
            assert_eq!(line.playback, std::slice::from_ref(sound));
            assert_eq!(find(&overview, &line.key).as_ref(), Some(line));
        }
    }

    #[test]
    fn a_line_whose_sound_is_over_stands_for_nothing() {
        let overview = overview();
        let app = several(&overview);
        assert_eq!(find(&overview, &app.key).as_ref(), Some(app));
        assert_eq!(find(&overview, &format!("{}{MARK}999999", app.key)), None);
        assert_eq!(find(&overview, "nobody"), None);
    }
}
