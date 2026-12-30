# Speed log

What was tried, what it did, and whether it stayed. Read this before trying to make something faster. Measured on Linux with two processor cores and no graphics card, so compare the change and not the exact number.

Run the timings with `cargo run --release -p orbyte-core --example bench` and `--example bench2`.

| Version | Idea | Before | After | Kept |
|---|---|---|---|---|
| 0.20 | Draw chat once a frame | 548 ms for 500 lines | 31 ms | Yes |
| 0.20 | Clean a mic's noise once, not per side | 309 µs a block | 165 µs | Yes |
| 0.20 | Send only the settings that changed | 16 KB a fader step | 1.4 KB | Yes |
| 0.20 | Work out a scene once, until it changes | 12.4 µs a frame | about 0 | Yes |
| 0.20 | Icons that aren't clipped | 145 ms | 142 ms | No, noise |
| 0.20 | Meters without their own layers | 114 ms | 106 ms | No, noise |
| 0.20 | Lists without the fade at the ends | 490 ms | 478 ms | No, noise |
| 0.22 | Encode mixes that sound the same once | 218 µs a block | 79 µs | Yes |
| 0.22 | Draw a fast chat ten times a second | 903 ms for 200 lines | 275 ms | Yes |
| 0.22 | Pop-ups without their opening animation | 19 ms | 15 ms | No, the browser restyles the page either way |
| 0.22 | Packing pictures, clips, recording | 0.1 to 25 µs | Not tried | Already next to nothing |
| 0.24 | Clip editor and reports, both closed | 0.78% of a core idle, 484 ms for 600 chat lines | 0.79%, 485 ms | Yes, no difference |
| 0.25 | Mini mode while live, chat and meters running | 17.5% of a core, 116 MB page | 1.4%, 85 MB (5.3%, 99 MB with chat open) | Yes |
| 0.25 | One process for overlays of one website | 114 MB for six | 58 MB | Yes |
| 0.25 | No spare browser process | 331 MB | 330 MB | No, no difference |
| 0.25 | Capture exactly as often as the stream | Twice as often | Not tried | No, a game at 100 fps on a 240 Hz screen would give 48 pictures a second |
| 0.26 | Engine draws the sound meters | 15.9% of a core live | 10.1% | Yes |
| 0.26 | Remove the hidden window's parts in mini mode | 90 MB page | 89 MB | No, no difference |
| 0.26 | Reused encoder views, no extra copy of captures, covered sources skipped, partial window updates, one browser, camera size, resting sound | Not measured: needs a Windows PC with a graphics card | | Yes, by reading the code |
| 0.26 | Chat and bot without a browser page | About 90 MB page plus the browser itself | Not built | Later: plugins need the page, and it means writing chat, bot and reports again |
| 0.27 | Close the window's browser behind a game | About 235 MB: page, graphics and helpers | Under 9 MB for the stand-in, after 20,000 chat lines | Yes |
| 0.27 | Chat and bot in the engine | See 0.26 | Same behavior in 12 random streams, checked by `tests/standin.py` | Yes, this is what makes closing possible |
| 0.28 | In view with a game in front, 2 chat messages a second: no slide-in | 21% of a core | 8% | Yes |
| 0.28 | The same, and no pulsing dot | 8% | 5% | Yes |
| 0.28 | The same, lists without a picture of their own | 141 MB | 123 MB | Yes |
| 0.28 | Browser settings for less memory (smaller scripts, one raster thread, low-end mode) | 145 MB | 139 to 166 MB | No, most made it worse |
| 0.28 | Lay out only the chat lines in view | 132 MB | 133 MB | No, no difference |
| 0.28 | For comparison: OBS 30 on the same PC, idle, without a chat dock | 48% of a core, 91 MB | | |
| 0.29 | Scale 1440p to 1080p with a 21-point filter | 31.9 dB against a perfect copy | 39.7 dB | Yes. 1440p to 936p went from 29.6 to 40.8, 4K to 1080p from 33.2 to 41.7 |
| 0.29 | The same with 16 points | 31.9 dB | 27.2 dB | No, worse than one point: they don't reach far enough |
| 0.29 | Correct a mic's clock | Up to 160 ms late, then a jump | Within a few ms over 2 hours | Yes |
| 0.29 | Direct NVIDIA and AMD encoding | Not measured: needs a Windows PC with such a card | | Yes, checked against pretend drivers |
| 0.30 | Two-day stream in fast forward, engine | 3.1 MB | 3.1 MB | No change needed. It's a test now |
| 0.30 | 120,000 chat lines in the window | 2.4 MB, flat after the first fill | Same | No change needed. It's a test now |
| 0.30 | Mixing 4 sounds, the slow end (99 of 100) | 0.7 ms of 21.3 | Same | No change needed. It has a budget now |
| 0.30 | Search, box first and list right after, on a PC 4 times slower | 152 to 168 ms slow end, worst 184 | 120 ms, worst 136 | Yes |
| 0.30 | An hour of the same error 60 times a second | 216,000 lines in the log | 720 | Yes |

The 0.28 numbers count only memory that isn't shared with other programs, so they're lower than earlier ones.

Every action in the interface answers in under 20 ms. 200 ms is where people start to notice.
