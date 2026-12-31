# Orbyte

Streaming and recording studio for Windows, written in Rust. MIT licensed. Support: https://discord.gg/CqbzRCGZBA

**Version 0.32.0 is an early test build.** Record something first, then try a real stream.

## Run it

Needs 64-bit Windows 11, or Windows 10 version 2004 or newer.

1. Unzip the whole folder. Keep everything in it together.
2. Open `orbyte.exe`. Windows may warn that it doesn't know the app, because it isn't signed. Choose **More info**, then **Run anyway**.
3. In Orbyte, choose **Help → Test this PC**. A report opens after about a minute.

Recordings go to `Videos\Orbyte`. Settings and the log are in `%APPDATA%\Orbyte`. Stream keys are in Windows Credential Manager.

## Find anything

Press **Ctrl+K**, or **Search** in the top bar, and type what you want: a setting, scene, source or action. It knows other words too, like webcam, bitrate or browser source. Point at any icon to see its name and hotkey.

## What's in the code

| Folder | What it does |
|---|---|
| `core/` | Works on any system and has tests: rewind delay and RTMP (from OBS-InstaDelay), Twitch (from obs-mod-bot), YouTube and Kick sign-in, plugin loading, MP4 recording, audio mixer and effects |
| `app/` | Windows only: window, screen/window/camera capture, drawing (Direct3D 11), H.264, HEVC and AV1 encoding (NVENC, AMF and Media Foundation), sound capture (WASAPI) |
| `vcam/` | The virtual camera: a small DLL that Discord, Zoom and browsers load |
| `ui/` | The interface, the plugin helper and samples, and the guides. Open `ui/index.html` through a local web server to run it as a demo |

The interface is a see-through WebView2 page. The engine draws the live picture underneath it.

## Build it

Double-click `build.bat`. It checks for Rust and Microsoft's C++ build tools, offers to install what's missing, and puts the finished app in `dist\Orbyte`.

| Command | Does |
|---|---|
| `build.bat` | Builds the app and opens its folder |
| `build.bat run` | Builds, then starts Orbyte |
| `build.bat test` | Runs the tests (streaming and recording tests need `ffmpeg`, and are skipped without it) |
| `build.bat zip` | Builds, then makes `dist\Orbyte-windows.zip` to share |
| `build.bat installer` | Also makes `dist\Orbyte-setup.exe` |
| `build.bat release` | Builds everything needed to publish a version (see below) |
| `build.bat clean` | Deletes everything that was built |

## Streaming to several sites

**Settings → Streaming** holds Twitch, YouTube, Kick, TikTok, X, Facebook and any other site that gives you a server and key. Each one gets its own key, its own switch, and the landscape or vertical picture.

Your PC sends a separate copy to each site, so three sites at 6 Mbps need about 18 Mbps of upload. Sites sharing a picture share its bitrate, so Orbyte suggests what the strictest one takes.

## Chat commands

They live in `%APPDATA%\Orbyte\commands.txt`. Edit it in Orbyte (Chat bot dock) or in Notepad; Orbyte notices when you save.

```
!socials, !links = Find me here: (your links)
!so [mods] = Go check out {target}!
!hug [everyone, 10s] = {user} hugs {target}! {count} so far.
every 20m = Enjoying the stream? Hit follow!
block free skins
```

Timed messages (`every`) go to Twitch, YouTube and Kick, on whichever of them you're live and signed in.

You don't have to write that text. In the **Chat bot** dock, the pencil beside a command opens it with its name, reply, who can use it and how long to wait, and shows what chat will see. The plus makes a new one. Saving changes only that command, so your comments and order stay. The starter command `!orbyte` links to Orbyte's own Discord. Make your own `!discord` for yours.

### Chat filters

Also in the **Chat bot** dock. All of them are off until you turn them on.

- **Block links:** any web address, also written like `site (dot) com`. Pick sites that are always allowed, such as `clips.twitch.tv`.
- **Block all caps:** at least 12 letters, most of them capitals.
- **Block long messages:** over 150 to 400 characters.
- **Block repeats:** the same person sending the same message a third time within 30 seconds.

