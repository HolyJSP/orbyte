"""Plays the same stream to the page and to its stand-in, and compares everything they do.

    cargo build --release -p orbyte-core --example standin
    python3 tests/standin.py            (needs playwright)
"""
import asyncio, functools, http.server, json, pathlib, random, subprocess, sys, threading
from playwright.async_api import async_playwright

HERE = pathlib.Path(__file__).resolve().parent.parent
BIN = HERE / "target/release/examples/standin"
T0 = 1_800_000_000_000
F = [0, 0, 100, 100]
CMDS = """# test
!rank, !elo [10s] = {user} is Global, asked {count} times
!so [mods] = Go follow {target}, {args}
!vip [vips, 1m] = hi vip
!sub [subs, 3] = subs only
!all = {list} and {nothing} {user}
!long = """ + "x" * 600 + """
!bad [nope] = never
!rank = twice
every 1 m = Drink water
every 2 = Follow me
block free skins
block b.u.y followers
"""
SET = {
    "scenes": [{"id": f"s{i}", "name": f"Scene {i}", "c": "#6af", "src": [{"id": f"v{i}", "type": "video", "name": "V", "l": F, "v": F, "on": True, "opt": {"path": "x", "end": "scene:s2"}}]} for i in range(4)],
    "scene": "s0", "ch": [{"id": f"c{i}", "name": f"Sound {i}", "v": 80, "k": 1, "ic": "vol", "mic": i == 0, "mute": False, "dev": "x", "only": [None, ["s0", "s1"], ["s2"]][i], "r": {"live": 1, "vod": 1, "rec": 1}, "fx": []} for i in range(3)],
    "welcomed": True, "dockv": 5, "markTw": True, "keys": {}, "plug": {"delay": True, "switcher": True, "bot": True, "chat": True}, "dest": {"twitch": True, "custom": True}, "emotes": True, "auto": 5, "style": "Rewind",
    "rules": [{"app": "cs2.exe", "how": "In front", "to": "s1"}, {"app": "youtube", "how": "In front", "to": "s3"}], "clip": {"secs": 45, "replay": 10, "speed": 1}, "cmdText": CMDS, "guard": {"links": True, "caps": True, "long": True, "repeat": True, "free": 2, "act": 60, "max": 300, "allow": ["clips.twitch.tv", "youtube.com"]}, "letGo": True, "acts": [],
}
ACC = {"clientId": "", "login": "jsp", "signin": True, "stale": False, "kick": 5, "kickName": "jsp", "kickSign": True, "kickBadges": [[1, "https://files.kick.com/1.png"], [3, "https://files.kick.com/3.png"]], "ytSign": True, "ytName": "JSP", "youtube": "", "hasYoutube": False, "hasStreamelements": True,
       "sites": [{"id": "twitch", "kind": "twitch", "name": "Twitch", "url": "rtmps://a", "pic": "l", "has": True}, {"id": "custom", "kind": "custom", "name": "Relay", "url": "rtmp://b", "pic": "l", "has": True}]}
EMOTES = {"t": "emotes", "l": [{"n": "catJAM", "u": "https://cdn.7tv.app/emote/1/2x.webp", "s": "7TV"}, {"n": "RainTime", "u": "https://cdn.7tv.app/emote/2/2x.webp", "s": "7TV", "z": 1}, {"n": "evil", "u": "https://evil.example/x.png", "s": "7TV"}], "b": {"subscriber/12": ["https://static-cdn.jtvnw.net/b/1", "1-Year"], "moderator/1": ["https://static-cdn.jtvnw.net/b/2", "Mod"]}}
BOOT = """window.__raw=[];window.ipc={postMessage:s=>window.__raw.push(s)};window.__hide=false;Object.defineProperty(Document.prototype,'hidden',{get(){return window.__hide}});window.__ORBYTE=%s;"""
SAME = {"chat", "overlay", "emotes", "info", "delay", "record", "clip", "mark", "stream", "stop_replay", "glance", "report_add", "pause"}


