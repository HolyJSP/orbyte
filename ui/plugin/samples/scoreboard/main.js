await orbyte.ready;

const START = { a: 'Team A', b: 'Team B', as: 0, bs: 0, am: 0, bm: 0, best: 3, event: '' };
const get = async () => ({ ...START, ...await orbyte.storage.get('m', {}) });
const show = async () => orbyte.overlay.send(await get());

orbyte.on('action', async x => {
  const m = await get();
  if (x.id === 'swap') Object.assign(m, { a: m.b, b: m.a, as: m.bs, bs: m.as, am: m.bm, bm: m.am });
  else m[x.id + 's']++;
  await orbyte.storage.set('m', m);
  await show();
});
orbyte.on('storage', show); // the panel changed it
orbyte.on('settings', show);
await show();
