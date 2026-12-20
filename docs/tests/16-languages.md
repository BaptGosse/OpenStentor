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
| E16-10 | unit | `cargo test -p openstentor --test all language::` | the choice is kept with the preferences; Slint and the texts made in Rust change together without a restart; a text with no translation is shown in English | to run |
| E16-11 | e2e | `openstentor --demo --page settings --state section=7 --language qps --size 1280x800 --screenshot q.png` | "Language" shows the list with the computer first, then the nine names in their own language; every text of the page is bracketed and longer | to run |
| E16-12 | e2e | each page of the application with `--language qps`, at 1280x800 and at 900x600 | nothing is cut: no text loses its closing bracket; list here what does | to run |
| E16-13 | e2e | the same pages with `--language ru` and `--language zh` once translated | Cyrillic and Han characters are drawn in a font of the system, with no empty square, at the same size as the Latin text | to run |
| E16-14 | e2e | `LANGUAGE=de:fr openstentor --demo`, then `LANG=ru_RU.UTF-8 openstentor --demo`, then `LANG=C openstentor --demo` | German, Russian, then English; a choice made in Settings wins at the next start | to run |
| E16-15 | e2e | change the language in Settings while a console is shown, with a toast, the connection banner and the Shows page visible | every text of the interface changes at once; the texts made by Rust are written again; the tray menu is in the new language | to run |
| E16-16 | e2e | Linux with only Radio Canada and the Noto CJK fonts, language Chinese | Simplified forms of the characters (not the Japanese ones); on a system with no CJK font, empty squares: say it in the report | to run |
| E16-17 | e2e | `--language fr` on the Recordings page with a date, a size and a time left | `5 déc. 2026, 14:03` style date of the language, a comma for decimals (`1,5 Mo`), units as the catalogue says | to run |
| E16-18 | hardware | Windows with the display language set to German, then macOS with French first in the preferred languages | the application starts in that language; `--language en` overrides it | to run |
| E16-19 | unit | `cargo test -p openstentor --test all names_shown::` | the outputs, the generic sources, the storage and the coded labels are shown in the language in force; the names of the virtual channels and of the microphone models stay as printed | to run |
| E16-20 | unit | `cargo test -p openstentor --test all names_shown::the_machine_names_never_change_with_the_language` | `label()`, `name()`, `model()` and `output_info(..).name` stay in English whatever the language: they are keys of the API, the command line and the comparisons | to run |
| E16-21 | unit | `cargo test -p openstentor --test all names_shown::the_advice_of_a_failure` | the advice for a failed transfer is the same in the nine languages: it follows the code carried with the error, not the words of its message | to run |
| E16-22 | e2e | each page, simple then advanced, with `--language fr`, `de`, `ru`, `nl`, `es`, `zh`, `it` and `da` at 1280x800 | no button, switch or segment draws outside its frame; a text that does not fit ends with "…" and its tooltip gives it whole | to run |
| E16-23 | e2e | the same pages in `de` and `ru` at 900x600 | the same; the pad title keeps its name and the actions beside it become icons | to run |
| E16-24 | e2e | `--page pads --language fr` at 1280x800, then in English | in French the name of the pad is whole and "Add sounds", "Save" and "Board" are icons with a tooltip; in English the labels stay, as before | to run |
| E16-25 | e2e | `--page mixes`, `--page channels` and the Settings storage section in `fr` | "Enceintes", "Casque 1", "Second ordinateur", "Carte SD", "Entrée 1", "Micro à condensateur" instead of the English names | to run |
| E16-26 | e2e | `--page pads --language en` and each other language at 1280x800 and 900x600 | the six tabs of the type of a pad are whole in every language; the two keys beside them become icons as soon as the row is short of room | to run |
| E16-27 | e2e | `--page mixes` in the nine languages, tabs Outputs and Sources | "Show all sources" is whole and the hint beside it wraps; no word under an output key is broken | to run |
| E16-28 | e2e | `OPENSTENTOR_PADS_STATE=record`, `recording`, then `recorded` with `--page pads` in `fr`, `en` and `de` | the title of the recorder is whole; `recorded` shows the finished take with its waveform and its two flags | to run |
| E16-29 | e2e | the strip at the top of every page in `fr`, `de` and `ru` | the names of the channels are those of the language; a name that is cut has its whole name as tooltip | to run |
| E16-30 | unit | `cargo test -p openstentor --test all names_shown::the_name_under_an_output_key_is_short_in_french` | "Enreg." under the recording output in French, "Recording" in English | to run |
| E16-31 | static | `python3 -B tools/translations.py check` | no text of `app/src/pages` goes to `label`, `hint`, `tip`, `heading`, `note`, `choice` or `Row::new` as a plain English literal; a test in `tools/test_translations.py` proves that the check sees one | to run |
| E16-32 | e2e | every page, simple and `--advanced`, and the sections of Settings, with `--language qps` | no plain English word is left apart from brands, model names, file formats, names of the simulated shows and sounds and names the console gives | to run |