def script(seed):
    """What happens during a stream: seconds since the handover, and a message."""
    r = random.Random(seed)
    say = ["hello", "!rank", "!elo x y", "!so @Bob nice", "!vip", "!sub", "!all", "!long", "catJAM  RainTime wow", "RainTime catJAM RainTime", "fr33  sk1ns here", "F R E E S K I N S!!", "buy   followers", "evil Kappa Keepo", "!", "!!", "  !rank", "ünïcode 🎉 catJAM", "a\tb", "", "x" * 700, "!bad", "!so", "see https://evil.example/x", "SKINZ.gg now", "go skinz [dot] com", "https://clips.twitch.tv/a", "m.youtube.com/x evil.net", "WHAT WAS THAT SHOT", "cs2.exe 1.5/2", "hello", "hello", "Ünï.com ß.de/"]
    out, ids, t = [], [], 0.0
    for i in range(260):
        t += r.choice([0.05, 0.2, 0.7, 1.5, 4, 9])
        k = r.random()
        who = r.choice(["ann", "Bob", "Nightbot", "cat", "dave", "{list}"])
        if k < .45:
            text = r.choice(say); rank = r.choice([0, 0, 0, 1, 2, 3])
            m = {"t": "line", "site": "twitch", "who": who, "text": text, "id": f"t{i}", "uid": str(len(who)), "em": "25:5-9/30:11-15,0-3" if "Kappa" in text else r.choice(["", "1:0-1", "bad", "2:99-120"]), "bd": r.choice([[], [["subscriber", "12", "14"]], [["moderator", "1", ""], ["vip", "1", ""], ["turbo", "1", ""], ["premium", "1", ""], ["staff", "1", ""]], [["nothing", "1", ""]]]), "color": "#fff", "first": False, "safe": rank == 3, "rank": rank, "at": T0 + int(t * 1000)}
            ids.append(("t", f"t{i}", m["uid"]))
        elif k < .6:
            site = r.choice(["kick", "youtube"])
            m = {"t": "line", "site": site, "who": who, "text": r.choice(say), "id": f"k{i}", "uid": "9", "rank": r.choice([0, 1, 3])}
            if site == "kick":
                m |= {"em": r.choice([[], [["catJAM", "https://files.kick.com/e/1"], ["wow", "https://nope/2"]]]), "bd": r.choice([[], [["subscriber", r.choice([0, 1, 2, 5])]], [["og", ""]]])}
                ids.append(("k", f"k{i}", ""))
        elif k < .63 and ids:
            a = r.choice(ids)
            m = {"t": "unline", "id": a[1]} if a[0] == "k" else {"t": "clear", "id": a[1]} if r.random() < .6 else {"t": "clear", "uid": a[2]}
        elif k < .78:
            m = {"t": "activity", "site": r.choice(["twitch", "youtube", "kick", "tip"]), "who": r.choice(["ann", "", "z" * 80]), "kind": r.choice(["follow", "sub", "resub", "member", "gift", "cheer", "tip", "superchat", "raid", "redeem", "odd"])}
            m |= r.choice([{}, {"n": 1}, {"n": 5}, {"n": 12345}, {"money": "$5.00", "amount": 5, "cur": "USD"}, {"money": "€2.50", "amount": 2.5, "cur": "EUR", "text": "gg"}, {"tier": 2, "n": 3}, {"what": "Hydrate", "text": "y" * 300}, {"via": "se"}, {"n": 40, "via": "se"}])
        elif k < .84:
            m = {"t": "info", "l": [{"site": "twitch", "live": True, "viewers": r.randint(1, 200), "category": r.choice(["Counter-Strike", "Just Chatting"])}] + r.choice([[], [{"site": "kick", "live": True, "viewers": r.randint(1, 50), "category": "CS2"}], [{"site": "youtube", "error": "no"}]])}
        elif k < .88:
            m = {"t": "front", "exe": r.choice(["cs2.exe", "chrome.exe", "Orbyte.exe", "CS2.EXE"]), "title": r.choice(["YouTube - x", "inbox"])}
        elif k < .95:
            m = {"t": r.choice(["hotkey", "press"]), "a": r.choice(["mute", "scene:s0", "scene:s2", "scene:none", "clip", "mark", "replay", "delay", "live", "record"])}
        elif k < .97:
            m = {"t": "status", "sites": [], "problems": {}, "dropped": r.randint(0, 40) + i, "kbps": r.randint(5000, 6000)}
        else:
            m = r.choice([{"t": "clip", "path": "x.mp4"}, {"t": "clip", "play": True}, {"t": "marks", "l": [{"id": i, "name": "M", "live": {"at": 5}, "rec": None}], "new": i}, {"t": "replaying", "on": r.random() < .5}, {"t": "video_end", "id": "v0"}, {"t": "link", "src": "kick", "ok": True, "note": ""}, {"t": "room", "tags": {"room-id": r.choice(["7", "8"]), "slow": "30"}}])
        out.append((round(t * 1000), m))
    return out


def tidy(v):
    """1 and 1.0 are the same number, and ids made on the spot differ."""
    if isinstance(v, float) and v == int(v): return int(v)
    if isinstance(v, dict): return {k: tidy(x) for k, x in v.items() if x is not None}
    if isinstance(v, list): return [tidy(x) for x in v]
    return v


