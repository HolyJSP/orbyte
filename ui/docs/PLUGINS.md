# Plugin guide

A plugin is a folder with a `plugin.json` file and ordinary web files: HTML, CSS and JavaScript. There is nothing to install and nothing to compile.

A plugin can have up to three parts. Use any mix of them:

| Part | What it is | When it runs |
|---|---|---|
| `main` | A script with no page | All the time while the plugin is on |
| `panel` | A page in its own dock | While its dock is showing |
| `overlay` | A page people add to a scene, so viewers see it | While it's in a scene |

## Make your first one

1. In Orbyte, open **Settings, Plugins** and press **Make a plugin**. Give it a name.
2. Orbyte writes a small working plugin, opens its folder, and asks if you want to turn it on.
3. Open `panel.html` in any text editor, change some words and save. The plugin reloads by itself in about a second.
4. Type `!hello` in your chat, or press **Wave** in the panel, to see all three parts work together.

Your plugins live in `%APPDATA%\Orbyte\plugins`, one folder each. The folder's name has to match the `id` in `plugin.json`.

Seven finished plugins come with Orbyte. These four are good to copy from: **Death counter** uses every part, **Auto shout-out** is a script of ten lines, **Stream checklist** is a single panel, and **Scoreboard** shares data between a panel and an overlay. **Goals**, **Polls** and **Giveaways** are bigger examples that follow chat and activity. Add them in **Settings, Plugins**, then press **Folder**.

## plugin.json

```
{
  "api": 1,
  "id": "death-counter",
  "name": "Death counter",
  "version": "1.0.0",
  "author": "You",
  "about": "Counts deaths and shows the number on stream.",
  "icon": "game",
  "main": "main.js",
  "panel": "panel.html",
  "overlay": { "page": "overlay.html", "w": 420, "h": 130 },
  "permissions": ["chat.read"],
  "hosts": ["https://api.example.com"],
  "settings": [
    { "id": "label", "label": "Word before the number", "type": "text", "value": "Deaths" }
  ],
  "actions": [{ "id": "add", "label": "Add a death" }]
}
```

| Field | Needed | What it does |
|---|---|---|
| `api` | Yes | The plugin interface version. Use `1` |
| `id` | Yes | 2 to 40 small letters, numbers and dashes. Never change it after sharing, because settings are saved under it |
| `name` | Yes | Up to 40 characters |
| `version` | Yes | Any text, such as `1.2.0` |
| `main`, `panel`, `overlay` | At least one | The parts. `overlay` also takes a size in pixels |
| `author`, `about` | No | Shown in the plugin list |
| `icon` | No | One of `spark`, `game`, `chat`, `bot`, `bell`, `heart`, `star`, `gift`, `raid`, `coins`, `clip`, `music`, `clock`, `check`, `web`, `stats` or `plug` |
| `permissions` | No | What it may use. See **Permissions** |
| `hosts` | No | Websites it may contact. See **Using the internet** |
| `settings` | No | A form Orbyte draws for you. See **Settings** |
| `actions` | No | Things people can give a hotkey. See **Actions** |

If something in the file is wrong, the plugin list says exactly what to change. Unknown fields count as mistakes, so a typo can't go unnoticed.

## Talking to Orbyte

Load the helper in every page. You don't need it in `main.js`, where it's already there:

```
<script src="/sdk.js"></script>
```

That gives you one object, `orbyte`. Wait for `orbyte.ready` before reading settings or storage:

```
await orbyte.ready;
const scenes = await orbyte.scenes.list();
await orbyte.scenes.go('Be right back');
```

`main.js` is a module, so `await` works at the top level. In a page, use `<script type="module">` for the same.

Everything returns a promise. When something isn't allowed or doesn't exist, the promise fails with a message that says why:

```
try {
  await orbyte.sources.show('Webcam', false);
} catch (e) {
  orbyte.ui.toast(e.message);
}
```

### Requests

