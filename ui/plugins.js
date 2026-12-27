'use strict';
/* Runs plugins. Each page lives in a sandboxed frame that can't see this one; it can only ask for
   things over a private channel, and every request is checked here against what you allowed. */
const PlugHost=(app)=>{
  const BASE='http://plug.localhost',NEED={scenes:'scenes',sources:'sources',audio:'audio',chat:'chat.send',stream:'stream',clips:'clips'}; // the rest need nothing
  const PERM={scenes:['scene','See your scenes and switch between them'],sources:['sources','Show, hide and change the text of sources'],audio:['audio','See, mute and change the volume of your sounds'],'chat.read':['chat','Read chat'],'chat.send':['send','Post in chat as you'],activity:['activity','See follows, subs, tips and raids'],stream:['live',"See whether you're live or recording, and your title"],clips:['clip','Save clips and show replays']};
  let list=[];const frames=new Map(),hidden=document.createElement('div');hidden.id='plugmain';hidden.setAttribute('aria-hidden','true');document.body.append(hidden);
  const get=id=>list.find(p=>p.m?.id===id),wants=m=>[...m.permissions,...m.hosts];
  const mine=id=>app.S.plugins[id]??={on:false,ok:[],set:{}};
  const allowed=m=>wants(m).every(w=>mine(m.id).ok.includes(w));
  const running=p=>!!p?.m&&mine(p.m.id).on&&allowed(p.m);
  const settings=m=>{const s=mine(m.id).set;return Object.fromEntries(m.settings.map(x=>[x.id,x.id in s?s[x.id]:x.value]))};
  const has=(m,perm)=>m.permissions.includes(perm)&&mine(m.id).ok.includes(perm);

  /* one frame per page */
  function frame(p,file,label){const f=document.createElement('iframe'),m=p.m;f.setAttribute('sandbox','allow-scripts');f.referrerPolicy='no-referrer';f.title=label;frames.set(f,m.id);
    if(app.native)f.src=`${BASE}/${m.id}/${file}`;else app.source(m.id,file).then(t=>f.srcdoc=t);return f}
  addEventListener('message',e=>{if(e.data?.orbyte!=='hello')return;const f=[...frames.keys()].find(f=>f.contentWindow===e.source);if(!f)return;const p=get(frames.get(f));if(!running(p))return;
    const c=new MessageChannel();f._port?.close();f._port=c.port1;c.port1.onmessage=x=>ask(p.m.id,c.port1,x.data);
    e.source.postMessage({orbyte:'start',id:p.m.id,settings:settings(p.m),permissions:p.m.permissions,data:p.data,theme:app.theme()},'*',[c.port2])});
  const send=(id,t,d,not)=>frames.forEach((pid,f)=>{if(pid===id&&f._port&&f._port!==not)f._port.postMessage({t,d})});
  /* tell every plugin that's allowed to know */
  function emit(t,d,perm){list.forEach(p=>{if(running(p)&&(!perm||has(p.m,perm)))send(p.m.id,t,d)})}

  const budget=new Map(),said=new Map();
  async function ask(id,port,q){
    if(typeof q?.i!=='number'||typeof q.m!=='string')return;const back=x=>port.postMessage({i:q.i,...x}),p=get(id);
    try{
      if(!running(p))throw Error('This plugin is off');
      const now=Date.now(),b=budget.get(id);if(!b||now-b[0]>1000)budget.set(id,[now,1]);else if(++b[1]>60)throw Error('Too many requests. Keep it under 60 a second.');
      const group=q.m.split('.')[0],perm=NEED[group];if(perm&&!has(p.m,perm))throw Error(`Add "${perm}" to "permissions" in plugin.json to use ${q.m}`);
      const f=Object.hasOwn(API,q.m)&&API[q.m];if(!f)throw Error(`There is no ${q.m}`);
      back({ok:await f(p,port,...(Array.isArray(q.a)?q.a:[]))??null})
    }catch(e){back({error:e.message})}}
  const text=(v,n,what)=>{if(typeof v!=='string'||!v.trim())throw Error(`${what} needs to be text`);return v.slice(0,n)};
  const API={
    ...app.api,
    'chat.say':(p,_,t,site)=>{t=text(t,300,'The message');const a=(said.get(p.m.id)||[]).filter(x=>Date.now()-x<30000);if(a.length>=10)throw Error('Up to 10 messages every 30 seconds');a.push(Date.now());said.set(p.m.id,a);return app.say(t,site)},
    'ui.toast':(p,_,t)=>app.toast(`${p.m.name}: ${text(t,140,'The text')}`),
    'overlay.send':(p,_,m)=>{if(JSON.stringify(m??null).length>1e5)throw Error('That message is too big for an overlay');last.set(p.m.id,m??null);over(p)},
    'storage.set':(p,port,k,v)=>{const next={...p.data,[text(k,100,'The key')]:v===undefined?null:v};if(JSON.stringify(next).length>5e5)throw Error('Storage is full. A plugin can keep up to 500 KB.');p.data=next;keep(p,port)},
    'storage.remove':(p,port,k)=>{const{[k]:_,...rest}=p.data;p.data=rest;keep(p,port)}};
  /* the page that made the change knows already, but its copy is refreshed too */
  const last=new Map(),over=p=>{if(p.m.overlay)app.overlay(p.m.id,{id:p.m.id,settings:settings(p.m),message:last.get(p.m.id)??null})};
  const waiting=new Map();function keep(p){send(p.m.id,'storage',p.data);clearTimeout(waiting.get(p.m.id));waiting.set(p.m.id,setTimeout(()=>app.store(p.m.id,p.data),400))}

  /* start, stop and reload */
  const kill=(id,main)=>frames.forEach((pid,f)=>{if(pid===id&&(!main||f.parentNode===hidden)){f._port?.close();f.remove();frames.delete(f)}});
  function sync(id,again){const p=get(id),on=running(p),dock='plug-'+id;
    if(again||!on)kill(id);if(on)over(p);
    if(on&&p.m.main&&![...frames].some(([f,x])=>x===id&&f.parentNode===hidden))hidden.append(frame(p,'__main',p.m.name));
    app.dock(dock,on&&p.m.panel?{name:p.m.name,icon:app.icon(p.m.icon)?p.m.icon:'plug',make:()=>frame(p,p.m.panel,p.m.name)}:null,again)}
  function update(next){const old=new Map(list.map(p=>[p.dir,p]));list=next.map(p=>{const o=old.get(p.dir);return o&&o.m&&p.m?{...p,data:o.data}:p});
    old.forEach((o,d)=>{if(o.m&&!list.some(p=>p.dir===d&&p.m))sync(o.m.id)});
    list.forEach(p=>{if(!p.m)return;const o=old.get(p.dir);sync(p.m.id,!!o&&o.at!==p.at)})}
  return {update,emit,sync,get,mine,allowed,running,settings,wants,PERM,get list(){return list},
    over:id=>over(get(id)),
    turn(id,on){const p=get(id),s=mine(id);s.on=on;if(on)s.ok=wants(p.m);sync(id);app.save()},
    set(id,k,v){const p=get(id);mine(id).set[k]=v;send(id,'settings',settings(p.m));over(p);app.save()},
    action(id,a){const p=get(id);if(running(p)&&p.m.actions.some(x=>x.id===a))send(id,'action',{id:a})},
    theme(){const t=app.theme();emit('theme',t)},remove(id){kill(id);app.dock('plug-'+id,null);delete app.S.plugins[id];app.save()}}};