**Filter options** sets who they skip (subs, VIPs or only mods), and whether a caught message is only removed or also gets a timeout. You and your mods are never filtered. They need you to be signed in to the site, and **Test a message** shows what they'd do.

## Stingers

Pick one of the three built in, or load your own WebM or MP4 (first 3 seconds, no sound yet). WebM with transparency looks best. Click the gear beside the transition list.

## Activity and chat

**Settings → Connections** brings follows, subs, bits, raids, tips and chat into Orbyte.

| Connection | Gives you | Needs |
|---|---|---|
| Twitch | Chat, follows, subs, gifts, bits, raids, channel points | Sign in (again, if you signed in before 0.4) |
| StreamElements | Tips, and activity from other sites | Your overlay token or JWT |
| Kick | Chat, subs, gifts, hosts | Your chat number. Unofficial, so it can break |
| YouTube | Chat, Super Chats, members | A free API key and a public stream |

You can post in Twitch, YouTube and Kick chat from Orbyte once you're signed in to each. TikTok, X and Facebook don't let apps read chat, but you can open their chat page in its own window (**Docks**).

## Profiles

For people who stream on their own channel and for an org or a tournament. Each profile has its own sign-ins, stream keys, sites, scenes, sounds, chat commands, hotkeys and dock layout. Plugins, recordings and the phone remote are shared.

- **Switch:** use the colored button at the top right, the same button under Start stream, or a hotkey (Settings, Profiles).
- **Make one:** start from a copy of your scenes, or empty. Sign-ins and stream keys are never copied.
- **While live:** Orbyte asks first. It can end the stream and switch, or end it and go live on the other profile. You get 5 seconds to cancel before it goes live.
- **Ask before going live:** turn this on for a profile to see its name and accounts each time, which catches the wrong channel.

Custom docks and page windows keep separate website sign-ins for each profile. Backups are separate too. Deleting a profile removes its keys and sign-ins from Windows Credential Manager.

**End stream** needs two presses within 4 seconds. A quick double press doesn't count.

## Title and game

The card at the top of Controls holds your stream title and game. Press **Save** (or Enter in the title) and Orbyte changes them on the sites you have switched on and signed in to.

- **Same game everywhere:** pick a game once, and Orbyte finds it on your other sites, even when the name differs, such as Counter-Strike on Twitch and Counter-Strike 2 on Kick. If it isn't sure, it asks instead of guessing. Press a site's badge to check or change it.
- **YouTube** only lets apps set the category, such as Gaming. Set the exact game in YouTube Studio. YouTube shows the first 100 characters of a title.
- **Saved:** both are remembered in each profile and sent again each time you go live. The star keeps title and game pairs you use often, and lists your recent ones.
- If a site refuses the change, its badge shows why, and Save stays on so you can try again.

Sites you stream to with only a stream key can't be changed from here.

## Studio mode

Press the studio button above the preview, or pick the Pro or Tournament layout. The left picture is the scene you're getting ready, and the right one is what viewers see. Nothing you change reaches viewers until you press **Show viewers** (or **Cut**, for no transition). There are hotkeys for both in Settings.

Auto scenes, the phone remote, Stream Deck and plugins change what viewers see directly.

## Sounds per scene

Every sound plays in all scenes unless you say otherwise. In **Add audio**, turn on **Only in this scene**, or use the sound's menu and pick its scenes. It fades out when you go somewhere else. You can add the same mic or app to several scenes with different volume and effects, and there's no limit on how many.

**Give each open app its own fader** swaps Desktop sound for one fader per app. Apps you open later need adding.

**Record each sound on its own track** (Settings, Audio routing) puts the full mix on track 1 and each sound that has Rec on after it, for DaVinci Resolve or Premiere. A sound you add during a recording is only in the mix.

## Copying scenes and sources

- The copy button on the Scenes dock duplicates a scene, with its sources and its sounds.
- **Add a source, Copy from another scene** brings sources over with their place, size, style and settings.
- **Ctrl+C** and **Ctrl+V** work on a selected source too.

## Times in chat and activity

