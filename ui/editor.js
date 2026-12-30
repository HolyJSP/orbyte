/* The clip editor. This file is only read when its window opens, and closing the window ends all of it. */
{
const $=(s,e=document)=>e.querySelector(s),$$=(s,e=document)=>[...e.querySelectorAll(s)];
const esc=s=>String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'})[c]);
const icon=(n,z=16)=>`<svg width="${z}" height="${z}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[n]||''}</svg>`;
const clamp=(v,a,b)=>Math.min(b,Math.max(a,v));
const time=s=>{s=Math.max(0,Math.round(s*10)/10);return `${Math.floor(s/60)}:${(s%60).toFixed(1).padStart(4,'0')}`};
const tell=(a,o={})=>window.ipc?.postMessage(JSON.stringify({t:'desk',a,...o}));
const api=async(p,body)=>{const r=await fetch('api/'+p,body===undefined?{}:{method:'POST',body});if(!r.ok)throw new Error(await r.text()||'That didn\'t work');return r.json()};
const at=n=>'api/clip/'+encodeURIComponent(n);
const B=window.__DESK||{};
for(const k in B.colors||{})document.documentElement.style.setProperty(k,B.colors[k]);

function toast(m,b,f){const e=document.createElement('div');e.innerHTML=`<span>${esc(m)}</span>${b?`<button type="button">${esc(b)}</button>`:''}`;if(b)$('button',e).onclick=()=>{e.remove();f()};$('#toasts').append(e);while($('#toasts').children.length>2)$('#toasts').firstChild.remove();setTimeout(()=>e.remove(),b?8000:5000)}

/* ── The clip that's open, and its edits ── */
const vid=document.createElement('video');vid.playsInline=true;vid.preload='auto';
let LIST=[],C=null,E=null,past=[],busy=null,part=0;
/* where you put your camera last time is the best guess for the next clip */
const kept=(k,v)=>{try{if(v===undefined)return JSON.parse(localStorage.getItem(k));localStorage.setItem(k,JSON.stringify(v))}catch{}return null};
const fresh=()=>({a:0,b:C.secs,shape:'orig',lay:'fill',crop:[{x:.5,y:.5,z:1}],cam:kept('cam')||{x:.12,y:.82,z:4},vol:100,name:''});
const changed=()=>E&&(E.a>.001||E.b<C.secs-.001||E.shape!=='orig'||E.vol!==100);
const SHAPES={orig:['Original'],tall:['Vertical',1080,1920],square:['Square',1080,1080]};
const even=n=>Math.max(16,Math.round(n/2)*2);
const size=()=>E.shape==='orig'?[even(C.w),even(C.h)]:SHAPES[E.shape].slice(1);
const stem=()=>C.name.replace(/\.mp4$/i,'');
const autoName=()=>stem().replace(/ (edit|vertical|square)( \d+)?$/,'')+({tall:' vertical',square:' square'}[E.shape]||' edit');

/* Which piece of the video goes in which part of the picture */
function parts(W,H){if(E.lay==='cam'){const h=Math.round(H*.36/2)*2;return[{r:[0,0,W,h],c:E.cam},{r:[0,h,W,H-h],c:E.crop[0]}]}return[{r:[0,0,W,H],c:E.crop[0]}]}
function cut([, ,w,h],c){const k=w/h,ch=Math.min(C.h,C.w/k)/c.z,cw=ch*k;return[clamp(c.x*C.w-cw/2,0,C.w-cw),clamp(c.y*C.h-ch/2,0,C.h-ch),cw,ch]}
let tiny=null;
/* The preview and the saved file are drawn by this same function, so what you see is what you get */
function paint(x,src,W,H){
  if(E.shape==='orig')return x.drawImage(src,0,0,W,H);
  if(E.lay==='fit'){
    /* shrinking to a few dots and stretching back is a wide, cheap blur */
    tiny||=new OffscreenCanvas(18,32);const t=tiny.getContext('2d'),[a,b,w,h]=cut([0,0,W,H],{x:.5,y:.5,z:1});t.drawImage(src,a,b,w,h,0,0,18,32);x.imageSmoothingQuality='high';x.drawImage(tiny,0,0,W,H);x.fillStyle='rgba(0,0,0,.35)';x.fillRect(0,0,W,H);
    const z=clamp(E.crop[0].z,1,W<H?H/W*C.w/C.h:C.w/C.h),dw=W*z,dh=dw*C.h/C.w,o=clamp((.5-E.crop[0].x)*dw,-(dw-W)/2,(dw-W)/2);return x.drawImage(src,(W-dw)/2+o,(H-dh)/2,dw,dh)}
  for(const p of parts(W,H))x.drawImage(src,...cut(p.r,p.c),...p.r)}

const view=$('#view'),ctx=view.getContext('2d',{alpha:false});
/* No larger than it's shown: less work, same look */
function fit(){if(!C)return;const[W,H]=size(),s=$('#stage'),r=Math.min((s.clientWidth-32)/W,(s.clientHeight-52)/H,1),d=Math.min(devicePixelRatio||1,1/r);view.style.width=W*r+'px';view.style.height=H*r+'px';view.width=even(W*r*d);view.height=even(H*r*d);draw()}
function draw(){if(!C||vid.readyState<2)return;paint(ctx,vid,view.width,view.height);
  if(E.shape!=='orig'&&E.lay==='cam'&&view.matches(':hover,:focus-visible')){const p=parts(view.width,view.height)[part];if(p){ctx.strokeStyle='#8AB8FF';ctx.lineWidth=3;ctx.strokeRect(p.r[0]+1.5,p.r[1]+1.5,p.r[2]-3,p.r[3]-3)}}}

/* ── Playing ── */
let raf=0;
function step(){raf=0;if(vid.currentTime>=E.b-.02){vid.pause();vid.currentTime=E.a}heads();draw();if(!vid.paused)raf=requestAnimationFrame(step)}
function heads(){$('#head').style.left=vid.currentTime/C.secs*100+'%';$('#now').textContent=time(Math.max(0,vid.currentTime-E.a))}
function play(){if(!C||busy)return;if(vid.paused){if(vid.currentTime<E.a-.01||vid.currentTime>=E.b-.05)vid.currentTime=E.a;vid.play().catch(()=>{})}else vid.pause()}
const sign=()=>{const p=vid.paused;$('#play').innerHTML=icon(p?'play':'pause',20);$('#play').setAttribute('aria-label',p?'Play':'Pause')};
vid.addEventListener('play',()=>{sign();raf||=requestAnimationFrame(step)});vid.addEventListener('pause',sign);
vid.addEventListener('seeked',()=>{if(C){heads();draw()}});vid.addEventListener('loadeddata',()=>{if(C){fit();heads()}});
let want=null;
/* dragging asks for far more moments than can be shown, so only the newest counts */
function seek(t){want=clamp(t,0,C.secs-.01);if(!vid.seeking){vid.currentTime=want;want=null}}
vid.addEventListener('seeked',()=>{if(want!=null){vid.currentTime=want;want=null}});

/* ── Trimming ── */
const line=$('#line'),ga=$('#ga'),gb=$('#gb');
function trim(){const a=E.a/C.secs*100,b=E.b/C.secs*100;ga.style.left=a+'%';gb.style.left=b+'%';$('#offa').style.width=a+'%';$('#offb').style.width=100-b+'%';Object.assign($('#keep').style,{left:a+'%',width:b-a+'%'});$('#len').textContent=time(E.b-E.a);
  for(const[g,v]of[[ga,E.a],[gb,E.b]]){g.setAttribute('aria-valuemin',0);g.setAttribute('aria-valuemax',C.secs.toFixed(1));g.setAttribute('aria-valuenow',v.toFixed(1));g.setAttribute('aria-valuetext',time(v))}heads()}
const LEAST=.3;
function setA(t){E.a=clamp(t,0,E.b-LEAST);if(E.a<.05)E.a=0;trim();seek(E.a)}
function setB(t){E.b=clamp(t,E.a+LEAST,C.secs);if(E.b>C.secs-.05)E.b=C.secs;trim();seek(E.b-.03)}
line.addEventListener('pointerdown',e=>{if(!C||busy||e.button)return;e.preventDefault();vid.pause();const g=e.target.closest('.grip'),r=line.getBoundingClientRect(),off=g?e.clientX-(r.left+(g===ga?E.a:E.b)/C.secs*r.width):0,go=e=>{const t=(e.clientX-off-r.left)/r.width*C.secs;g===ga?setA(t):g===gb?setB(t):seek(clamp(t,E.a,E.b))};
  if(g){keep();g.focus({preventScroll:true})}go(e);line.setPointerCapture(e.pointerId);line.onpointermove=go;line.onpointerup=line.onpointercancel=()=>{line.onpointermove=line.onpointerup=line.onpointercancel=null;if(g)done()}});
for(const g of[ga,gb])g.addEventListener('keydown',e=>{const d={ArrowLeft:-.1,ArrowRight:.1,PageDown:-1,PageUp:1}[e.key];if(!d||!C||busy)return;e.preventDefault();e.stopPropagation();keep();g===ga?setA(E.a+d):setB(E.b+d);done()});

/* ── Framing ── */
view.addEventListener('pointerdown',e=>{if(!C||busy||E.shape==='orig'||e.button)return;e.preventDefault();view.focus({preventScroll:true});const r=view.getBoundingClientRect(),W=view.width,H=view.height,P=parts(W,H),y=(e.clientY-r.top)/r.height*H;part=P.findIndex(p=>y>=p.r[1]&&y<p.r[1]+p.r[3]);if(part<0)part=0;zoomer();const p=P[part],[, ,cw,ch]=cut(p.r,p.c);let x0=e.clientX,y0=e.clientY;keep();
  /* start from where it really is, or the first bit of a drag back from an edge would do nothing */
  const[a,b]=cut(p.r,p.c);p.c.x=(a+cw/2)/C.w;p.c.y=(b+ch/2)/C.h;
  view.classList.add('on');view.setPointerCapture(e.pointerId);view.onpointermove=e=>{const k=E.lay==='fit'?1:cw/(p.r[2]/W*r.width)/C.w;if(E.lay==='fit')p.c.x-=(e.clientX-x0)/(r.width*Math.max(1.01,p.c.z));else{p.c.x-=(e.clientX-x0)*k;p.c.y-=(e.clientY-y0)*cw/(p.r[2]/W*r.width)/C.h}hold(p);x0=e.clientX;y0=e.clientY;if(vid.paused)draw()};
  view.onpointerup=view.onpointercancel=()=>{view.onpointermove=view.onpointerup=view.onpointercancel=null;view.classList.remove('on');done()}});
/* never past the edge, so dragging back responds at once */
function hold(p){if(E.lay==='fit'){p.c.x=clamp(p.c.x,0,1);return}const[, ,w,h]=cut(p.r,p.c);p.c.x=clamp(p.c.x,w/2/C.w,1-w/2/C.w);p.c.y=clamp(p.c.y,h/2/C.h,1-h/2/C.h)}
const cur=()=>{const P=parts(view.width,view.height);return P[Math.min(part,P.length-1)]};
function zoom(z){const p=cur();p.c.z=clamp(z,1,8);hold(p);zoomer();draw()}
let wheelT=0;
view.addEventListener('wheel',e=>{if(!C||busy||E.shape==='orig')return;e.preventDefault();if(!wheelT)keep();clearTimeout(wheelT);wheelT=setTimeout(()=>{wheelT=0;done()},300);const r=view.getBoundingClientRect(),y=(e.clientY-r.top)/r.height*view.height,i=parts(view.width,view.height).findIndex(p=>y<p.r[1]+p.r[3]);if(i>=0)part=i;zoom(cur().c.z*Math.exp(-e.deltaY/500))},{passive:false});
view.addEventListener('keydown',e=>{const d={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[e.key];if(!d||!C||busy||E.shape==='orig')return;e.preventDefault();e.stopPropagation();keep();const p=cur();p.c.x+=d[0]*.02;p.c.y+=d[1]*.02;hold(p);done();draw()});
for(const t of['pointerenter','pointerleave','focus','blur'])view.addEventListener(t,()=>draw());

/* ── Undo ── */
function keep(){past.push(JSON.stringify(E));if(past.length>100)past.shift()}
function done(){if(past.at(-1)===JSON.stringify(E))past.pop();if(E.shape!=='orig'&&E.lay==='cam')kept('cam',E.cam);const all=kept('edits')||{};delete all[C.name];if(changed())all[C.name]=E;const k=Object.keys(all);if(k.length>40)delete all[k[0]];kept('edits',all);buttons()}
function undo(){if(!past.length||busy)return;E=JSON.parse(past.pop());side();fit();trim();done()}
function reset(){keep();E=fresh();part=0;side();fit();trim();seek(0);done()}

/* ── The panel on the right ── */
const pick=(k,o,v)=>`<div class="pick" role="group">${o.map(([a,t])=>`<button type="button" data-${k}="${a}" aria-pressed="${a===v}"><i class="o-${a}"></i>${t}</button>`).join('')}</div>`;
const range=(id,a,b,v,l)=>`<input type="range" id="${id}" min="${a}" max="${b}" value="${v}" aria-label="${l}" style="--v:${(v-a)/(b-a)*100}">`;
function side(){const s=$('#side');if(!C){s.innerHTML='';return}
  s.innerHTML=`<div class="f"><span>Shape</span>${pick('shape',[['orig','Original'],['tall','Vertical'],['square','Square']],E.shape)}</div>
  ${E.shape!=='orig'?`<div class="f"><span>Layout</span>${pick('lay',[['fill','Fill'],['cam','Cam'],['fit','Whole']],E.lay)}</div><div class="f"><label for="zoom"><span id="zl">Zoom</span><output id="zv"></output></label>${range('zoom',0,100,0,'Zoom')}</div>`:''}
  ${C.sound?`<div class="f"><label for="vol">Volume<output id="vv">${E.vol}%</output></label>${range('vol',0,200,E.vol,'Volume')}</div>`:''}
  <div class="go"><div class="f"><label for="name">Name</label><input class="t" id="name" maxlength="90" autocomplete="off" spellcheck="false" placeholder="${esc(autoName())}" value="${esc(E.name)}"></div><div id="act" class="to"></div></div>`;
  zoomer();buttons();$('#tip').textContent=E.shape==='orig'?'':E.lay==='cam'?'Drag each part to frame it. Scroll to zoom.':'Drag to frame it. Scroll to zoom.';view.classList.toggle('can',E.shape!=='orig')}
function zoomer(){const r=$('#zoom');if(!r)return;const z=cur().c.z,v=Math.log(z)/Math.log(8)*100;r.value=v;r.style.setProperty('--v',v);$('#zv').textContent=z.toFixed(1)+'×';$('#zl').textContent=E.lay==='cam'?part?'Game zoom':'Cam zoom':'Zoom'}
function buttons(){const a=$('#act');if(!a)return;
  a.innerHTML=busy?`<div class="run" style="--v:${busy.p*100}" role="progressbar" aria-label="Saving" aria-valuenow="${Math.round(busy.p*100)}"><span>Saving ${Math.round(busy.p*100)}%</span><button class="ic" type="button" data-a="stop" aria-label="Stop saving" title="Stop">${icon('x')}</button></div>`
   :`<div style="display:grid;gap:8px"><button class="btn main" type="button" data-a="save" ${changed()?'':'disabled'}>${icon('save',18)}Save edits</button><div class="btn2" style="display:grid;grid-template-columns:1fr 1fr;gap:8px"><button class="btn" type="button" data-a="share">${icon('upload')}Share</button><button class="btn" type="button" data-a="folder">${icon('folder')}Folder</button></div><button class="link" type="button" data-a="reset" ${changed()?'':'disabled'}>Start over</button></div>`}
$('#side').addEventListener('click',e=>{const b=e.target.closest('button');if(!b||!C)return;const d=b.dataset;
  if(busy)return d.a==='stop'?busy.stop():0;
  if(d.shape||d.lay){keep();if(d.shape)E.shape=d.shape;else{E.lay=d.lay;part=0}side();fit();done();return $(`[data-${d.shape?'shape':'lay'}="${d.shape||d.lay}"]`).focus()}
  ({save,share:()=>share(),folder:()=>tell('folder',{name:C.name}),reset})[d.a]?.()});
$('#side').addEventListener('input',e=>{const t=e.target;if(t.id==='name'){E.name=t.value;return done()}if(!t.dataset.on){t.dataset.on=1;keep()}t.style.setProperty('--v',(t.value-t.min)/(t.max-t.min)*100);if(t.id==='vol'){E.vol=+t.value;$('#vv').textContent=E.vol+'%';sound()}if(t.id==='zoom')zoom(8**(t.value/100))});
$('#side').addEventListener('change',e=>{delete e.target.dataset.on;if(e.target.id!=='name')done()});
const sound=()=>{vid.volume=Math.min(1,E.vol/100)};

/* ── Opening ── */
let turn=0;
async function openClip(name){if(busy)return toast('Wait until this one is saved');const n=++turn;vid.pause();$('#state').textContent='';
  let i;try{i=await api('info/'+encodeURIComponent(name))}catch(e){return toast(e.message)}
  if(n!==turn)return;C={...i,name};past=[];part=0;const s=(kept('edits')||{})[name];E={...fresh(),...(s&&s.b<=C.secs+.01?s:{})};
  $('#none').hidden=true;view.hidden=false;$('#bar').classList.remove('off0');vid.src=at(name);sound();side();trim();fit();marks();
  let ok=true;try{ok=(await VideoDecoder.isConfigSupported({codec:C.codec,codedWidth:C.w,codedHeight:C.h})).supported}catch{ok=false}
  if(n===turn&&!ok)$('#state').textContent='This PC can\'t open this video format here. Record clips in H.264 to edit them.';
  film(n)}
function marks(){$$('.clip').forEach(b=>b.dataset.n===C?.name?b.setAttribute('aria-current','true'):b.removeAttribute('aria-current'));$(`.clip[aria-current]`)?.scrollIntoView({block:'nearest'})}

/* small pictures come from one extra video, one at a time */
const small=document.createElement('video');small.muted=true;small.preload='auto';let queue=Promise.resolve();const PIC=new Map();
const shot=(src,t)=>new Promise(r=>{const end=()=>{clearTimeout(k);small.onseeked=small.onerror=small.onloadeddata=null;r(small.readyState>1)},k=setTimeout(end,4000);const go=()=>{small.onseeked=end;small.currentTime=Math.min(t,(small.duration||1)-.05)};small.onerror=end;if(small.getAttribute('src')!==src){small.onloadeddata=go;small.src=src}else go()});
const seen=new IntersectionObserver(l=>l.forEach(x=>{if(!x.isIntersecting)return;seen.unobserve(x.target);const c=x.target,k=c.dataset.k;queue=queue.then(async()=>{if(!c.isConnected)return;let p=PIC.get(k);if(!p&&await shot(at(c.dataset.n),1)){p=new OffscreenCanvas(192,108);const w=small.videoWidth,h=small.videoHeight,s=Math.min(192/w,108/h),o=p.getContext('2d');o.drawImage(small,(192-w*s)/2,(108-h*s)/2,w*s,h*s);PIC.set(k,p)}if(p)c.getContext('2d').drawImage(p,0,0)}).catch(()=>{})}));
async function film(n){const s=$('#strip'),r=line.getBoundingClientRect(),d=devicePixelRatio||1;s.width=r.width*d;s.height=r.height*d;const x=s.getContext('2d'),w=Math.max(24,r.height*d*C.w/C.h),N=Math.min(24,Math.ceil(s.width/w)),W=s.width/N,src=at(C.name);
  const wv=$('#wave');wv.width=s.width;wv.height=s.height;
  if(C.sound)api('wave/'+encodeURIComponent(C.name)).then(p=>{if(n!==turn||!p.length)return;const g=wv.getContext('2d'),h=wv.height;g.fillStyle='rgba(255,255,255,.72)';p.forEach((v,i)=>{const t=Math.max(1,Math.sqrt(v)*h*.42);g.fillRect(i/p.length*wv.width,h-t,Math.max(1,wv.width/p.length-1),t)})}).catch(()=>{});
  queue=queue.then(async()=>{for(let i=0;i<N&&n===turn;i++)if(await shot(src,(i+.5)/N*C.secs)&&n===turn){const k=Math.max(W/C.w,s.height/C.h),cw=W/k,ch=s.height/k;x.drawImage(small,(C.w-cw)/2,(C.h-ch)/2,cw,ch,i*W,0,W+1,s.height);x.fillStyle='rgba(0,0,0,.28)';x.fillRect(i*W,0,W+1,s.height)}}).catch(()=>{})}

const day=t=>{const d=new Date(t),n=new Date();return d.toDateString()===n.toDateString()?'Today '+d.toLocaleTimeString('en-US',{hour:'numeric',minute:'2-digit'}):d.toLocaleDateString('en-US',{month:'short',day:'numeric'})};
/* "Clip 2026-12-29 10.04.12" says less than the time it was made */
const nice=c=>/^(Clip|Replay) \d{4}-\d\d-\d\d \d\d\.\d\d\.\d\d( |$)/.test(c.name.slice(0,-4)+' ')?c.name.slice(0,-4).replace(/ \d{4}-\d\d-\d\d (\d\d)\.(\d\d)\.\d\d/,(m,h,n)=>' at '+new Date(2000,0,1,h,n).toLocaleTimeString('en-US',{hour:'numeric',minute:'2-digit'})):c.name.slice(0,-4);
async function list(go){try{LIST=await api('list')}catch(e){LIST=[];toast(e.message)}
  $('#list').innerHTML=LIST.map(c=>`<button class="clip" type="button" data-n="${esc(c.name)}" title="${esc(c.name)}"><canvas width="192" height="108" data-n="${esc(c.name)}" data-k="${esc(c.name+c.at)}"></canvas><b>${esc(nice(c))}</b><small>${day(c.at)}</small></button>`).join('');$$('#list canvas').forEach(c=>seen.observe(c));
  if(!LIST.length){C=E=null;view.hidden=true;$('#bar').classList.add('off0');side();$('#none').hidden=false;$('#none').innerHTML=`<b>No clips yet</b>Press ${esc(B.key||'your clip key')} while you're live or recording, and the clip shows up here`;return}
  const n=[go,C?.name].find(n=>n&&LIST.some(c=>c.name===n))||LIST[0].name;n===C?.name&&!go?marks():await openClip(n)}
$('#list').addEventListener('click',e=>{const b=e.target.closest('.clip');if(b&&b.dataset.n!==C?.name)openClip(b.dataset.n)});

/* ── Saving: decode, draw, encode, a few pictures at a time ── */
const TRY=[['avc1.640033','prefer-hardware','H.264'],['avc1.640033','no-preference','H.264'],['avc1.4d0033','no-preference','H.264'],['av01.0.13M.08','no-preference','AV1']];
async function bytes(a,n,signal){const out=new Uint8Array(n);let got=0;while(got<n){const r=await fetch(at(C.name),{headers:{Range:`bytes=${a+got}-${a+n-1}`},signal});if(!r.ok)throw new Error('Couldn\'t read the clip');const b=new Uint8Array(await r.arrayBuffer());if(!b.length)throw new Error('Couldn\'t read the clip');out.set(b.subarray(0,n-got),got);got+=b.length}return out}
async function save(){if(busy||!C||!changed())return null;vid.pause();
  const stop=new AbortController();busy={p:0,stop:()=>stop.abort()};buttons();let name=null,dec,enc,err=null;
  try{
    const S=C.samples,us=t=>Math.round(t*1e6),all=S.map(s=>s[2]).sort((a,b)=>a-b);
    /* start and end on a picture, so sound and picture begin together */
    const from=all.findLast(t=>t<=us(E.a)+500)??all[0],to=E.b>=C.secs-.001?Infinity:us(E.b),shown=all.filter(t=>t>=from&&t<to),end=to===Infinity?us(C.secs):to;
    if(!shown.length)throw new Error('There\'s nothing between those two points');
    const last=S.reduce((m,s,i)=>s[2]>=from&&s[2]<to?i:m,0);let first=0;for(let i=0;i<=last;i++){if(S[i][3]&&S[i][2]<=from)first=i}
    const[W,H]=size(),fps=clamp(Math.round((shown.length-1)*1e6/Math.max(1,shown.at(-1)-shown[0]))||60,10,240),own=S.slice(first,last+1).reduce((n,s)=>n+s[1],0)*8e6/Math.max(1e6,S[last][2]-S[first][2]);
    const rate=clamp(Math.max(own*(E.shape==='orig'?1.2:.8),W*H*fps*.09),4e6,40e6);let conf=null,kind='';
    for(const[codec,hw,k]of TRY){const c={codec,width:W,height:H,bitrate:Math.round(rate),framerate:fps,hardwareAcceleration:hw,latencyMode:'quality',...(k==='H.264'?{avc:{format:'avc'}}:{})};if((await VideoEncoder.isConfigSupported(c).catch(()=>({}))).supported){conf=c;kind=k;break}}
    if(!conf)throw new Error('This PC has no video encoder the editor can use');
    let box=[],held=0,tail=Promise.resolve(),out=0,sent=0,begun=false;
    const ship=()=>{if(!box.length)return;const b=new Uint8Array(box.reduce((n,x)=>n+x.byteLength,0));let o=0;for(const x of box){b.set(x instanceof ArrayBuffer?new Uint8Array(x):x,o);o+=x.byteLength}box=[];held=0;sent++;tail=tail.then(()=>err||stop.signal.aborted||api('put',b)).then(()=>sent--,e=>{err||=e})};
    enc=new VideoEncoder({error:e=>err||=e,output(c,m){
      if(!begun){begun=true;const d=new Uint8Array(m.decoderConfig.description||[]),s=m.decoderConfig.colorSpace||{};let t='';d.forEach(b=>t+=String.fromCharCode(b));
        tail=tail.then(()=>api('start',JSON.stringify({clip:C.name,from:from/1e6,to:end/1e6,w:W,h:H,codec:kind,config:btoa(t),gain:E.vol/100,name:E.name.trim()||autoName(),matrix:s.matrix,primaries:s.primaries,transfer:s.transfer,full:s.fullRange}))).then(r=>{name=r.name},e=>{err||=e})}
      const h=new DataView(new ArrayBuffer(13)),b=new Uint8Array(c.byteLength);c.copyTo(b);h.setUint32(0,b.length,true);h.setUint8(4,c.type==='key'?1:0);h.setBigUint64(5,BigInt(c.timestamp),true);box.push(h.buffer,b);held+=b.length;out++;if(held>1<<20)ship();
      busy.p=out/shown.length*.98}});
    enc.configure(conf);
    const cv=new OffscreenCanvas(W,H),x=cv.getContext('2d',{alpha:false});let n=0;
    dec=new VideoDecoder({error:e=>err||=e,output(f){try{if(!err&&f.timestamp>=from&&f.timestamp<to){paint(x,f,W,H);const v=new VideoFrame(cv,{timestamp:f.timestamp-from,duration:f.duration||undefined});enc.encode(v,{keyFrame:n++%(fps*2)===0});v.close()}}catch(e){err||=e}finally{f.close()}}});
    let conf0=atob(C.config),d0=new Uint8Array(conf0.length);for(let i=0;i<d0.length;i++)d0[i]=conf0.charCodeAt(i);
    dec.configure({codec:C.codec,codedWidth:C.w,codedHeight:C.h,...(C.codec.startsWith('av01')?{}:{description:d0}),hardwareAcceleration:'no-preference'});
    const rest=()=>new Promise(r=>setTimeout(r,4)),ok=()=>{stop.signal.throwIfAborted();if(err)throw err};let shownP=-1;
    for(let i=first;i<=last;){
      let j=i,a=S[i][0],b=a+S[i][1];while(j+1<=last&&S[j+1][0]>=b&&S[j+1][0]+S[j+1][1]-a<3<<20&&j-i<60){j++;b=S[j][0]+S[j][1]}
      const d=await bytes(a,b-a,stop.signal);
      for(;i<=j;i++){while(dec.decodeQueueSize>8||enc.encodeQueueSize>6||sent>3){ok();await rest()}ok();dec.decode(new EncodedVideoChunk({type:S[i][3]?'key':'delta',timestamp:S[i][2],data:d.subarray(S[i][0]-a,S[i][0]-a+S[i][1])}))}
      const p=Math.round(busy.p*100);if(p!==shownP){shownP=p;progress(p)}}
    await dec.flush();ok();await enc.flush();ok();ship();await tail;ok();name=(await api('finish','')).name;
  }catch(e){name=null;await api('cancel','').catch(()=>{});if(!stop.signal.aborted)toast(/quota|encod|decod/i.test(e.name+e.message)?'Your graphics card couldn\'t save this. Close other video apps and try again.':e.message)}
  for(const c of[dec,enc])if(c&&c.state!=='closed')c.close();
  busy=null;buttons();if(!name)return null;
  const all=kept('edits')||{};delete all[C.name];kept('edits',all);C.saved=true;await list(name);toast(`Saved as ${name.slice(0,-4)}`,'Show file',()=>tell('folder',{name}));tell('saved',{name});return name}
function progress(p){const r=$('.run');if(r){r.style.setProperty('--v',p);r.setAttribute('aria-valuenow',p);$('span',r).textContent=`Saving ${p}%`}}

/* ── Sharing ── */
const dlg=$('#dlg');let up=null;
async function share(){if(changed()){const n=await save();if(!n)return}
  const tall=C.h>C.w,title=E.name||kept('title')||'';
  dlg.innerHTML=`<h2 id="dt">Share this clip</h2><div class="f"><label for="st">Title or caption</label><textarea class="t" id="st" maxlength="2000" placeholder="1v4 to win the half">${esc(title)}</textarea></div>
  <div class="to">
   <button type="button" data-go="youtube"><span class="pf b-youtube">${brandSvg('youtube')}</span><span><b>YouTube${tall&&C.secs<=180?' Shorts':''}</b><small id="yts">${B.yt?`Uploads to ${esc(B.yt)} from here. YouTube may keep it private at first.`:'Opens YouTube\'s upload page. Sign in to YouTube in Settings to upload from here.'}</small></span></button>
   ${B.yt?`<div class="f" style="margin:0 0 4px 44px;display:flex;gap:8px;align-items:center"><label for="pv" style="margin:0">Who can see it</label><select class="t" id="pv" style="width:auto;height:32px"><option value="public">Everyone</option><option value="unlisted">Anyone with the link</option><option value="private">Only me</option></select></div>`:''}
   <button type="button" data-go="tiktok"><span class="pf b-tiktok">${brandSvg('tiktok')}</span><span><b>TikTok</b><small>Copies your caption, opens the upload page and shows the file to drag in</small></span></button>
   <button type="button" data-go="instagram"><span class="pf b-instagram">${brandSvg('instagram')}</span><span><b>Instagram</b><small>Copies your caption, opens Instagram and shows the file. Press Create there.</small></span></button>
  </div>${tall?'':'<p class="note" style="margin-top:12px">TikTok, Reels and Shorts look best in Vertical. Pick it under Shape first.</p>'}<div class="end"><button class="btn" type="button" data-go="close">Done</button></div>`;
  if($('#pv'))$('#pv').value=kept('pv')||'public';dlg.showModal();$('#st').focus()}
dlg.addEventListener('click',async e=>{if(e.target===dlg)return dlg.close();const b=e.target.closest('[data-go]');if(!b)return;const g=b.dataset.go,t=$('#st').value.trim();if(g==='close')return dlg.close();E.name||kept('title',t);
  if(g==='youtube'&&B.yt){if(up)return tell('upstop');const pv=$('#pv').value;kept('pv',pv);if(!t){$('#st').focus();return toast('Give it a title first')}up=C.name;$('#yts').textContent='Starting. Press again to stop.';return tell('upload',{name:C.name,title:t.split('\n')[0].slice(0,100),about:t,privacy:pv})}
  if(t)try{await navigator.clipboard.writeText(t)}catch{const a=$('#st');a.select();document.execCommand('copy')}
  tell('web',{site:g,name:C.name})});
window.__desk=m=>{
  if(m.t==='clips')list();
  if(m.t==='open')openClip(m.name);
  if(m.t==='live'){B.live=m.on;note()}
  if(m.t==='max')wins(m.on);
  if(m.t==='yt'){B.yt=m.name}
  if(m.t==='toast')toast(m.m);
  if(m.t==='up'){const s=$('#yts');if(m.p!=null){if(s&&dlg.open)s.textContent=`Uploading ${Math.round(m.p*100)}%. Press again to stop.`;else $('#state').textContent=`Uploading ${Math.round(m.p*100)}%`;return}
    up=null;$('#state').textContent='';note();if(s)s.textContent=m.error||(m.id?'Uploaded':'Stopped');if(m.error)return toast(m.error);if(m.id){const link='https://youtu.be/'+m.id;if(m.privacy===m.asked)toast('Uploaded to YouTube','Open it',()=>tell('link',{url:link}));else{toast('Uploaded, but YouTube set it to private','Open it',()=>tell('link',{url:link}));toast('To post it for everyone, use YouTube\'s own page','Open the page',()=>tell('web',{site:'youtube',name:C.name}))}}}};
const note=()=>{if(!up)$('#state').textContent=B.live?'You\'re live. Saving uses some of your graphics card.':''};

/* ── The window ── */
$('#brand').innerHTML='<img src="orbyte-logo.svg" alt="">Clips';
const WP={min:'<path d="M0 5.5h10"/>',max:'<path d="M.5.5h9v9h-9z"/>',back:'<path d="M.5 2.5h7v7h-7zM2.5 2.5v-2h7v7h-2"/>',close:'<path d="M.5.5l9 9M9.5.5l-9 9"/>'},wp=k=>`<svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" aria-hidden="true">${WP[k]}</svg>`;
function wins(on){$('#win').innerHTML=[['min','Minimize'],['max',on?'Restore':'Maximize'],['close','Close']].map(([k,t])=>`<button type="button" tabindex="-1" data-win="${k}" aria-label="${t}" title="${t}">${wp(k==='max'&&on?'back':k)}</button>`).join('')}
wins(!!B.max);
$('#win').addEventListener('click',e=>{const k=e.target.closest('button')?.dataset.win;if(!k)return;if(k==='close'&&(busy||up)&&!confirm(busy?'Your clip is still being saved. Close and lose it?':'Your clip is still uploading. Close and stop it?'))return;tell('win',{w:k})});
{let p=null;const top=$('#top');top.addEventListener('pointerdown',e=>{if(e.clientY<4&&!e.button)return tell('win',{w:'top'});p=e.button||e.target.closest('button')?null:[e.clientX,e.clientY]});addEventListener('pointermove',e=>{if(p&&e.buttons&1&&Math.hypot(e.clientX-p[0],e.clientY-p[1])>3){p=null;tell('win',{w:'move'})}});addEventListener('pointerup',()=>p=null);top.addEventListener('dblclick',e=>e.target.closest('button')||tell('win',{w:'max'}))}
addEventListener('keydown',e=>{if(!C||dlg.open)return;const typing=/^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName)&&e.target.type!=='range';
  if(e.ctrlKey&&!e.shiftKey&&e.key==='z'&&!typing){e.preventDefault();return undo()}if(e.ctrlKey&&e.key==='s'){e.preventDefault();return void save()}
  if(typing||e.ctrlKey||e.altKey||busy)return;const k=e.key.toLowerCase();
  if(k===' '){if(e.target.closest('button')&&e.target.id!=='play'&&!e.target.classList.contains('grip'))return;e.preventDefault();play()}
  else if(k==='i'){keep();setA(vid.currentTime);done()}else if(k==='o'){keep();setB(vid.currentTime);done()}
  else if(k==='arrowleft'||k==='arrowright'){if(e.target.type==='range')return;e.preventDefault();vid.pause();seek(clamp(vid.currentTime+(k==='arrowleft'?-1:1)*(e.shiftKey?1:1/30),E.a,E.b))}});
$('#play').addEventListener('click',play);$('#play').addEventListener('keyup',e=>{if(e.key===' ')e.preventDefault()});
let rt=0;addEventListener('resize',()=>{fit();clearTimeout(rt);rt=setTimeout(()=>C&&film(turn),300)});
sign();note();list(B.open);
}
