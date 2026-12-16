# Screenshots

Real pictures of the application in demo mode, never made by hand and never of a real console. Each one is
taken at 1280 by 800 with:

```sh
openstentor --demo --page NAME --size 1280x800 --screenshot FILE
```

| File | Page | Used in |
|------|------|---------|
| `dark/console.png` | `console` | README |
| `dark/channels.png` | `channels` | guides |
| `dark/pads.png` | `pads` | guides |
| `dark/mixes.png` | `mixes` | guides |
| `dark/recordings.png` | `recordings` | guides |
| `dark/shows.png` | `shows` | guides |
| `dark/computer.png` | `computer` | guides |
| `dark/settings.png` | `settings` | guides |

`light/` holds the same names for the light theme, which is not built yet. When it is, take the same eight pictures
there and add this line to the `<picture>` of the README, before the `<img>`:

```html
<source media="(prefers-color-scheme: light)" srcset="assets/screenshots/light/console.png">
```