The clock at the top of the **Chat** and **Activity** docks shows or hides times. Each dock remembers its own choice.

- Point at a time to see the full date and seconds.
- The three dots on either dock switch to a 24-hour clock. Orbyte starts with the style your PC uses.
- Activity can show how long ago instead, such as 6 min.

## Installing and updating

`Orbyte-setup.exe` installs Orbyte for you alone, so it doesn't ask for administrator rights. It adds a Start menu shortcut, a desktop one if you want it, and an entry in Windows' Installed apps to remove it. Your scenes and settings stay when you update or uninstall. Until the program is signed with a certificate, Windows may say it doesn't know it.

Orbyte checks for a new version when it opens and every few hours. **Help > Check for updates** checks right away. It shows what's new, and nothing is installed until you say so. Turn the automatic check off in Settings > Backups.

## HTML overlays

**Add a source > Web page or HTML** takes three things:

- **Link:** an overlay from StreamElements, Streamlabs or any other site.
- **HTML file:** a page from your PC, with its styles, scripts, pictures and videos in the same folder. Save it in your editor and it updates in the scene by itself. Text files beside it, such as a score, can be read too. The page can't read anything outside its folder, so give each overlay its own.
- **Paste code:** HTML with CSS and scripts. Start from a lower third, a scrolling banner or a countdown.

Leave the background empty to see through it. Pasted code is kept in `%APPDATA%\Orbyte\overlays`, not in backups, so use a file for anything you want on another PC. Only use overlays you trust: they can reach the internet.

## A quick preview

The preview draws the moment a new picture arrives, up to 60 a second, and rests when nothing changes. Settings > Performance shows the delay from your screen to the preview. Windows adds about one screen refresh before and after that, in every program.

While another app is in front, the preview slows down to leave room for your game. Change **Preview while you play** to 60 if you watch it on a second screen.

## Hiding the preview

Press the eye on the **Preview** dock, use **View > Show the preview**, or set a key in Settings > Hotkeys. The dock stays and says **Preview hidden**. Press **Show it** to bring the picture back. Viewers and recordings aren't affected, and Orbyte stops drawing the preview, which saves graphics power while you play. Turning on studio mode shows the preview again.

## Coming from OBS

**File > Import from OBS** finds your scene collections. You pick what comes over, and OBS itself isn't changed.

- **Scenes:** screens, windows, games, cameras, web pages, pictures, video files, text, colors and groups, with position, cropping, turning, flipping, chroma key and color filters.
- **Sound:** levels, mute, delay, noise removal, gate, compressor, limiter, gain and equalizer. Tracks become the Live, VOD and Rec buttons, and a sound that belongs to some scenes only plays in those.
- **Hotkeys, video settings, transition, browser docks and stream key.** The key goes straight to Windows Credential Manager and is never shown.

A list shows what needs a look. VST plugins, masks, stingers, push to talk and balance don't come over. OBS doesn't save which screen you used in a way Orbyte can match, so screens start on your main one.

### Overlays

Pictures, videos, web overlays and overlay files keep their place, size and cropping. Orbyte reads how big each picture really is, and follows OBS's boxes and groups.

If a file isn't where OBS says, Orbyte looks for the same name in the folder of your scene collection, then your Desktop, Downloads, Documents, Pictures and Videos. Anything it can't find is listed, with **Pick a folder** to look somewhere else, such as another drive. Text size is worked out from the font, so check those.

## Badges in chat

Badges show beside names in chat and in the Chat box source. Sign in to Twitch to see your channel's own badge pictures. Kick and YouTube badges show as icons. Turn them off with the three dots on the Chat dock.

## Delay

Type any delay up to an hour, in seconds or minutes. **Start streams with** sets one from the first second, which is best for tournaments: a long delay added while live takes a while to build. The video waits in memory, about 45 MB for each minute at 6 Mbps.

## Chat tools