## Accessibility

Keyboard, screen reader, more contrast and size of the interface (issue #16). Code: `app/src/zoom.rs`, `app/src/theme.rs`, `crates/ui/ui/theme.slint`, `crates/ui/ui/components/`.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E16-33 | e2e | `openstentor --demo --page settings --state section=8 --state size=130 --size 1280x800 --screenshot s.png` | "Size of the interface" shows 130 % chosen; every text of the page is larger, none is cut | to run |
| E16-34 | e2e | each page at 90, 100, 115, 130, 150 and 175 % (`--state size=N`), at 1280x800 and at the smallest window the size allows | nothing overlaps or is cut; the compact layout comes in when the window is under 1100 logical pixels | to run |
| E16-35 | hardware | Ctrl and plus, Ctrl and minus, then Ctrl and 0, on every page and with a window of the application on each screen | the size goes one step up, one step down, then back to 100 %, in every window at once, and is kept after a restart | to run |
| E16-36 | hardware | move the window to a screen of another scale factor, then resize it | the size chosen is still applied on top of the factor of the new screen | to run |
| E16-37 | e2e | `openstentor --demo --page console --state contrast --screenshot c.png`, then with `--theme dark` | firmer text, edges and a 3 px focus ring in both themes; the look is the one of the design, no grey is soft | to run |
| E16-38 | unit | `cargo test -p openstentor --test all theme::more_contrast` | text is at 7 to 1 and edges, signs and focus at 4.5 to 1 on every pair of tokens, light and dark; System, On and Off choose as the desktop says | to run |
| E16-39 | hardware | Settings, Appearance and language, "More contrast": System, On, Off; then change the setting of the desktop | On and Off win over the desktop; System follows it when the window takes the focus again | to run |
| E16-40 | hardware | with the keyboard alone (no mouse), go through every page in simple then advanced mode: Tab, Shift+Tab, arrows, Space, Enter, Escape | every control is reached in reading order, has a visible ring, and works; a list is one stop, then arrows | to run |
| E16-41 | hardware | on each page, press the Menu key or Shift+F10 on a pad, a channel key, a console tab, a sound, an application | its context menu opens and is driven with the arrows, Enter and Escape | to run |
| E16-42 | hardware | focus a button that has a tooltip with Tab | the tooltip shows beside it, and is gone when the focus leaves | to run |
| E16-43 | hardware | open each dialog with Space or Enter, press Tab many times, then Escape | the focus starts in the dialog, stays in it, Escape cancels and the focus is back on the key that opened it | to run |
| E16-44 | hardware | hold Space on a mute key, a pad that toggles, the record key and a fader; hold Home, End and Page Up on a fader | nothing toggles twice, no recording starts by repetition, no fader jumps | to run |
| E16-45 | hardware | drag-only actions without the mouse: move a pad (Alt+arrows), copy to a bank, arrange faders (Alt+Up, Alt+Down), move an application to a lane, reorder soundboard tiles | each has a keyboard route that does the same | to run |
| E16-46 | hardware | with a screen reader (Orca, NVDA, VoiceOver): fader, mute, listen, pads, sliders, switches, lists, dialogs | each says its role, a name that makes sense alone, its value with the unit and its state; the level meters are silent | to run |
| E16-47 | hardware | with a screen reader: cause a toast, a banner, an error and a dialog | each is announced when it appears, errors at once | to run |
| E16-48 | hardware | Channels, the key at the top that arranges the channels, with Space: press Tab and Shift and Tab many times, then Escape | the focus starts in the arrangement, stays in it (a fader row, the keys at the foot, the close key), Escape closes it and the focus is back on that key | to run |
| E16-49 | hardware | in the arrangement, pick a fader with Space, then Alt and Up, Alt and Down on a row | the two faders swap and the focus stays on the fader that moved, not on the row it left | to run |
| E16-50 | hardware | Pads, the colour of a pad opened with Space, then arrows, Home, End, Enter; then open it again and press Escape | the focus starts on the chosen colour, one stop for all colours, the colour name is read, Escape closes and the focus is back on the colour key | to run |
| E16-51 | hardware | Settings, type a word, Down, Enter on a result | the line opens, scrolls into view and has the focus (ring); Tab goes to its first control | to run |
| E16-52 | hardware | Settings, MIDI bindings, delete a binding with Space or Enter, in the middle, then the last, then the only one | the focus is on the Edit key of the next binding, then of the previous one, then on "New binding" | to run |
| E16-53 | hardware | Mixes, tabs Outputs and Sources, then Channels, Effects | the bar of outputs, the bar of sources and the list of effects are one stop each (one stop in each row for its keys); arrows, Home and End move inside | to run |
| E16-54 | hardware | take the focus on the key of a message (Tab) and wait for it to close | the focus goes back to the control that had it, else to the page; nothing is lost | to run |
| E16-55 | hardware | on a page whose content scrolls (Settings section, Computer, About at 900x600 and at 175 %): Tab to the area, then Page Down, Page Up, End, Home and the arrows; then Tab to a control below the fold | the page scrolls by a screen, to the end and back; the arrows scroll only while the area itself has the focus; a control that takes the focus is brought into view; holding Home on a fader does not scroll | to run |
| E16-56 | hardware | with a screen reader: Phantom power, Phase, Listen, Mute (detail panel), a mix preset, the tag keys of the library | each is announced as a checkable key with its state | to run |
| E16-57 | hardware | focus a text field, a slider, a fader, a number and a note area in turn, cause a toast with a key, Tab to its key and let it close | the focus goes back to the field, slider, fader or number that had it, not to the page | to run |
| E16-58 | hardware | Channels, open the arrangement with the mouse, then press Shift and Tab, and Tab, many times | Shift and Tab goes to the last key (Apply, else Cancel), Tab goes round to the close key; the focus never reaches the page behind | to run |
| E16-59 | hardware | in the arrangement, open "Saved arrangements", then press Tab and Shift and Tab many times | the focus stays in the sheet and goes round from its last control to the close key; Escape closes it and the focus is back on "Saved arrangements" | to run |
| E16-60 | hardware | with Orca, Tab to a key with words (Apply, Cancel, Save show) and to an icon key (Dismiss on a message, Close channel) | Orca says the name in plain words and "button"; the words of the key are not read a second time; a disabled key is said as "dimmed" | to run |
| E16-61 | hardware | with Orca, go through the switches (Voice processing of a channel, a Settings switch) and the check boxes (a list of recordings to export) | a switch is "switch", "on" or "off", with the channel name when it belongs to a channel; a check box is "check box", "checked" or "not checked"; Space changes it and Orca says the new state | to run |
| E16-62 | hardware | with Orca, go to a choice of two to eight words (Segmented, such as the state of a mix cell) and to a colour palette; use the arrows | the group has its name; each option is "radio button", "checked" or "not checked", with "n of m"; each colour of the palette is said by name | to run |
| E16-63 | hardware | with Orca, go to the tabs of a page and press the arrows and Enter | "tab list", then each tab "tab", selected or not, "n of m"; the chosen tab is said as selected | to run |
| E16-64 | hardware | with Orca, go to a list that opens (Select, such as the source of a channel), open it with Enter, move with the arrows | the field is "combo box" with its name and the chosen text, "collapsed" then "expanded"; each line is a list item with its text, "selected" or not, "n of m" | to run |
| E16-65 | hardware | with Orca, go to a fader of the console view and a slider of Settings and press Up, Down, Page Up, Page Down | the name includes the channel ("Fader Host 1"); Orca says the value as the screen shows it ("−12 dB", "50 %"), at each key press, never a bare fraction; the minimum and the maximum are announced | to run |
| E16-66 | hardware | with Orca, go to the gain knob of a channel and of the console detail panel, then to its two keys "Lower the gain of channel …" and "Raise the gain of channel …" | the knob is a slider named "Gain of channel …" and says its value in dB; the keys are named with the channel; the number shown with the knob, when it can be typed, is an edit field with the same name and value | to run |
| E16-67 | hardware | with Orca, go to a number with minus and plus keys (a delay, a level) | "spin button" with its name and value with its unit; the plus and minus keys are named ("Increase …", "Decrease …"); the number inside, when it can be typed, is an edit field with the same name and value, never one without a name | to run |
| E16-68 | hardware | with Orca, go to a text field, a search field and a note area, with a placeholder and then with a text | "edit", the name, the placeholder when it is empty, the text when there is one, the error when the field has one; a field that cannot be changed is "read only" | to run |
| E16-69 | hardware | with Orca, trigger a message that disappears and a banner (a console that goes away) | an error is read at once as "Error: …", a warning as "Warning: …", other messages politely; the text is read once, the keys of the message are named | to run |
| E16-70 | hardware | with Orca, open a question (Dialog), a side sheet and a context menu (Menu key on a list line) | the question and the sheet are a group with their title, and the message of the question is read as its description; each entry of the menu is a button with its text, a disabled one is dimmed | to run |
| E16-71 | hardware | with Orca, go to a progress bar (an export) | "progress bar", its name, and its value as "50 %"; an unknown duration says no value | to run |
| E16-72 | hardware | with Orca, browse the Channels page and the console view, level meters and icons included | level meters, graduations and icons are never announced; the voice animation is silent; nothing is read as "unlabelled" or "button" without a name | to run |
| E16-73 | hardware | with Orca, go through a list of recordings, shows, sounds or settings entries with the arrows | each line is a list item with its name, its detail as description, "selected" or not, and "n of m" where the list is numbered | to run |
| E16-74 | hardware | start Orca, set the interface to French and run E16-60 to E16-73 on three of them | the names and states are read in French, with the channel name in the middle of the sentence | to run |
| E16-75 | hardware | with Orca, focus a slider (a gain in the Gain tab, a parameter slider) and press the arrow keys | Orca reads the name, then the number alone ("39"), then the unit ("dB" or "%") as its description; the number changes with each key press | to run |
| E16-76 | hardware | with Orca, focus a knob (a voice knob, the gain of a pad) and turn it with the arrows or the wheel | the name and the number are read with the unit as description; a knob that shows words ("Off") reads those words | to run |
| E16-77 | hardware | with Orca, focus a fader of the console page or of the Mixes page and move it | the value is read as a number of decibels ("-6.0") with "dB" as unit, never below -90.0; silence reads -90.0 | to run |
| E16-78 | hardware | with Orca, focus a number field (the one with a minus and a plus key) and press the keys | the name, the number alone and its unit as description are read, and the number changes with each key | to run |
| E16-79 | unit | `cargo test -p openstentor --test all names_shown::the_values_of_the_processing_are_written_as_the_language_writes_numbers` | in French "+1,9 dB" and "-19,8 dB", in English "+1.9 dB"; what is shown can be typed back | to run |
