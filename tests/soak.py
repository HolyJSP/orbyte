"""A long stream in fast forward. Fails if memory keeps growing after the first hours.

    cargo build --release -p orbyte-core --example standin
    python3 tests/soak.py            (Linux; the window needs playwright)
"""
import asyncio, functools, http.server, json, pathlib, subprocess, sys, threading, time
from playwright.async_api import async_playwright

HERE = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(HERE / "tests"))
from standin import ACC, BIN, BOOT, SET, T0  # the same made-up streamer

WORDS = "gg nice ace clutch lol that was insane what a round !rank".split()


def engine():
    """Two days of chat through the stand-in, and the memory of the real program."""
    p = subprocess.Popen([BIN], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    threading.Thread(target=lambda: [None for _ in p.stdout], daemon=True).start()
    say = lambda o: p.stdin.write(json.dumps(o) + "\n")
    say({"set": SET, "kept": {}, "emotes": {}})
    now, k, mb = T0, 0, []
    for _ in range(6):
        for _ in range(40_000):
            k, now = k + 1, now + 720
            say({"now": now, "m": {"t": "line", "site": "twitch", "who": f"v{k % 9973}", "uid": "1", "text": " ".join(WORDS[(k * 7 + j) % len(WORDS)] for j in range(3 + k % 6)), "id": f"m{k}", "rank": 0, "bd": [], "em": ""}})
            if k % 50 == 0:
                say({"now": now, "m": {"t": "activity", "site": "twitch", "kind": ["follow", "sub", "cheer"][k % 3], "who": f"fan{k}", "n": 2}})
            if k % 20 == 0:
                say({"now": now, "tick": True})
        p.stdin.flush()
        time.sleep(1.5)
        mb.append(int(next(l for l in open(f"/proc/{p.pid}/status") if l.startswith("VmRSS")).split()[1]) / 1024)
    p.kill()
    return mb


async def window():
    """120,000 lines through the page: memory after cleaning up, and how much is on it."""
    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a): pass
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=HERE / "ui"))
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    async with async_playwright() as pw:
        b = await pw.chromium.launch(args=["--js-flags=--expose-gc"])
        c = await b.new_context(viewport={"width": 1440, "height": 900})
        await c.add_init_script(BOOT % json.dumps({"saved": {"S": SET | {"actChat": True}, "docks": None}, "accounts": ACC, "version": "x", "updates": False, "commands": SET["cmdText"]}))
        q = await c.new_page()
        await q.goto(f"http://127.0.0.1:{srv.server_port}/")
        await q.wait_for_timeout(1000)
        d = await c.new_cdp_session(q)
        await d.send("Performance.enable")
        out, k = [], 0
        for _ in range(6):
            k = await q.evaluate("""async([k,W])=>{for(let r=0;r<250;r++){for(let i=0;i<80;i++,k++)window.__orbyte({t:'line',site:'twitch',who:'v'+k%9973,uid:'u',color:'#6af',text:Array.from({length:3+k%7},(_,j)=>W[(k*7+j*3)%W.length]).join(' '),id:'m'+k,rank:0,bd:[],em:''});
              if(r%5===0)window.__orbyte({t:'activity',site:'twitch',kind:['follow','sub','cheer','raid'][r%4],who:'fan'+k,n:5});await new Promise(z=>setTimeout(z,4))}await new Promise(z=>setTimeout(z,700));return k}""", [k, WORDS])
            await q.evaluate("window.__raw.length=0;gc()")
            await d.send("HeapProfiler.collectGarbage")
            m = {x["name"]: x["value"] for x in (await d.send("Performance.getMetrics"))["metrics"]}
            out.append((m["JSHeapUsedSize"] / 1e6, int(m["Nodes"]), int(m["JSEventListeners"])))
        await b.close()
    return out


mb, page = engine(), asyncio.run(window())
print("Engine, 48 hours:", " ".join(f"{x:.1f}" for x in mb), "MB")
print("Window, 120,000 lines:", " ".join(f"{h:.1f}" for h, _, _ in page), "MB,", page[-1][1], "pieces on the page,", page[-1][2], "listeners")
bad = []
if mb[-1] - mb[1] > 1:
    bad.append("the engine keeps growing")
if page[-1][0] - page[1][0] > 1 or page[-1][1] > page[1][1] * 1.1 or page[-1][2] > page[1][2] + 5:
    bad.append("the window keeps growing")
print("Long stream:", ", ".join(bad) or "OK")
sys.exit(bool(bad))