- **Emotes:** 7TV, BetterTTV, FrankerFaceZ, Twitch and Kick show as pictures, in the Chat dock and the on-stream chat box. Type part of a name and press Tab to finish it.
- **Mod tools:** point at a message to remove it, time someone out or ban them. Click a name for their messages, account age and follow date, and longer timeouts. The shield button has slow, followers-only, subs-only and emotes-only modes, announcements and clear chat.
- **Chat size**: the text size button at the top of Chat makes messages bigger or smaller without changing the rest of Orbyte. Ctrl and the mouse wheel over the chat does the same.
- **Activity** (follows, subs, tips, raids) shows in the chat, in order and with its time. The Activity tab shows only that. The activity button at the top of the dock picks what shows, pauses alerts, and can give activity its own dock.

After updating, sign in to Twitch and Kick again so the new mod tools are allowed. YouTube and Kick only let apps remove messages, time out and ban.

## Stream info

An optional dock with viewers, followers, title and category from Twitch, YouTube and Kick. Open it from the Docks menu.

## Stream reports

When you end a stream, Orbyte opens a report: average and peak viewers, follows, subs, tips, chat, clips and dropped frames, with a chart of viewers and chat through the stream. Under it are the moments to look back at, your most active chatters and how each game did. Once you have a few, it says how you did against your usual.

Open **Reports** in the top bar to see any of your last 100 streams, or copy one as text. They stay on your PC in `reports.json`, and each profile has its own.

Viewers need a sign-in to Twitch, YouTube or Kick, and are checked about once a minute while you're live. Follows, subs and tips come from the accounts in **Settings → Connections**, and a dash means nothing connected could tell. Tips in different currencies are added up separately.

## Edit and share clips

Open **Clips** in the top bar, or press **Edit** when a clip saves. The editor opens in its own window. Nothing of it runs until then, and closing the window ends all of it.

- **Trim:** drag the ends of the timeline. **I** and **O** set the start and end where you are, **Space** plays, and the arrow keys move one picture at a time.
- **Shape:** keep the original, or make it vertical (1080 × 1920) or square. **Fill** crops, **Cam** puts your webcam on top, and **Whole** shows everything over a blurred copy. Drag the picture to move it.
- **Save edits** makes a new file next to the clip. The original is never changed. Ctrl+Z undoes and Ctrl+S saves.
- **Share:** YouTube uploads from the editor once you're signed in. TikTok and Instagram only take videos from apps they have reviewed, so Orbyte copies your caption, opens their page and shows you the file to drag in.

YouTube keeps uploads private until Google has reviewed the app they came from, which is the app behind your own client ID. Until then, post public videos through YouTube's own page. The editor offers it.

## Custom docks

**Docks, Add a custom dock** puts any page beside your stream:

- **Website:** paste a link, or pick Twitch chat, Twitch activity, Kick chat or YouTube Studio. You sign in on the page itself, and stay signed in. Links need https, except pages on your own PC or home network.
- **HTML code:** paste a small page, with its CSS and scripts.
- **HTML file:** pick a page from your PC. Styles, scripts and pictures in the same folder work too. Change the file, then press **Reload** in the dock's menu.

Right-click the dock's tab to edit, reload or delete it. These docks move, float and tab like the others. The page hides for a moment while a menu or window is over it.

A custom dock can't see or control Orbyte. To make something that can, build a plugin instead. Pop-up windows open in your normal browser, so on sites that sign in with a pop-up, use the site's own user name and password.

## Post to Discord

Settings, Plugins, **Post to Discord**. When you go live, Orbyte posts your title and stream link in one channel of your server. It waits 20 seconds so you can cancel, and posts at most once every 3 hours.

1. In Discord, hover the channel to post in and press its gear, **Edit Channel**.
2. Open **Integrations**, then **Webhooks**, and make a new one.
3. Press **Copy Webhook URL** and paste it in Orbyte.

**Who to notify** can be nobody, @here, @everyone or one role. For a role, paste its ID: turn on Developer Mode in Discord's Settings, Advanced, then right-click the role and pick **Copy Role ID**. Only that choice can notify people, even if a title has @everyone in it.

**Link to use** picks what {link} becomes, the same as Post on X, and can be a link of your own. **Send a test** posts without notifying anyone. **Post now**, also in Controls while this is on, gives you 5 seconds to cancel.

