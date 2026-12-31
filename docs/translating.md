# Translating the OpenStentor site

For a translator, human or not. One language is one folder: `site/src/lib/lang/<code>/`. You change nothing else, except the list of finished pages in `index.ts` and, for a loanword that really is the same in your language, one word in `site/tests/languages.test.ts`.

Codes: `de` German, `nl` Dutch, `it` Italian, `es` Spanish, `zh` Simplified Chinese, `ru` Russian, `da` Danish. `en` and `fr` are written already: read them, they show the tone.

## Where the texts are

| File | What it holds | Words to translate |
| --- | --- | --- |
| `chrome.ts` | navigation, footer, language menu, error pages, text of the picture shown with a link, the motto | about 140 |
| `home.ts` | the home page and its film (nine chapters), the download section, the table "what it works with" | about 670 |
| `downloads.ts` | the page of every file | about 60 |
| `features.ts` | the page Features, around the table, and the words of the codes of its columns (where, since which firmware) | about 450 |
| `docs.ts` | the index of the help, and what each page of it says of itself | about 300 |
| `tests.ts` | the page Tests: its words and the names of the areas of the test book | about 400 |
| `brand.ts` | the page of the logo: its story, its files, the colours, and what `TRADEMARKS.md` allows, in plain words: each permission and each limit stays exact | about 850 |
| `docs/*.md` | the pages of the help and the list of features, translated from `docs/install.md`, `docs/automation.md`, `docs/platforms.md` and `docs/feature-parity.md`: same titles in the same order, same tables, same links, and in the tables the codes of the columns 2 to 4 are left as they are, the program says them in your words | about 14,000 |
| `guides.ts` | the four guides, their questions, the list of guides | about 3,200 |
| `legal.ts` | the legal notice | about 1,100 |
| `glossary.md` | your choices of words, see below | a table of twelve lines |
| `index.ts` | assembles the folder and says which pages are not done | no text |

Each file of the folder was copied from English and still holds English. Translate the strings in place. Never change a key (the word before the colon), never remove a line: a missing text is a compile error, and `bun run check` says where.

The folder is made with `bun run lang new <code>` (the language needs its line in `site/src/lib/lang/languages.ts` first, with its name in itself, its flag, its tag, its region and its typography).

## Pages, and what "not done yet" means

`index.ts` ends with a list, for example `['guides', 'features']`. A page in this list is not offered in your language: its address does not exist, no `hreflang` points to it, it is not in the sitemap, and links to it lead to the English page. A visitor never meets a half-translated page. When a page is entirely translated, take its name out of the list. Order of work:

1. `chrome.ts`, then `home.ts` (the home page needs both). Take `home` out of the list: the language now appears in the menu.
2. `downloads.ts` (needs `home` done), `guides.ts`, `features.ts`.
3. `legal.ts` last, see below.

The language shows in the menu and in the footer as soon as its home page is offered.

### Which address a visitor reads your pages at

The English address (`/guides/`, `/features/`, `/docs/install/`, the legal notice...) is the neutral one: it is shown to each visitor in their own language, the one they chose in the menu, else the first language of their browser that has the page, else English. Your pages keep their own address under `/<code>/` for search engines and for visitors without scripts, but a visitor does not see it: once your page is there, the bar shows the neutral address. Three things follow for you:

- A page is offered to your readers only when it is entirely translated: a language that lacks a page keeps the English one there, even for someone who chose it.
- The slug of a guide and of the legal notice (`slug` in `guides.ts` and `legal.ts`) is the address search engines know, in your language: make it short, lowercase, plain letters and digits and dashes, and never change it once published.
- Nothing in your texts depends on the address. A link in your texts is written `[words](home)`, `[words](docs)`, `[words](guide:<id>)` or `[words](#anchor)`, never an address with `/<code>/`: the site adds your language itself.

## Tone

Each language is written for itself. Never word for word: if the English sentence does not sound like a person from your country talking, rewrite it. Read the French and the English pages side by side: they do not translate each other.

- **Titles are short and playful.** English: "Sounds like a plan." French: "Ça va s’entendre." Both play on sound and on plans or hearing. Find your own play on words; if none exists, a short, warm, concrete title is better than a clumsy joke. Titles are shown letter by letter in the film: keep them to a few short words, and a line break `\n` where the English has one.
- **Explanations are exact.** "Push a fader on the console and it moves on screen. Push it on screen and the sound follows." Say what happens, with the words of the console. No marketing language, no superlatives, no promise the software does not keep.
- **Short sentences.** You speak to the reader (`you`, `vous`, `du`... choose the form that sound people use with each other, and keep it everywhere).
- **Say only what is true.** The software is young: texts say "is being checked", "in preparation". Keep those nuances.
- Spelling and punctuation as a careful editor would write them. No long dash (`—` `–`), except where your language requires it (Russian, Chinese): the tests know. No double space. Real quotation marks of your language, real apostrophes `’`.

## What is never translated

- **OpenStentor**, **RØDECaster Pro II**, **RØDE**: always written exactly like this. `${NAME}` and `${COMPATIBLE}` in the files already hold them: keep them as they are.
- The names printed on the console and in the application: *System, Chat, Game, Music, Virtual A, Virtual B*, the names of the pages of the application when the screenshot shows them.
- Commands and file names: everything between backticks `` `like this` ``, every line of a `code:` block, `usbhid.quirks=…`, `PipeWire`, `--demo`.
- Names of systems and distributions: Linux, Windows, macOS, Fedora, Debian, Ubuntu, Arch.
- Web addresses.

