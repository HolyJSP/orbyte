await orbyte.ready;

const show = async () => orbyte.overlay.send({ n: await orbyte.storage.get('n', 0) });
const change = async by => {
  await orbyte.storage.set('n', Math.max(0, await orbyte.storage.get('n', 0) + by));
  await show();
};

orbyte.on('action', a => change(a.id === 'add' ? 1 : -1));
orbyte.on('settings', show);
orbyte.on('storage', show); // the panel changed it
orbyte.commands.on('!death', { who: 'mods', wait: 2 }, () => orbyte.settings.mods && change(1));
await show();
