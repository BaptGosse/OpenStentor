# Epic 16: Languages of the application

Issue #16. Code: `crates/i18n`, `app/src/language.rs`, `app/src/pages/app_settings.rs`, `crates/ui/build.rs`,
`translations/`, `tools/translations.py`. Nine languages: English (the source), French, German, Dutch, Italian,
Spanish, Simplified Chinese, Russian and Danish. `--language qps` is the pseudo-language of the checks: English with
accents and longer words, between square brackets.

## Tasks of a person, counted in actions from any page

| Task | Actions | How |
|------|---------|-----|
| Use the application in my language | 0 | it follows the computer when the language is one of the nine |
| Choose another language | 3 | Settings, "Appearance and language", "Language"; the change is at once |
| Go back to the language of the computer | 3 | the same place, "Follow the computer" |

## Checks

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E16-01 | static | `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` | no finding in the files of the epic | to run |
| E16-02 | static | `cargo deny check` | `sys-locale` is accepted and no second version of it is linked | to run |
| E16-03 | static | `python3 tools/translations.py check` | no error: the template and the pseudo-language are up to date, placeholders and plural forms agree in every file | to run |
| E16-04 | static | `python3 -m unittest discover -s tools -p "test_*.py"` | the extraction finds contexts and plurals, a translation survives an update, a small change comes back marked fuzzy | to run |
| E16-05 | unit | `cargo test -p openstentor-i18n` | tags become languages, the first spoken language wins, plural forms follow each language, arguments take their place by name, a report can be made in English | to run |
| E16-06 | unit | `cargo test -p openstentor-i18n --test catalogues` | each language has its catalogue and the plural header Slint and the program rely on; the pseudo-language is longer and bracketed | to run |
| E16-07 | unit | `cargo test -p openstentor-i18n catalogue` | fuzzy, empty and obsolete texts count as not translated; continuation lines and escapes are read | to run |
| E16-08 | unit | `cargo test -p openstentor --lib language` | the Settings list is the computer then the nine languages; the pictures are in English unless asked | to run |
| E16-09 | unit | `cargo test -p openstentor --lib cli::tests::the_language_of_a_session_is_named_on_the_command_line` | `--language` accepts the nine codes and `qps`, and refuses `klingon` and `fr-FR` | to run |
| E16-10 | unit | `cargo test -p openstentor --test language` | the choice is kept with the preferences; Slint and the texts made in Rust change together without a restart; a text with no translation is shown in English | to run |
| E16-11 | e2e | `openstentor --demo --page settings --state section=7 --language qps --size 1280x800 --screenshot q.png` | "Language" shows the list with the computer first, then the nine names in their own language; every text of the page is bracketed and longer | to run |
| E16-12 | e2e | each page of the application with `--language qps`, at 1280x800 and at 900x600 | nothing is cut: no text loses its closing bracket; list here what does | to run |
| E16-13 | e2e | the same pages with `--language ru` and `--language zh` once translated | Cyrillic and Han characters are drawn in a font of the system, with no empty square, at the same size as the Latin text | to run |
| E16-14 | e2e | `LANGUAGE=de:fr openstentor --demo`, then `LANG=ru_RU.UTF-8 openstentor --demo`, then `LANG=C openstentor --demo` | German, Russian, then English; a choice made in Settings wins at the next start | to run |
| E16-15 | e2e | change the language in Settings while a console is shown, with a toast, the connection banner and the Shows page visible | every text of the interface changes at once; the texts made by Rust are written again; the tray menu is in the new language | to run |
| E16-16 | e2e | Linux with only Radio Canada and the Noto CJK fonts, language Chinese | Simplified forms of the characters (not the Japanese ones); on a system with no CJK font, empty squares: say it in the report | to run |
| E16-17 | e2e | `--language fr` on the Recordings page with a date, a size and a time left | `5 déc. 2026, 14:03` style date of the language, a comma for decimals (`1,5 Mo`), units as the catalogue says | to run |
| E16-18 | hardware | Windows with the display language set to German, then macOS with French first in the preferred languages | the application starts in that language; `--language en` overrides it | to run |
| E16-19 | unit | `cargo test -p openstentor --test names_shown` | the outputs, the generic sources, the storage and the coded labels are shown in the language in force; the names of the virtual channels and of the microphone models stay as printed | to run |
| E16-20 | unit | `cargo test -p openstentor --test names_shown the_machine_names_never_change_with_the_language` | `label()`, `name()`, `model()` and `output_info(..).name` stay in English whatever the language: they are keys of the API, the command line and the comparisons | to run |
| E16-21 | unit | `cargo test -p openstentor --test names_shown the_advice_of_a_failure` | the advice for a failed transfer is the same in the nine languages: it follows the code carried with the error, not the words of its message | to run |
| E16-22 | e2e | each page, simple then advanced, with `--language fr`, `de`, `ru`, `nl`, `es`, `zh`, `it` and `da` at 1280x800 | no button, switch or segment draws outside its frame; a text that does not fit ends with "…" and its tooltip gives it whole | to run |
| E16-23 | e2e | the same pages in `de` and `ru` at 900x600 | the same; the pad title keeps its name and the actions beside it become icons | to run |
| E16-24 | e2e | `--page pads --language fr` at 1280x800, then in English | in French the name of the pad is whole and "Add sounds", "Save" and "Board" are icons with a tooltip; in English the labels stay, as before | to run |
| E16-25 | e2e | `--page mixes`, `--page channels` and the Settings storage section in `fr` | "Enceintes", "Casque 1", "Second ordinateur", "Carte SD", "Entrée 1", "Micro à condensateur" instead of the English names | to run |
| E16-26 | e2e | `--page pads --language en` and each other language at 1280x800 and 900x600 | the six tabs of the type of a pad are whole in every language; the two keys beside them become icons as soon as the row is short of room | to run |
| E16-27 | e2e | `--page mixes` in the nine languages, tabs Outputs and Sources | "Show all sources" is whole and the hint beside it wraps; no word under an output key is broken | to run |
| E16-28 | e2e | `OPENSTENTOR_PADS_STATE=record`, `recording`, then `recorded` with `--page pads` in `fr`, `en` and `de` | the title of the recorder is whole; `recorded` shows the finished take with its waveform and its two flags | to run |
| E16-29 | e2e | the strip at the top of every page in `fr`, `de` and `ru` | the names of the channels are those of the language; a name that is cut has its whole name as tooltip | to run |
| E16-30 | unit | `cargo test -p openstentor --test names_shown the_name_under_an_output_key_is_short_in_french` | "Enreg." under the recording output in French, "Recording" in English | to run |
| E16-31 | unit | `python3 -B tools/translations.py check` | no text of `app/src/pages` goes to `label`, `hint`, `tip`, `heading`, `note`, `choice` or `Row::new` as a plain English literal; a test in `tools/test_translations.py` proves that the check sees one | to run |
| E16-32 | e2e | every page, simple and `--advanced`, and the sections of Settings, with `--language qps` | no plain English word is left apart from brands, model names, file formats, names of the simulated shows and sounds and names the console gives | to run |