Keep all the marks: `**strong**`, `` `code` ``, `[words](target)` (translate the words, never the target, except an external address that has a version in your language, such as the CNIL page), `{placeholders}` such as `{name}` or `{count}` (translate the sentence around them, keep them exactly), and the `\n` of titles. The tests compare each text with the English one.

Plurals: the text of a count (`features.ts`, `shown`) has one form for each category your language has (`one`, `few`, `many`, `other`...). `other` is always needed. `{count}` is replaced by the number.

## The independence sentence

It appears in three places: `chrome.ts` (`legal`, in the footer of every page), `guides.ts` (`independence`, at the foot of the guides and in the legal notice) and, shortened, `home.ts` (`note`, `pictured`). The English one:

> OpenStentor is an independent project. It is not affiliated with, endorsed by or supported by RØDE Microphones. RØDE and RØDECaster are trademarks of their owner.

It has a legal meaning and a practical one. The project is not made, approved or helped by the company that makes the console; the names RØDE and RØDECaster belong to that company and are used here only to say what the software works with. Translate these four claims exactly: independent, not affiliated, not endorsed, not supported, and the trademarks that belong to their owner. Never write "official", "partner", "certified" or anything that suggests a link. Do not soften it and do not add to it. A native speaker, ideally one who knows trademark wording in your country, should read it once.

## The legal notice

`legal.ts` is the translation of the French text, which prevails: its last section says so, and you keep that sentence in your language. Translate what is written, do not adapt the law to your country: the publisher is a private person in France and the host is GitHub. Keep the facts, the links and the order of the parts. Have it read by someone who is at ease with legal wording in your language before you take `legal` out of the list.

## The glossary

Before you translate, fill `glossary.md`: for each term, the word that sound people of your country really use (the one in the forums, the manuals of the mixing desks, the shops), not the one a dictionary gives. Then use it everywhere, without variation. If sound people keep the English word, say so and keep it.

| English | Meaning on the console |
| --- | --- |
| fader | the slider that sets the level of a channel |
| mute | cut a channel without moving its fader |
| pad | one of the pressure keys that play a sound |
| gain | how much a microphone is amplified |
| mix | what one output (headphones, speakers, the stream) hears |
| show | the whole setting of the console, saved in one file |
| routing | which source goes to which output |
| meter | the display of a level |
| phantom power | the +48 V some microphones need |
| recording | the audio recorded on the card of the console |
| bank | a group of eight pads |
| firmware | the software inside the console |

## Typography, fonts, `lang`

You do nothing for these, they follow from the line of your language in `languages.ts`:

- The function `typo()` sets each text right when it is shown: French spaces before `: ; ? ! »` and in numbers with units, German and Danish quotes, Chinese punctuation and no space between Chinese characters, Russian dashes and non-breaking spaces after short words. Write the text correctly anyway; `typo()` catches what a keyboard does not.
- Pages carry `lang` and `dir`. The browser hyphenates long words (German, Dutch, Danish, Russian) with its own dictionary. A word too long for a phone breaks between its letters as a last resort: prefer shorter words in titles.
- Radio Canada, the font of the site, has no Cyrillic and no Chinese. Russian pages take **Onest**, Chinese pages **Noto Sans SC**, both free (SIL Open Font License), served by the site itself, loaded only on pages of that language and cut at build time to the characters your texts use (`bun run fonts`; the build runs it). A Chinese page downloads a few tens of kilobytes. The film's letters and the names of the channels on the console in the 3D scene use them too.

## Check your work

From `site/`:

```
bun run check                              # types: a missing text is an error
bun test tests/languages.test.ts           # your language, page by page
bun test                                   # everything
PSEUDO=1 bun run build && bun run preview  # look at it on the site
```

`tests/languages.test.ts` runs for every page that you took out of the fallback list. It fails when a text is missing, when a text is still English (except the names above and a short list of loanwords), when a link, a piece of code, a mark or a `{placeholder}` differs from English, when a title or a description does not fit a page of results (about 72 characters for a title with the name, 90 to 190 for a description, half as much for Chinese), when a text has a long dash, a double space, a straight quote, or when typography is not stable.

If a word is the same in your language and in English and it is correct (a loanword all sound people use), add it to `LOANWORDS` in the test with a short reason in your commit.

Then look at your pages: `bun run build`, `bun run preview`, open `/<code>/` at 320 px and at 1440 px. Nothing may be cut, no title may leave the window, the menu of languages lists every language by its name.

## How a native speaker proposes a correction

Open an issue on the repository, titled `Translation <language>: <page>`, with the address of the page, the sentence as it is written, the sentence you suggest, and why (more natural, wrong word, wrong tone). Or send a pull request that changes the line in `site/src/lib/lang/<code>/`. One correction per commit, written in the language of the file, with the reason in English in the message. Corrections are read by a second native speaker when one exists.

## Adding a language

1. Add its line to `site/src/lib/lang/languages.ts`: code, flag (a file of `assets/flags`, same files as the application will use), name in itself, `tag`, `locale`, region of its formats, direction, script, hyphenation, units, typography.
2. `bun run lang new <code>`.
3. Translate.
