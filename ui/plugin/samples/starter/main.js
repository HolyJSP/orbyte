// Runs all the time while the plugin is on. Save this file and Orbyte reloads it.
await orbyte.ready;

let waves = await orbyte.storage.get('waves', 0);

async function wave(who) {
  waves++;
  await orbyte.storage.set('waves', waves);           // the panel hears about this
  await orbyte.overlay.send({ who, waves });          // the overlay shows it
}

// !hello in chat, at most once every 5 seconds
orbyte.commands.on('!hello', { wait: 5 }, async m => {
  await wave(m.who);
  await orbyte.chat.say(orbyte.settings.reply.replace('{user}', m.who), m.site);
});

// The hotkey, or the button in the panel
orbyte.on('action', a => { if (a.id === 'wave') wave('The streamer'); });