def differ(a, b, at=""):
    if type(a) is not type(b) and not (isinstance(a, (int, float)) and isinstance(b, (int, float))): return [(at, a, b)]
    if isinstance(a, dict): return [d for k in sorted(set(a) | set(b)) for d in differ(a.get(k), b.get(k), f"{at}.{k}")]
    if isinstance(a, list):
        if len(a) != len(b): return [(at + " length", len(a), len(b))] + [d for i, (x, y) in enumerate(zip(a, b)) for d in differ(x, y, f"{at}[{i}]")][:3]
        return [d for i, (x, y) in enumerate(zip(a, b)) for d in differ(x, y, f"{at}[{i}]")]
    return [] if a == b else [(at, a, b)]


async def new(b, url, boot):
    c = await b.new_context(viewport={"width": 1280, "height": 800}, locale="en-US")
    q = await c.new_page(); errors = []; q.on("pageerror", lambda e: errors.append(str(e)))
    await q.clock.install(time=T0 / 1000 - 100)
    await c.add_init_script(BOOT % json.dumps(boot))
    # Emote pictures come from the sites, and one that can't load turns into its name.
    pic = bytes.fromhex("89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c6360000002000154a24f5d0000000049454e44ae426082")
    await c.route(lambda u: not u.startswith("http://127.0.0.1"), lambda r: r.fulfill(body=pic, content_type="image/png"))
    await q.goto(url); await q.clock.pause_at(T0 / 1000 - 90); await q.clock.run_for(1000)
    return q, errors