| Request | Permission | What it does |
|---|---|---|
| `scenes.list()` | `scenes` | Every scene: `id`, `name`, `current` |
| `scenes.current()` | `scenes` | The scene on now |
| `scenes.go(idOrName)` | `scenes` | Switch scene, with the streamer's transition |
| `sources.list(scene?)` | `sources` | Sources in a scene, or the one on now: `id`, `name`, `type`, `shown` |
| `sources.show(idOrName, on)` | `sources` | Show or hide a source |
| `sources.text(idOrName, text)` | `sources` | Change a text source |
| `audio.list()` | `audio` | Sounds: `id`, `name`, `volume` (0 to 100), `muted`, `mic` |
| `audio.mute(idOrName, on)` | `audio` | Mute or unmute |
| `audio.volume(idOrName, percent)` | `audio` | Move the fader |
| `chat.say(text, site?)` | `chat.send` | Post as the streamer. `site` is `twitch` (the usual), `youtube`, `kick`, or `live` for every site you're live on and signed in to. YouTube cuts messages at 200 characters |
| `stream.info()` | `stream` | `live`, `recording`, `liveFor` in seconds, `title`, `sites`, `dropped`, and `delay`: how many seconds viewers are behind |
| `clips.save()` | `clips` | Save a clip |
| `clips.replay()` | `clips` | Show viewers a replay |
| `overlay.send(message)` | None | Send anything to your own overlay |
| `storage.get(key, other?)` | None | Read something you saved, or `other` if it isn't there |
| `storage.all()` | None | Everything you saved |
| `storage.set(key, value)` | None | Save text, numbers, lists or objects |
| `storage.remove(key)` | None | Forget one thing |
| `ui.toast(text)` | None | A short message at the bottom of Orbyte |

Where a request takes a name, capital letters don't matter. Ids are safer, because people rename things.

### Events

```
const stop = orbyte.on('activity', a => console.log(a.who, a.line));
stop(); // when you no longer care
```

