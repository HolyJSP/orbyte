// Only this script changes the goals. The panel asks for changes by saving "ask", so a follow that
// arrives while you're typing is never lost.
await orbyte.ready;

const MOST = 4;
let goals = await orbyte.storage.get('goals', []);
let skipped = await orbyte.storage.get('skipped', []); // tips in another currency

const show = () => orbyte.overlay.send({ goals });
const save = async () => {
  await orbyte.storage.set('goals', goals);
  await show();
};
const number = (v, least) => Math.min(1e9, Math.max(least, Math.round((Number(v) || 0) * 100) / 100));

function check(g, quiet) {
  const was = g.done;
  g.done = g.now >= g.target;
  if (!g.done || was || quiet) return;
  orbyte.ui.toast(`Goal reached: ${g.name}`);
  // Not being live is fine here: there's nobody to tell.
  if (orbyte.settings.say) orbyte.chat.say(`Goal reached: ${g.name}! Thank you!`, 'live').catch(() => {});
}
function add(kind, n) {
  const mine = goals.filter(g => g.kind === kind);
  if (!mine.length || !(n > 0)) return;
  for (const g of mine) {
    g.now = number(g.now + n, 0);
    check(g);
  }
  return save();
}

/* "$5.00", "CA$1,000.00", "€5,00" and "50.00 SEK" */
const SIGNS = { $: 'USD', US$: 'USD', '€': 'EUR', '£': 'GBP', CA$: 'CAD', C$: 'CAD', A$: 'AUD', AU$: 'AUD', NZ$: 'NZD', R$: 'BRL', MX$: 'MXN', '¥': 'JPY', 'JP¥': 'JPY', '₹': 'INR', 'zł': 'PLN' };
function money(text) {
  const t = String(text || ''), digits = (/\d[\d.,\s]*/.exec(t)?.[0] || '').replace(/\s/g, '').replace(/[.,]$/, '');
  const sign = t.replace(/[\d.,\s]/g, '');
  const cents = /[.,](\d{1,2})$/.exec(digits);
  const whole = (cents ? digits.slice(0, cents.index) : digits).replace(/[.,]/g, '');
  return { n: Number(`${whole || 0}.${cents ? cents[1] : 0}`), currency: SIGNS[sign] || sign.toUpperCase() };
}

orbyte.on('activity', async a => {
  if (a.kind === 'follow') return add('follows', 1);
  if (a.kind === 'sub' || a.kind === 'member') return add('subs', 1);
  if (a.kind === 'gift') return add('subs', Number(a.n) || 1);
  if (a.kind === 'cheer') return add('bits', Number(a.n));
  if (a.kind !== 'tip' && a.kind !== 'superchat') return;
  const m = money(a.money);
  if (m.currency === orbyte.settings.currency) return add('tips', m.n);
  if (!goals.some(g => g.kind === 'tips')) return;
  skipped = [...skipped, { who: a.who, money: a.money }].slice(-5);
  await orbyte.storage.set('skipped', skipped);
});

orbyte.on('action', () => add('own', 1));

const NAMES = { follows: 'New follows', subs: 'New subs', bits: 'Bits', tips: 'Tips', own: 'Goal' };
let last = 0;
orbyte.on('storage', async ({ ask }) => {
  if (!ask || ask.at === last) return;
  last = ask.at;
  const g = goals.find(g => g.id === ask.id);
  if (ask.do === 'new' && goals.length < MOST && NAMES[ask.kind]) {
    const n = { id: ask.at, kind: ask.kind, name: String(ask.name || '').trim().slice(0, 40) || NAMES[ask.kind], now: number(ask.now, 0), target: number(ask.target, 1) };
    check(n, true);
    goals.push(n);
  }
  if (ask.do === 'set' && g) {
    if (ask.key === 'name') g.name = String(ask.value).trim().slice(0, 40) || NAMES[g.kind];
    if (ask.key === 'now') g.now = number(ask.value, 0);
    if (ask.key === 'target') g.target = number(ask.value, 1);
    check(g, true);
  }
  if (ask.do === 'add' && g) {
    g.now = number(g.now + ask.by, 0);
    check(g);
  }
  if (ask.do === 'remove') goals = goals.filter(x => x !== g);
  if (ask.do === 'forget') await orbyte.storage.set('skipped', skipped = []);
  await orbyte.storage.remove('ask');
  await save();
});

orbyte.on('settings', show);
await orbyte.storage.remove('ask');
await show();
