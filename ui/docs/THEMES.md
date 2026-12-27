# Theme guide

A theme is ten colours, a corner size and a font. Orbyte works out everything else, such as hover colours, borders and whether the text on a button should be black or white.

## Make one in the app

1. Open **Settings, Look and size** and press **New theme**. It starts from the theme you're using.
2. Pick colours. The whole app changes as you go, so you can see it on your real layout.
3. Watch the note under the colours. If something would be hard to read, it says which pair, and **Fix for me** makes the smallest change that solves it.
4. Give it a name and press **Save theme**. Closing without saving puts your old theme back.

## Share one

Press **Share** under your theme to save it as a small file. Others press **Add a theme file** and pick it. Theme files hold colours only, so they're safe to open.

## The file

```
{
  "orbyte-theme": 1,
  "name": "Ember",
  "author": "You",
  "base": "midnight",
  "radius": 6,
  "font": "Barlow",
  "colors": {
    "background": "#0d0705",
    "panel": "#1a100c",
    "field": "#2b1b14",
    "line": "#3b261c",
    "text": "#fff3ea",
    "muted": "#c9a994",
    "accent": "#ff7a33",
    "button": "#c2480c",
    "live": "#d92b52",
    "warning": "#ffc04d"
  }
}
```

| Field | What it does |
|---|---|
| `name`, `author` | Shown in the theme list. Up to 30 and 40 characters |
| `base` | The layout to start from: `midnight` for flat docks and slim rows, or `control` for big keys and upright faders |
| `radius` | How round corners are, from 0 to 20 pixels |
| `font` | `Inter`, `Barlow` and `Barlow Semi Condensed` come with Orbyte. Any other font has to be on the PC |
| `colors` | The colours below, written like `#2f7bff`. Any you leave out come from Midnight |

## What each colour is for

| Colour | Where you see it |
|---|---|
| `background` | Behind and between the docks |
| `panel` | Dock frames, menus and dialogs. The inside of a dock is a darker mix of `panel` and `background`, or lighter in a light theme |
| `field` | Inputs, slider tracks and quiet buttons |
| `line` | Borders |
| `text` | Names, labels and values |
| `muted` | Notes and less important labels |
| `accent` | Selected things, sliders, meters and the focus outline |
| `button` | Main buttons, such as **Start stream** |
| `live` | The live button and badge |
| `warning` | Warnings, such as a dropped connection |

## Readable themes

Orbyte checks these pairs. Text needs a contrast of 4.5 to 1, which is the usual accessibility level for small text (WCAG AA). The accent needs 3 to 1.

| Colour | Checked on |
|---|---|
| `text` | `panel`, `background` and `field` |
| `muted` | `panel` and `background` |
| `warning` | `panel` |
| `accent` | `panel` |

You can still save a theme that doesn't pass. Text on buttons is always black or white, whichever is easier to read.

## Tips

- Start with `panel` and `text`, then `accent`. The rest can stay close to `panel`.
- Keep `background` a little darker than `panel`, so docks stand out.
- Leave `live` red or pink. People look for it to know they're on air.
- For a light theme, set `panel` near white. Orbyte notices and changes shadows and menus to match.
- Plugins that use Orbyte's style follow your theme too. See the [plugin guide](PLUGINS.md).