async def play(b, url, seed):
    q, errors = await new(b, url, {"saved": {"S": SET, "docks": None}, "accounts": ACC, "version": "x", "updates": False, "commands": None, "plugins": []})
    J, send = q.evaluate, lambda m: q.evaluate("m=>window.__orbyte(m)", m)
    raw = lambda: J("window.__raw.splice(0).map(x=>JSON.parse(x))")
    S = {}
    def learn(l):
        for m in l:
            if m["t"] == "state": S.update(m["s"])
    await send(EMOTES); await send({"t": "status", "sites": [], "problems": {}, "dropped": 3, "kbps": 5000}); await send({"t": "remote", "on": True, "phone": False}); await send({"t": "live", "on": True})
    await send({"t": "line", "site": "twitch", "who": "ann", "text": "!rank", "id": "a", "uid": "3", "em": "", "bd": [], "safe": False, "rank": 0})
    await q.clock.run_for(40_000)
    await J("window.__hide=true"); learn(await raw()); await send({"t": "leave"}); l = await raw(); learn(l)
    left = [m for m in l if m["t"] in ("left", "stay")]
    assert left and left[0]["t"] == "left", left
    kept = left[0]["k"]; before = json.loads(json.dumps(S)); start = await J("Date.now()")
    await send({"t": "unleave"})
    page, feed, now, base = [], [], 0, start
    ev = script(seed); end = ev[-1][0] + 5000; i = 0
    # The page's own seconds and minutes are lined up with the stand-in's.
    while now < end:
        nxt = min(ev[i][0] if i < len(ev) else end, (now // 1000 + 1) * 1000)
        await q.clock.run_for(nxt - now) if nxt > now else None
        now = nxt
        l = await raw(); learn(l); page += [m for m in l if m["t"] in SAME]
        if now % 1000 == 0: feed.append({"now": base + now, "tick": True})
        while i < len(ev) and ev[i][0] <= now:
            m = dict(ev[i][1]); i += 1
            await send(m); feed.append({"now": base + now, "m": m}); l = await raw(); learn(l); page += [m for m in l if m["t"] in SAME]
    await send({"t": "leave"}); l = await raw(); learn(l); k1 = [m for m in l if m["t"] in ("left", "stay")][0].get("k")
    r = subprocess.run([str(BIN)], input="\n".join(json.dumps(x) for x in [{"set": before, "kept": kept, "emotes": EMOTES}] + feed), capture_output=True, text=True)
    assert r.returncode == 0, r.stderr
    res = [json.loads(x) for x in r.stdout.splitlines()]
    mine, S2 = [], json.loads(json.dumps(before))
    for x in res:
        for m in x["out"]:
            if m["t"] == "state": S2.update(m["s"])
            elif m["t"] in SAME: mine.append(m)
    k2 = res[-1]["kept"]
    only = lambda l, f: [m for m in tidy(l) if f(m)]
    bad = []
    for name, f in [("chat", lambda m: m["t"] == "chat"), ("overlay", lambda m: m["t"] == "overlay"), ("the rest", lambda m: m["t"] not in ("chat", "overlay", "glance", "info"))]:
        d = differ(only(page, f), only(mine, f)); print(f"  {name}: {len(only(page, f))} things done, {len(d)} different"); bad += d[:4]
    a, z = [len([m for m in l if m["t"] == "info"]) for l in (page, mine)]; print(f"  viewer checks: {a} and {z}"); bad += [("info", a, z)] if abs(a - z) > 1 else []
    def calm(S):
        S = {k: tidy(S.get(k)) for k in ("scene", "ch", "acts", "recap", "cmdText")}
        for x in S["acts"]: x.pop("id", None)
        return S
    def still(k):
        k = tidy({x: k[x] for x in ("folks", "uses", "waits", "delay", "ch", "cid", "info", "hist", "room", "modes", "marks", "links", "replaying")})
        for x in k["ch"]: x.pop("aid", None); x.pop("safe", None)
        return k
    d = differ(calm(S), calm(S2)); 
    # The minute a report is brought up to date can fall a second apart.
    d = [x for x in d if x[0].split("[")[0] not in (".recap.seen", ".recap.kb", ".recap.top", ".recap.folks")]
    print(f"  settings and report: {len(d)} different"); bad += d[:6]
    d = differ(still(k1), still(k2)); print(f"  handed back: {len(d)} different, {len(k1['ch'])} chat lines"); bad += d[:6]
    # And the page picks up from the stand-in as if it had never been gone.
    p2, e2 = await new(b, url, {"away": True, "saved": {"S": before, "docks": None}, "accounts": ACC, "version": "x", "updates": False, "commands": None, "plugins": []})
    assert json.loads((await p2.evaluate("window.__raw"))[-1])["t"] == "here"
    await p2.clock.run_for(base + now - await p2.evaluate('Date.now()'))
    await p2.evaluate("m=>window.__orbyte(m)", {"t": "kept", "k": k2, "saved": {"S": S2, "docks": None}}); await p2.evaluate("m=>window.__orbyte(m)", EMOTES); await p2.clock.run_for(400)
    shown = "[...document.querySelectorAll('#chat li')].map(l=>l.textContent.replace(/\\s+/g,' ')).slice(-60)"
    c1, c2 = await J(shown), await p2.evaluate(shown); d = differ(c1, c2); print(f"  chat on screen after coming back: {len(c2)} lines, {len(d)} different"); bad += d[:4]
    ok = await p2.evaluate("[document.body.classList.contains('live'),document.querySelectorAll('.toast').length].join()"); print("  live, messages:", ok); bad += [] if ok == "true,0" else [("back", ok, "true,0")]
    await p2.evaluate("window.__raw.length=0"); await p2.evaluate("window.__hide=true"); await p2.evaluate("m=>window.__orbyte(m)", {"t": "leave"}); k3 = [m for m in await p2.evaluate("window.__raw.map(x=>JSON.parse(x))") if m["t"] in ("left", "stay")][0]
    d = differ(still(k2), still(k3["k"])) if k3["t"] == "left" else [("second time", k3, "left")]; print(f"  leaving a second time: {len(d)} different"); bad += d[:4]
    # The stream ended meanwhile: the report still opens.
    p3, e3 = await new(b, url, {"away": True, "saved": {"S": before, "docks": None}, "accounts": ACC, "version": "x", "updates": False, "commands": None, "plugins": [], "back": {"live": None, "rec": None, "marks": []}})
    await p3.clock.run_for(base + now - await p3.evaluate('Date.now()')); await p3.evaluate("m=>window.__orbyte(m)", {"t": "kept", "k": {**k2, "queue": [{"t": "live", "on": False}]}, "saved": {"S": S2, "docks": None}}); await p3.clock.run_for(500)
    x = await p3.evaluate("window.__raw.map(x=>JSON.parse(x)).filter(m=>m.t==='report_add'||m.t==='reports').map(m=>m.t).join()"); print("  ended while away:", x); bad += [] if x == "report_add,reports" else [("report", x, "")]
    bad += [("page error", x, "") for x in errors + e2 + e3]
    for p in (q, p2, p3): await p.context.close()
    return bad


async def main():
    class H(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a): pass
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(H, directory=str(HERE / "ui")))
    threading.Thread(target=s.serve_forever, daemon=True).start()
    failed = 0
    async with async_playwright() as p:
        b = await p.chromium.launch()
        for seed in range(int(sys.argv[1]) if len(sys.argv) > 1 else 3):
            print("stream", seed); bad = await play(b, f"http://127.0.0.1:{s.server_port}/", seed)
            for x in bad: print("   ✗", *[str(y)[:200] for y in x], sep="  ")
            failed += len(bad)
        await b.close()
    print("the same" if not failed else f"{failed} differences"); sys.exit(bool(failed))

if __name__ == "__main__":
    asyncio.run(main())