The webhook link stays in Windows Credential Manager on this PC. It's never in your settings file or backups, and Orbyte doesn't show it again. Anyone with it can post in that channel, so if it gets out, delete the webhook in Discord and make a new one.

## Post on X

Settings, Plugins, **Post on X**. **Open it for me** is free: X opens with your post written, and you press Post. The **Open X** button stays until you use it, dismiss it or end the stream. **Post by itself** needs your own X developer app, and X charges that account for each post, more with a link. It waits 20 seconds after you go live so you can cancel, and posts at most once every 3 hours.

To post at any time, live or not, press the Post on X button in Controls (it's there while Post on X is on), or **Post now** in Settings, Connections. This always opens X, so it's free.

**Link to use** picks what {link} becomes: Twitch, YouTube, Kick or a link of your own. Automatic uses the first site you're streaming to. For YouTube, type your channel's @name.

## Layouts

In the Docks menu: Simple, Everyday, Pro and Tournament, or save your own. Tournament offers the **Scoreboard** plugin, with team names, scores and a best-of count.

## Goals, polls and giveaways

Three plugins that come with Orbyte. Add them in **Settings, Plugins**. Each has its own dock, and an overlay: press **Add overlay to this scene** in the plugin list.

- **Goals:** up to four at once, for follows, subs and members, bits, tips, or anything you count yourself. Set where each one starts, since Orbyte only counts what happens while it's open. Renewed subs don't count. Tips count in the currency you choose, and the dock lists any it skipped.
- **Polls:** viewers type a number in Twitch, YouTube or Kick chat, and all sites count together. Each account has one vote, and can change it until the poll ends. Mods can type `!poll Question | First | Second` and `!endpoll`. These are Orbyte's own polls, so they don't need Twitch Affiliate and don't show in Twitch's poll box.
- **Giveaways:** viewers type a word such as `!enter`. Each account goes in once, but someone with accounts on two sites can enter on both. Orbyte draws at random and shows you when the winner answers in chat. Check the rules for giveaways where you live, and on the sites you stream to.

With **Delay** on, polls and timed giveaways stay open longer by the same amount, so viewers who are behind get the full time.

## Alerts and overlays

Add a source and pick **Alerts**, **Chat box**, **Web page** or **Lottie animation**. Overlay links from StreamElements, Streamlabs and others go in as web pages. Desktop sound already includes their sound; if you don't use Desktop sound, add "Alerts and web pages" in the Audio dock.

## Make plugins and themes

- [Plugin guide](ui/docs/PLUGINS.md): small web pages and scripts that add docks, overlays, chat commands and hotkeys. **Settings, Plugins, Make a plugin** writes a working one to start from.
- [Theme guide](ui/docs/THEMES.md): ten colors, a corner size and a font. **Settings, Look and size, New theme** lets you make one by eye.

Both guides also open inside Orbyte.

## HEVC and AV1

**Settings, Video, Format** shows the formats your graphics card can make. They look better at the same bitrate, for YouTube and recordings. Twitch, Kick and the other sites get H.264, so when one of them shares a picture, Orbyte uses H.264 for it.

## Virtual camera

The camera button next to Settings sends your landscape scene to other apps as **Orbyte Camera**. The first time, Windows asks for administrator rights, and Orbyte copies `orbyte-camera.dll` to `Program Files\Orbyte`. It works in 64-bit apps. Remove it in **Settings, Video**.

## Video files

Add one like any other source. It starts from the beginning when its scene comes on, and can loop, stop on the last picture, disappear, or go to another scene. Its sound has its own channel, **Video files**. You don't hear it in your own headset.

## YouTube and Kick sign-in

**Settings, Connections** walks you through it. Both sites want an app you register yourself, so you paste a Client ID and secret once. After that Orbyte fills in the stream key, sets the title when you go live, and can post in chat. For YouTube it also makes the stream's page, as **Unlisted** until you choose otherwise.

Reading Kick chat still uses the number from your channel page, because Kick's official connection needs a web server.

## Templates and keyframes

**Settings, Video** has templates from 720p to 4K. Each sets the size, frame rate, bitrate and a 2 second keyframe together, using what your sites take. **936p 60** is the usual pick for Twitch.

Keyframes can be 1, 2 or 4 seconds apart. Keep 2 unless you only stream to YouTube or record. **Video chip effort** decides how hard the graphics card works on each frame, and **B-frames** make motion look cleaner at the same bitrate on cards that support them.

**Direct encoding** (on by default) speaks to NVIDIA's and AMD's encoders without Windows in between. That's how Orbyte gets a quick first look at each picture and spends more bits where the eye notices. NVIDIA needs driver 531.61 or newer. If anything goes wrong while you're live, Orbyte moves to the Windows way and the stream carries on. If a driver ever takes Orbyte down while starting, it's off the next time and you're told. The code is in `core/src/card/`, where pretend drivers test it. `nv_api.rs` and `amd_api.rs` are made from the makers' own headers with bindgen, and the build stops if a structure has the wrong size.

Pictures that get smaller, like a 1440p game in a 1080p stream, are scaled with a Catmull-Rom filter that looks at every point. **Video chip effort: Light** uses the quick way instead, and so does the preview.

## Keeping usage low

**Settings, Performance** shows what Orbyte itself uses and has a **Lowest usage** preset. By itself, Orbyte:

- stops drawing its window and preview when a game covers it or it's minimized
- slows the preview down while another app is in front
- doesn't redraw a scene when nothing in it changed
- draws the sound meters in its engine, and only updates the parts of the window that changed
- skips sources that something solid covers completely, like a screen behind a full-screen game
- uses the smallest camera mode that still looks sharp at the size you show it
- shares one browser between its window, docks and the clip editor
- lets go of your mic and other sounds while it's covered and you aren't live or recording
- slows its own preview when your graphics card is full. That's **Put my game first**
- pauses web pages and screen captures that aren't in the scene on screen
- stops web pages completely after a minute out of every scene, unless they play alerts. Change it for one page in its **Source settings**
- stops capturing screens, windows and overlays while Orbyte is covered and you aren't live or recording
- runs overlays from the same website in one process
- holds its window still while it's in view and you're in something else, like chat on a second monitor. Chat, viewers and the preview keep updating, but nothing slides or pulses. Point at the window and it's back to normal
- closes its window's browser once a game has covered it for a minute, and opens it again when you come back
- keeps one copy of the finished video for the stream, clips and recording
- turns camera and replay video into pictures on the graphics card, when it can

**While the browser is closed**, the engine does its work: chat commands, blocked words, timed messages, alerts, scene rules, hotkeys, the delay timer and your report. It closes only when nothing needs it. It stays open in studio mode and mini mode, while something is open on screen, and while plugins run. Docks that show a website keep their own page. Turn it off with **Close this window's browser while I play** in **Settings, Performance**.

**Mini mode** turns the window into a small bar that stays on top: time, viewers, scene, mic, clip, mark, chat and end stream. Chat, the bot, alerts and the stream report carry on, and everything else stops being drawn. Open it next to the window buttons or with a hotkey. A game in exclusive fullscreen covers it, so use borderless there.

**Safe drawing** goes back to the older way of drawing. Turn it on if the preview flickers or the sound meters look wrong.

**Test this PC** finds the biggest size your graphics card can make, and turns B-frames on if they work. If a game stutters while you stream, cap its frame rate a little below its top speed first.

## Shape and style

Double-click a source in the preview, or pick it and press the wand in Sources. Any source can have rounded corners, a circle, soft square or hexagon shape, a border, a glow or shadow, opacity, tilt, mirroring, crop, color changes and a soft edge. Cameras, screens, windows and images can also use a green screen. Scenes inside scenes take the shape, border, glow and opacity. Save a look as a quick style to reuse it.

## Editing in the preview

Click a source to get its frame.

| Do this | To |
|---|---|
| Drag it | Move. It lines up with the edges, the middle and other sources. Hold Ctrl to turn that off, or Shift to keep it straight |
| Drag a corner | Resize. Hold Shift to change the shape |
| Drag a side | Trim a camera, game, video or picture. Other sources stretch. Hold Shift to stretch instead |
| Drag the round handle | Tilt. It stops at 45 and 90 degrees. Hold Shift for steps of 15 |
| Press `[` or `]` | Tilt by 1 degree, or 15 with Shift |
| Right-click | Fill the picture, fit inside, center, or undo tilt and trim |

The corner-frame button above the preview shows the safe area. On vertical video, app buttons and captions often cover what's outside it. The exact area differs between apps.

## Sound meters

Blue is comfortable, yellow is loud, and red is close to the limit. The thin line marks the loudest moment of the last second or so. If a sound hits the limit, its volume shows **Too loud** for two seconds.

Every mic has a clock of its own that runs a hair fast or slow. Orbyte watches for that and corrects it, by at most 0.05%, so sound stays in step in long streams.

If your voice and lips don't match, right-click the sound and pick **Delay to match video**, or set **Show it later by** in the camera's Source settings. A delayed camera keeps its pictures in graphics memory: about 125 MB for half a second of 1080p at 30 fps.

Each sound has a bar for the left and one for the right, with dB numbers under them. The yellow part starts at -20 dB and the red at -9. A voice usually sits in the yellow. **Meter options** at the top of the Audio dock switches to one bar, hides the numbers, sets how fast the bars fall, and chooses whether they stay smooth while you're in a game.

## Names, order and size

Double-click any scene, source or sound to rename it, and drag it to move it. **Ctrl +**, **Ctrl -** and **Ctrl 0** change the size of the whole interface. Double-click a dock's name to fill the window with it, and again to go back.

Chat has its own tabs: one per site, your mentions, and any you add with +.

## Twitch VOD sound

In **Settings → Audio routing**, turn off VOD for anything you want live only. Set it before you go live. During a gradual delay change the VOD is silent for a few seconds.

## Hiding the Steam overlay

Steam draws its overlay into the game's own picture, so every way of capturing the game or the screen sees it. In the game's **Source settings**, set **Hide Steam overlay** to **Freeze the game** or to another scene. From Shift+Tab until you close the overlay, that's what your stream, recordings, clips and the preview get. Your game's sound and your mic carry on.

- It goes by Shift+Tab. If you picked other keys for the overlay in Steam, set the **Hide or show the game** hotkey and press that first.
- While you play, Orbyte sees the overlay close however you close it, because the mouse pointer goes away. If you opened it from a game's menu, close it with Shift+Tab or Esc. When it isn't sure, the game stays hidden. **Show the game** at the bottom of the window, or the hotkey, brings it back.
- Steam's pop-ups, such as a friend's message, still show: nothing says they're coming. To keep those out too, turn the overlay off for the game in Steam: **Properties, General, Enable the Steam Overlay while in-game**.
- For a captured screen it works in whatever fills the whole screen.

Nothing is loaded into the game, which matters for anti-cheat. Games imported from OBS have this on, unless **Capture third-party overlays** was on there.

## Clips and replays

F8 saves the last 45 seconds in **Videos, Orbyte, Clips**, named by date and game: `12-29-2026-Counter-Strike 2.mp4`, then `(2)`, `(3)` and so on. The game is the one picked in Controls. If you haven't picked one, it's the title of the captured window you're playing in, and otherwise just "Clip". While Orbyte is open it owns F8, so pick another key in **Settings → Hotkeys** if a game needs it. Ctrl+Alt+X shows viewers the last 10 seconds again, without sound. Change both in **Settings → Clips**.

## Marking moments

Press F7, or **Mark** in Controls, when something good happens while you're live or recording. Orbyte saves the time, so you can find the moment again when you edit.

- **See them:** open **Docks → Marks**. Click one to name it or copy its time, or copy the whole list from the top of the dock.
- **Saved as text:** each recording gets a `marks.txt` file beside it, and each stream gets one in `Videos\Orbyte`. They have their own times, because a moment sits at a different place in each.
- **With a delay:** the stream's time is where viewers see the moment, so it's filled in once they get there. If you remove the delay before then, the mark says viewers didn't see it.
- **On Twitch:** if you're signed in and streaming there, Orbyte also adds a stream marker when viewers reach the moment. Twitch only takes them when **Store past broadcasts** is on. Turn this off in **Settings → Clips**.

Pick another key, or none, in **Settings → Clips** or **Settings → Hotkeys**.

## Phone and Stream Deck

Turn them on in **Settings → Remote**. The phone link works on your own Wi-Fi and isn't encrypted, so don't use it on public Wi-Fi.

## Publishing a version

Do this once:

1. Make a **public** repository on GitHub, such as `HolyJSP/orbyte`. It can be empty: installed copies only read its releases.
2. Run `build.bat release` and type the repository's name. This makes `release.cfg` and your release key.
3. Back up `update-key.txt` somewhere safe and never share it. Without it, installed copies can't update.

For each version, raise the number in `Cargo.toml`, write what's new in `RELEASE-NOTES.txt` and run `build.bat release`. It builds the app, the installer and the signed update, and signs a list of their fingerprints. If you have GitHub's `gh` tool it can publish them too. Otherwise it tells you which six files to add to the release.

The first time, also post `dist\orbyte-key.txt` somewhere other than GitHub, such as your Discord. It's the public half of your key, so it's safe to share. With it in two places, people can tell if one was changed. [Check your download](ui/docs/CHECK-DOWNLOAD.md) has the steps for them.

Copies only update themselves when they were built this way, and only accept updates signed with your key. `build.bat installer` makes just the installer.

## Design rules

Keep these when you add a screen or a plugin panel. They were set with the [Unslop](https://github.com/heydamir/unslop) skill by Damir Sokolovsky (CC BY 4.0) and checked with [Impeccable](https://github.com/pbakaus/impeccable) by Paul Bakaus (Apache 2.0).

- **Red is the tally light.** It only marks what viewers are seeing: the live scene, the live picture and the End stream button. Peaking sound and problems are the exceptions.
- **Blue is for what you do next**: the main button, switches, focus. Anything merely selected gets a small lighter step (`--step`) with a thin rim (`--rim`).
- Never mark a rounded row with a bar down one side. Use a tint, a thin rim or the icon's color.
- Notes sit 8 px under the field they explain, and 12 px above the first card.
- Docks are a raised frame (`--panel`) around a darker inside (`--well`).
- Text is 12, 13, 14, 16 or 18 px (h3 is 14), with 11 for tags. Weight is 400, 500 for labels and 600 for names and titles. Nothing heavier.
- Icons are Lucide, 16 px, and take the color of the words beside them.
- Spacing goes in steps of 4. Controls are 28 or 32 px high.
- Live and recording times use `--mono`, as hours, minutes and seconds.
- Labels, buttons and one-line notes have no period.

## Building

To time the busiest parts of the engine, run `cargo run --release -p orbyte-core --example bench`. [PERF.md](PERF.md) lists what was tried and what it did.

Keep the source outside OneDrive, for example in `C:\orbyte`. A build writes thousands of files, and OneDrive will try to upload them all.

The engine's stand-in for the page is `core/src/standin.rs`. If you change chat, the bot, alerts or the report in `ui/app.js`, change it there too, then run `tests/standin.py`. It plays the same streams to both and shows anything they do differently.

`cargo test --release -p orbyte-core --test budget` fails when mixing sound, planning a scene or packing a picture gets slower or asks for more memory than its budget. `python3 tests/soak.py` runs a two-day stream in fast forward and fails if memory keeps growing.

Everything people read is in US English. `python3 tests/us_english.py` finds what isn't.

## Not done yet

Replay sound, hearing video files in your headset, virtual camera sound, 32-bit camera apps, Twitch Enhanced Broadcasting, and a plugin list you can browse online.

## Other people's work

NVIDIA's Video Codec and AMD's AMF headers (MIT), Lucide icons (ISC), service marks from Simple Icons (they belong to their companies and only say which service is meant), lottie-web (MIT), Inter, Barlow and IBM Plex Mono fonts (OFL 1.1), Fraunhofer FDK AAC (see `FDK-AAC-NOTICE.txt`), RNNoise through nnnoiseless (BSD), and the Rust crates in `Cargo.lock`.
