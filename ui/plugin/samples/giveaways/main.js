// Only this script changes the giveaway. The panel asks for changes by saving "ask".
await orbyte.ready;

const ROLL = 3500; // how long the overlay runs through names before the winner
let give = await orbyte.storage.get('give', null); // { prize, word, subs, ends, late, open, shown, count, last, winners, drawn }
let entries = new Map(await orbyte.storage.get('entries', [])); // "site:person" to [name, 1 for subs, VIPs and mods]
let closing, hiding, telling, roll = [], changed = false, warned = false;

const show = () => orbyte.overlay.send(give?.shown ? { prize: give.prize, word: give.word, subs: give.subs, open: give.open, ends: give.ends, count: give.count, drawn: give.drawn, winner: give.drawn ? give.winners.at(-1) : null, roll } : { prize: null });
const save = async () => {
  await orbyte.storage.set('give', give);
  await show();
};
async function saveEntries() {
  changed = false;
  give.count = entries.size;
  await save();
  try {
    await orbyte.storage.set('entries', [...entries]);
  } catch {
    if (!warned) orbyte.ui.toast('So many entries that they no longer fit on disk. Keep Orbyte open until you draw.');
    warned = true;
  }
}
/* Posts on every site you're live on */
const say = text => orbyte.settings.say && orbyte.chat.say(text, 'live').catch(e => orbyte.ui.toast(`Not posted in chat. ${e.message}`));

function closeLater() {
  clearTimeout(closing);
  if (give?.open && give.ends) closing = setTimeout(close, Math.max(0, give.ends + give.late * 1000 - Date.now()));
}
async function start({ prize, word, subs, mins }) {
  prize = String(prize || '').trim().slice(0, 60);
  word = String(word || '').trim().split(/\s+/)[0].slice(0, 20) || '!enter';
  if (!prize) return orbyte.ui.toast('Say what people can win first');
  if (give?.open) return orbyte.ui.toast('Close the giveaway that\'s running first');
  mins = Math.min(120, Math.max(0, Number(mins) || 0));
  // Viewers behind on Rewind Delay see it late, so they get that much longer.
  const late = (await orbyte.stream.info()).delay || 0;
  clearTimeout(hiding);
  clearTimeout(telling);
  entries = new Map();
  roll = [];
  warned = false;
  give = { prize, word, subs: !!subs, ends: mins ? Date.now() + mins * 60000 : 0, late, open: true, shown: true, count: 0, last: '', winners: [], drawn: 0 };
  closeLater();
  await saveEntries();
  await say(`Giveaway: ${prize}! Type ${word} in chat to enter${give.subs ? ' (subs, VIPs and mods)' : ''}.`);
}
async function close() {
  if (!give?.open) return;
  clearTimeout(closing);
  give.open = false;
  await saveEntries();
}

/* A fair number from 0 up to, not including, n */
function random(n) {
  const most = Math.floor(2 ** 32 / n) * n, a = new Uint32Array(1);
  do crypto.getRandomValues(a); while (a[0] >= most);
  return a[0] % n;
}
async function draw() {
  if (!give || !give.count && !entries.size) return orbyte.ui.toast('Nobody has entered yet');
  if (give.drawn && Date.now() - give.drawn < ROLL) return; // a double press
  await close();
  const left = [...entries].filter(([k]) => !give.winners.some(w => w.key === k));
  if (!left.length) return orbyte.ui.toast('Everyone who entered has been drawn');
  const chances = ([, [, extra]]) => extra ? Math.max(1, Math.round(orbyte.settings.luck)) : 1;
  let n = random(left.reduce((a, e) => a + chances(e), 0));
  const [key, [who]] = left.find(e => (n -= chances(e)) < 0);
  roll = Array.from({ length: 16 }, () => left[random(left.length)][1][0]);
  give.winners.push({ key, who, site: key.split(':')[0], said: '' });
  give.drawn = Date.now();
  give.shown = true;
  hideLater();
  clearTimeout(telling);
  const prize = give.prize;
  telling = setTimeout(() => say(`@${who} won ${prize}! Say something in chat so we know you're here.`), ROLL);
  await save();
}
function hideLater() {
  clearTimeout(hiding);
  hiding = setTimeout(hide, ROLL + orbyte.settings.keep * 1000);
}
function hide() {
  if (!give || give.open) return;
  give.shown = false;
  return save();
}

orbyte.on('chat', async m => {
  if (!give) return;
  const key = `${m.site}:${m.uid || m.who.toLowerCase()}`;
  const won = give.winners.find(w => w.key === key && !w.said);
  if (won && Date.now() - give.drawn > ROLL) { // not before they've been told
    won.said = m.text.slice(0, 100);
    await save();
  }
  if (!give.open || m.text.trim().split(/\s+/)[0].toLowerCase() !== give.word.toLowerCase()) return;
  if (entries.has(key) || give.subs && m.rank < 1) return;
  entries.set(key, [m.who, m.rank > 0 ? 1 : 0]);
  give.last = m.who;
  changed = true;
});
setInterval(() => changed && saveEntries(), 1000);

orbyte.on('action', a => a.id === 'draw' ? draw() : close());

let last = 0;
orbyte.on('storage', async ({ ask }) => {
  if (!ask || ask.at === last) return;
  last = ask.at;
  await orbyte.storage.remove('ask');
  if (ask.do === 'start') await start(ask);
  if (ask.do === 'close') await close();
  if (ask.do === 'draw') await draw();
  if (ask.do === 'hide') await hide();
});

orbyte.on('settings', show);
await orbyte.storage.remove('ask');
closeLater(); // carries on if Orbyte was closed in between
if (give?.shown && give.drawn) hideLater();
await show();
