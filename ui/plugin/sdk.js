/* Orbyte plugin helper, version 1. Every plugin page can load it from /sdk.js.
   Guide: docs/PLUGINS.md in the Orbyte source, or Settings, Plugins, Plugin guide. */
(()=>{
'use strict';
const heard={},calls=new Map(),queue=[];let n=0,port=null,done;
const tell=(type,data)=>{for(const f of heard[type]||[])try{const r=f(data);r?.catch?.(e=>console.error(e))}catch(e){console.error(e)}};
const on=(type,f)=>{(heard[type]??=[]).push(f);return()=>{heard[type]=heard[type].filter(x=>x!==f)}};
const call=(method,...args)=>new Promise((ok,no)=>{const m={i:++n,m:method,a:args};calls.set(m.i,[ok,no]);port?port.postMessage(m):queue.push(m)});
const paint=t=>{const s=document.documentElement.style;for(const k in t)s.setProperty('--orbyte-'+k,t[k]);s.colorScheme=t.light?'light':'dark'};
const ready=new Promise(r=>done=r),methods=['scenes.list','scenes.current','scenes.go','sources.list','sources.show','sources.text','audio.list','audio.mute','audio.volume','chat.say','stream.info','clips.save','clips.replay','overlay.send','ui.toast','storage.set','storage.remove'];
const orbyte={version:1,on,ready,settings:{},permissions:[]};
for(const m of methods){const[a,b]=m.split('.');(orbyte[a]??={})[b]=(...x)=>call(m,...x)}
let kept={};
Object.assign(orbyte.storage,{get:async(k,other)=>{await ready;return k in kept?structuredClone(kept[k]):other},all:async()=>{await ready;return structuredClone(kept)}});
/* Chat commands: orbyte.commands.on('!deaths',{who:'mods',wait:5},m=>...) */
const RANK={everyone:0,subs:1,vips:2,mods:3};
orbyte.commands={on:(name,o,f)=>{if(typeof o==='function')[f,o]=[o,{}];const want=String(name).toLowerCase().replace(/^!*/,'!'),low=RANK[o.who||'everyone']??0;let last=0;
  return on('chat',m=>{const[c,...args]=m.text.trim().split(/\s+/);if(c.toLowerCase()!==want||m.rank<low||Date.now()-last<(o.wait||0)*1000)return;last=Date.now();return f({...m,args})})}};
const start=d=>{kept=d.data||{};Object.assign(orbyte,{id:d.id,settings:d.settings,permissions:d.permissions});paint(d.theme);done(orbyte);tell('ready',orbyte)};
if(window.parent!==window){
  addEventListener('message',function first(e){if(e.source!==parent||e.data?.orbyte!=='start'||!e.ports[0])return;removeEventListener('message',first);port=e.ports[0];
    port.onmessage=({data:d})=>{if(d.i){const c=calls.get(d.i);calls.delete(d.i);if(d.error)c?.[1](new Error(d.error));else c?.[0](d.ok);return}
      if(d.t==='theme')paint(d.d);if(d.t==='settings')orbyte.settings=d.d;if(d.t==='storage')kept=d.d;tell(d.t,d.d)};
    start(e.data);queue.splice(0).forEach(m=>port.postMessage(m))});
  parent.postMessage({orbyte:'hello'},'*');
}else if(window.chrome?.webview){ /* an overlay in a scene: it only listens */
  chrome.webview.addEventListener('message',e=>{if(e.data?.settings)orbyte.settings=e.data.settings;if(!orbyte.id){orbyte.id=e.data?.id;done(orbyte)}tell('message',e.data?.message)});
}else console.info('Orbyte: this page is open on its own, so nothing will answer. Turn the plugin on in Orbyte to try it.');
window.orbyte=orbyte;
})();