| Event | Permission | You get |
|---|---|---|
| `chat` | `chat.read` | `site`, `who`, `uid` (the site's own number for them, since names can repeat on YouTube), `text`, and `rank`: 0 everyone, 1 subs, 2 VIPs, 3 mods and the streamer |
| `activity` | `activity` | `site`, `kind`, `who`, `line` (ready to show), and sometimes `text`, `n`, `money` |
| `scene` | `scenes` | The scene that just came on |
| `live` | `stream` | `on` |
| `recording` | `stream` | `on` |
| `action` | None | `id` of your action |
| `settings` | None | All settings, after a change |
| `storage` | None | Everything saved, after any of your pages changed it |
| `theme` | None | The colours, after the theme changed |
| `message` | None | In overlays only: what `overlay.send` sent |

The kinds of activity are `follow`, `sub`, `resub`, `member`, `gift`, `cheer`, `tip`, `superchat`, `raid` and `redeem`.

### Chat commands

This saves you from picking messages apart yourself. It needs `chat.read`:

```
orbyte.commands.on('!deaths', { who: 'mods', wait: 5 }, m => {
  orbyte.chat.say(`${m.who} asked about ${m.args[0]}`, m.site);
});
```

`who` is `everyone`, `subs`, `vips` or `mods`. `wait` is seconds between uses. `m.args` holds the words after the command.

## Overlays

An overlay is a page with a see-through background, drawn into the scene. It only listens. It can't send requests, so do the thinking in `main.js` and send the overlay what to show:

```
// main.js
await orbyte.overlay.send({ deaths: 12 });
```

```
<!-- overlay.html -->
<script src="/sdk.js"></script>
<b id="n"></b>
<script>
  orbyte.on('message', m => {
    if (m) document.getElementById('n').textContent = m.deaths;
  });
</script>
```

- An overlay gets the last message again when it opens, so put everything it needs in each message. Before you've sent anything, the message is `null`.
- `orbyte.settings` works in overlays, and your last message is repeated when a setting changes.
- `w` and `h` in `plugin.json` are the page's size in pixels. People can resize it in the scene.
- Pages that aren't in the scene on screen are paused to save power.

## Settings

Orbyte draws the form, saves the answers and tells every part of your plugin about changes.

```
"settings": [
  { "id": "name", "label": "Team name", "type": "text", "value": "Blue" },
  { "id": "goal", "label": "Goal", "type": "number", "value": 10, "min": 1, "max": 100 },
  { "id": "loud", "label": "Play a sound", "type": "switch", "value": true },
  { "id": "side", "label": "Side", "type": "choice", "value": "Left", "options": ["Left", "Right"] },
  { "id": "color", "label": "Colour", "type": "color", "value": "#2f7bff", "note": "Behind the text" }
]
```

`value` is the starting value. Read them with `orbyte.settings.goal`.

## Actions

Each action shows up as a button in the plugin list and under **Settings, Hotkeys**, so people can press it from inside a game.

```
"actions": [{ "id": "add", "label": "Add a death" }]
```

```
orbyte.on('action', a => { if (a.id === 'add') addOne(); });
```

Listen for actions in `main.js`. A panel only hears them while its dock is showing.

## Look like the rest of Orbyte

Add this to a panel and buttons, inputs and text follow the streamer's theme:

```
<link rel="stylesheet" href="/sdk.css">
```

To use the colours yourself, there are CSS variables: `--orbyte-background`, `--orbyte-panel`, `--orbyte-field`, `--orbyte-hover`, `--orbyte-line`, `--orbyte-text`, `--orbyte-muted`, `--orbyte-accent`, `--orbyte-button`, `--orbyte-on-button`, `--orbyte-live`, `--orbyte-warning`, `--orbyte-radius` and `--orbyte-font`.

Give a button the class `primary` for the filled style, and wrap things in `class="row"` to put them side by side. Docks can be narrow, so check your panel at about 250 pixels wide.

## Permissions

People see this list in plain words and say yes before a plugin runs. If a new version asks for more, Orbyte turns it off until they agree again. Ask only for what you use.

| Permission | What people are told |
|---|---|
| `scenes` | See your scenes and switch between them |
| `sources` | Show, hide and change the text of sources |
| `audio` | See, mute and change the volume of your sounds |
| `chat.read` | Read chat |
| `chat.send` | Post in chat as you |
| `activity` | See follows, subs, tips and raids |
| `stream` | See whether you're live or recording, and your title |
| `clips` | Save clips and show replays |

Some things aren't possible for any plugin: starting or ending a stream, seeing stream keys or sign-ins, reading files on the PC, or opening other programs.

## Using the internet

A plugin can't reach any website unless `hosts` lists it:

```
"hosts": ["https://api.example.com"]
```

Give the exact name with `https://` (or `wss://` for a live connection) and nothing after it. Then use `fetch` as usual. The website also has to allow requests from other pages (CORS), and plugin pages have no web address of their own, so it needs to allow `*` or `null`.

Never put a secret key in a plugin you share. Anyone can open the folder and read it. Use a `text` setting and let people paste their own.

## Limits

- 60 requests a second.
- 10 chat messages every 30 seconds.
- 500 KB of storage, and 100 KB for each overlay message.
- 50 MB for the whole folder.
- `localStorage`, cookies and pop-ups don't work. Use `orbyte.storage`.
- Forms can't be submitted, so `onsubmit` never runs. Use a button's `onclick`.

## Find out what went wrong

- **The plugin list shows a warning.** It says which line of `plugin.json` to fix.
- **A request fails.** The error message names the permission or the thing that's missing. Show it with `orbyte.ui.toast(e.message)` while you're building.
- **Nothing happens at all.** Check that the plugin is on, that its page loads `/sdk.js`, and that you wait for `orbyte.ready`.
- **Hints in your editor.** Plugins made with **Make a plugin** come with `orbyte.d.ts`, which VS Code uses to suggest names. Add `/// <reference path="./orbyte.d.ts" />` as the first line of `main.js`.

## Share it

1. Raise `version` in `plugin.json`.
2. Zip the plugin's folder.
3. Others press **Add from a .zip** in **Settings, Plugins**. Adding a newer version keeps their settings and saved data.

## When Orbyte changes

`api` stays at `1` for as long as version 1 plugins keep working. New requests and events can appear without changing it. If something ever has to break, `api` goes up, and Orbyte tells people which plugins need an update.
