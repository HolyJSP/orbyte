await orbyte.ready;

orbyte.on('activity', a => {
  if (a.kind !== 'raid' || a.site !== 'twitch' || a.n < orbyte.settings.least) return;
  const text = orbyte.settings.text.replaceAll('{name}', a.who).replaceAll('{viewers}', a.n);
  orbyte.chat.say(text, 'twitch').catch(e => orbyte.ui.toast(e.message));
});
