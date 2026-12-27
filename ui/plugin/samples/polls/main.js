// Only this script changes the poll. The panel asks for changes by saving "ask".
await orbyte.ready;

const wait = ms => new Promise(r => setTimeout(r, ms));
let poll = await orbyte.storage.get('poll', null); // { q, opts: [{ text, n }], mins, ends, late, open, shown }
let votes = new Map(); // who voted for what, so a second vote replaces the first
let closing, hiding, changed = false;

const show = () => orbyte.overlay.send({ poll: poll?.shown ? poll : null });
const save = async () => {
  changed = false;
  await orbyte.storage.set('poll', poll);
  await show();
};

/* Posts on every site you're live on. YouTube cuts messages at 200 characters, so long ones go in parts. */
async function say(...parts) {
  if (!orbyte.settings.say) return;
  const all = parts.join(' ');
  try {
    if (all.length <= 200) return await orbyte.chat.say(all, 'live');
    for (const p of parts) {
      await orbyte.chat.say(p, 'live');
      await wait(1500);
    }
  } catch (e) {
    orbyte.ui.toast(`Not posted in chat. ${e.message}`);
  }
}

async function start(q, opts, mins) {
  q = String(q || '').trim().slice(0, 80);
  opts = opts.map(o => String(o).trim().slice(0, 30)).filter(Boolean).slice(0, 5);
  if (!q || opts.length < 2) return orbyte.ui.toast('A poll needs a question and at least two answers');
  if (poll?.open) return orbyte.ui.toast('End the poll that\'s running first');
  mins = Math.min(60, Math.max(0.5, Number(mins) || 2));
  // Viewers behind on Rewind Delay see the poll late, so they get that much longer.
  const late = (await orbyte.stream.info()).delay || 0;
  votes = new Map();
  poll = { q, opts: opts.map(text => ({ text, n: 0 })), mins, ends: Date.now() + mins * 60000, late, open: true, shown: true };
  clearTimeout(hiding);
  clearTimeout(closing);
  closing = setTimeout(end, mins * 60000 + late * 1000);
  await save();
  await say(`Poll: ${q}`, `Type a number to vote: ${opts.map((o, i) => `${i + 1} = ${o}`).join(', ')}`);
}

async function end() {
  if (!poll?.open) return;
  clearTimeout(closing);
  poll.open = false;
  hideLater();
  await save();
  const all = poll.opts.reduce((a, o) => a + o.n, 0), most = Math.max(...poll.opts.map(o => o.n)), won = poll.opts.filter(o => o.n === most);
  const count = `${all} vote${all === 1 ? '' : 's'}`;
  await say(`Poll closed: ${poll.q}`, !all ? 'Nobody voted.' : won.length > 1 ? `It's a tie between ${won.map(o => o.text).join(' and ')} (${count}).` : `${won[0].text} wins with ${Math.round(most / all * 100)}% of ${count}.`);
}
function hideLater() {
  clearTimeout(hiding);
  hiding = setTimeout(hide, orbyte.settings.keep * 1000);
}
function hide() {
  if (!poll || poll.open) return;
  poll.shown = false;
  return save();
}
const again = () => poll && start(poll.q, poll.opts.map(o => o.text), poll.mins);

orbyte.on('chat', m => {
  if (!poll?.open) return;
  // Some Twitch chat add-ons end a repeated message with an invisible character.
  const n = Number(/^(?:!vote\s+)?#?([1-9])$/i.exec(m.text.replace(/[\s\u{E0000}-\u{E007F}]+$/u, '').trim())?.[1]) - 1;
  if (!poll.opts[n]) return;
  const who = `${m.site}:${m.uid || m.who.toLowerCase()}`, was = votes.get(who);
  if (was === n) return;
  if (was !== undefined) poll.opts[was].n--;
  poll.opts[n].n++;
  votes.set(who, n);
  changed = true;
});
// A busy chat can send hundreds of votes a second, so they're shown twice a second at most.
setInterval(() => changed && save(), 500);

orbyte.commands.on('!poll', { who: 'mods' }, m => {
  if (!orbyte.settings.mods) return;
  const [q, ...opts] = m.args.join(' ').split('|');
  return start(q, opts, 2);
});
orbyte.commands.on('!endpoll', { who: 'mods' }, () => orbyte.settings.mods && end());
orbyte.on('action', a => a.id === 'end' ? end() : again());

let last = 0;
orbyte.on('storage', async ({ ask }) => {
  if (!ask || ask.at === last) return;
  last = ask.at;
  await orbyte.storage.remove('ask');
  if (ask.do === 'start') await start(ask.q, ask.opts, ask.mins);
  if (ask.do === 'end') await end();
  if (ask.do === 'hide') await hide();
});

orbyte.on('settings', show);
await orbyte.storage.remove('ask');
// Orbyte closed during a poll. Who voted for what is gone, so it ends here with the votes it had.
if (poll?.open) {
  poll.open = false;
  await save();
}
if (poll?.shown) hideLater();
await show();
