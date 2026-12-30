'use strict';
/* Dock engine: a tree of rows, columns and tab groups. Docks are real elements that move between groups, so they keep their state. */
const Docks=(()=>{
  const clone0=x=>JSON.parse(JSON.stringify(x));
  const root=document.getElementById('root'),floatBox=document.getElementById('floats'),drop=document.getElementById('drop'),ghost=document.getElementById('ghost');
  const Z=()=>window.__z||1; // the demo's size setting; the app resizes the whole window instead
  const D={};let T,floats=[],locked=false,flat=false,onchange=()=>{},menu=()=>{},list=()=>{},ic=()=>'',flatOn='scenes',big='';const hid=new Set(); // hidden docks keep their place, so they come back where they were
  const G=(tabs,w=1,active)=>({tabs,w,active:active||tabs[0]}),N=(dir,w,...kids)=>({dir,w,kids});
  const base=()=>N('row',1,N('col',78,N('row',70,G(['preview'],73),N('col',27,G(['scenes'],50),G(['sources'],50))),N('row',30,G(['audio'],60),G(['controls','delay','switcher','bot'],40))),G(['chat'],22));
  const groups=(n=T,o=[])=>{if(!n)return o;n.tabs?o.push(n):n.kids.forEach(k=>groups(k,o));return o};
  const where=id=>groups().find(g=>g.tabs.includes(id));
  const isOpen=id=>!hid.has(id)&&(!!where(id)||floats.some(f=>f.id===id));
  const vis=n=>!!n&&(n.tabs?n.tabs.some(id=>!hid.has(id)):n.kids.some(vis));
  const parentOf=(n,p=T)=>{if(!p||p.tabs)return null;if(p.kids.includes(n))return p;for(const k of p.kids){const r=parentOf(n,k);if(r)return r}return null};
  function prune(n=T){ // drop empty groups and flatten single-child splits
    if(!n||n.tabs)return n&&n.tabs.length?n:null;
    n.kids=n.kids.map(k=>{const w=k.w,r=prune(k);if(r)r.w=w;return r}).filter(Boolean);
    if(!n.kids.length)return null;if(n.kids.length===1){const k=n.kids[0];k.w=n.w;return k}
    n.kids=n.kids.flatMap(k=>{if(k.dir!==n.dir)return[k];const s=k.kids.reduce((a,x)=>a+x.w,0);return k.kids.map(x=>(x.w=x.w/s*k.w,x))});return n}
  function detach(id){const g=where(id);if(g){const i=g.tabs.indexOf(id);g.tabs.splice(i,1);if(g.active===id)g.active=g.tabs[Math.max(0,i-1)]}floats=floats.filter(f=>f.id!==id)}
  function insert(id,g,side){
    if(!g){T=T?N(T.dir==='row'?'row':'row',1,Object.assign(T,{w:75}),G([id],25)):G([id]);return}
    if(side==='mid'){if(!g.tabs.includes(id))g.tabs.push(id);g.active=id;return}
    const dir=side==='left'||side==='right'?'row':'col',first=side==='left'||side==='top',n=G([id]),p=parentOf(g);
    if(p&&p.dir===dir){n.w=g.w=g.w/2;p.kids.splice(p.kids.indexOf(g)+(first?0:1),0,n)}
    else{const w=g.w,copy={...g,w:50};n.w=50;delete g.tabs;delete g.active;g.dir=dir;g.w=w;g.kids=first?[n,copy]:[copy,n]}}
  function move(id,g,side){if(g&&g.tabs.length===1&&g.tabs[0]===id)return;detach(id);insert(id,g,side);T=prune(T);render();pulse(id)}
  function float(id,x,y){const w=Math.min(D[id].fw||340,innerWidth-24),h=Math.min(D[id].fh||380,innerHeight-120);detach(id);T=prune(T);floats.push({id,x:clampN(x??innerWidth/2-w/2,0,innerWidth-w),y:clampN(y??120,44,innerHeight-90),w,h});render()}
  function close(id){hid.delete(id);detach(id);T=prune(T);render()}
  function hide(id,v=!hid.has(id)){v?hid.add(id):hid.delete(id);if(v&&big===id)big='';render();if(!v)pulse(id)}
  function open(id,by){hid.delete(id);if(flat){flatOn=id;return render()}if(!isOpen(id)){const g=by&&where(by)||groups().at(-1);insert(id,g,g?'mid':'')}else{const g=where(id);if(g)g.active=id}render();pulse(id)}
  const clampN=(n,a,b)=>Math.max(a,Math.min(b,n));
  function pulse(id){const e=D[id]?.el;if(e?.isConnected&&!matchMedia('(prefers-reduced-motion: reduce)').matches)e.animate([{opacity:.35},{opacity:1}],{duration:200,easing:'ease-out'})}
  function tabs(g){
    const b=document.createElement('div');b.className='tabs';b.setAttribute('role','tablist');
    g.tabs.forEach(id=>{const t=document.createElement('button');t.className='tab';t.dataset.dock=id;t.setAttribute('role','tab');t.id='tab-'+id;t.setAttribute('aria-selected',g.active===id);t.tabIndex=g.active===id?0:-1;t.setAttribute('aria-controls','dock-'+id);t.innerHTML=ic(D[id].icon,16)+`<span></span>`;t.lastChild.textContent=D[id].name;t.title=D[id].name;b.append(t)});return b}
  function group(g,f){
    const e=document.createElement('section'),own=g;e.className='group';e._g=own;e.style.flex=`${g.w||1} 1 0`;
    if(g.tabs.some(id=>hid.has(id))){const tabs=g.tabs.filter(id=>!hid.has(id));g={...g,tabs,active:tabs.includes(g.active)?g.active:tabs[0]}}
    const hd=document.createElement('div');hd.className='ghead';hd.append(tabs(g));if(D[g.active].tools)hd.append(D[g.active].tools);
    const m=document.createElement('button');m.className='ic';m.dataset.dockmenu=g.active;m.setAttribute('aria-label',D[g.active].name+' options');m.setAttribute('aria-haspopup','menu');m.title='Dock options';m.innerHTML=ic('chev',16);if(!flat)hd.append(m);
    const bd=document.createElement('div');bd.className='gbody';bd.append(D[g.active].el);e.append(hd,bd);return e}
  function build(n){
    if(n.tabs)return group(n);
    const e=document.createElement('div');e.className='split '+n.dir;e.style.flex=`${n.w} 1 0`;
    let last=-1;n.kids.forEach((k,i)=>{if(!vis(k))return;if(last>=0){const g=document.createElement('div');g.className='gut';g.tabIndex=0;g.setAttribute('role','separator');g.setAttribute('aria-orientation',n.dir==='row'?'vertical':'horizontal');g.setAttribute('aria-label','Resize docks');g._n=[n,last,i];e.append(g)}last=i;e.append(build(k))});return e}
  /* Tabs that don't fit: first the others shrink to their icon, then the last ones move into a menu. */
  function fitTabs(b){const T=[...b.querySelectorAll('.tab')],over=()=>b.scrollWidth>b.clientWidth+1;b.querySelector('.tabmore')?.remove();b.classList.remove('tight');T.forEach(t=>t.hidden=false);if(!over())return;b.classList.add('tight');if(!over())return;
    const m=document.createElement('button');m.className='tabmore';b.append(m);const hid=[];for(const t of T.reverse()){if(!over())break;if(t.getAttribute('aria-selected')==='true')continue;t.hidden=true;hid.unshift(t.dataset.dock);m.textContent='+'+hid.length}
    if(!hid.length)return m.remove();const say=hid.map(id=>D[id].name).join(', ');m.title=say;m.setAttribute('aria-label','More docks: '+say);m.setAttribute('aria-haspopup','menu');m.onclick=()=>list(hid,m)}
  const watch=new ResizeObserver(L=>requestAnimationFrame(()=>L.forEach(x=>x.target.isConnected&&fitTabs(x.target))));
  function render(){
    flat=innerWidth<860;document.body.classList.toggle('flat',flat);document.body.classList.toggle('locked',locked);
    const fid=document.activeElement?.id,at=[...document.querySelectorAll('.dock .scroll')].map(e=>[e,e.scrollLeft,e.scrollTop]).filter(x=>x[1]||x[2]); // lists stay where you scrolled them
    if(flat){
      const ids=['scenes','sources','audio','delay','activity','chat','info','bot','switcher',...Object.keys(D).filter(k=>D[k].extra)].filter(k=>!D[k].inside?.());if(!ids.includes(flatOn))flatOn='scenes';
      const top=document.createElement('section');top.className='flatprev';top.append(D.preview.el);
      const g=group({tabs:ids,active:flatOn,w:1}),c=document.createElement('section');c.className='flatctl';c.append(D.controls.el);
      root.replaceChildren(...(hid.has('preview')?[]:[top]),g,c);floatBox.replaceChildren();
    }else{
      root.replaceChildren(...(vis(T)?[build(T)]:[]));if(big&&D[big]&&isOpen(big)){root.replaceChildren(group({tabs:[big],active:big,w:1}))}else big='';if(T&&!vis(T)&&!big)root.innerHTML='<p class="empty big">The preview is hidden. Show it from the bar at the bottom.</p>';if(!T)root.innerHTML='<p class="empty big">All docks are closed. Open them from the Docks menu.</p>';
      floatBox.replaceChildren(...floats.filter(f=>!hid.has(f.id)).map(f=>{const e=group({tabs:[f.id],active:f.id});e.classList.add('float');e.setAttribute('aria-label',D[f.id].name);e._f=f;Object.assign(e.style,{left:f.x+'px',top:f.y+'px',width:f.w+'px',height:f.h+'px'});const r=document.createElement('span');r.className='fgrip';e.append(r);return e}))}
    watch.disconnect();if(!flat)document.querySelectorAll('.group .tabs').forEach(b=>{if(b.children.length>1){fitTabs(b);watch.observe(b)}});
    at.forEach(([e,left,top])=>e.isConnected&&e.scrollTo({left,top,behavior:'instant'}));
    if(fid)document.getElementById(fid)?.focus({preventScroll:true});
    Object.values(D).forEach(d=>d.el.isConnected&&d.shown?.());onchange()}
  /* resize */
  root.addEventListener('pointerdown',e=>{
    const g=e.target.closest('.gut');if(!g)return;e.preventDefault();const[n,h,i]=g._n,a=n.kids[h],b=n.kids[i],ea=g.previousSibling,eb=g.nextSibling,R=n.dir==='row',sz=x=>x.getBoundingClientRect()[R?'width':'height'],s0=sz(ea),tot=s0+sz(eb),w=a.w+b.w,p0=R?e.clientX:e.clientY;
    g.setPointerCapture(e.pointerId);g.classList.add('on');const min=Math.min(120,tot/2-1);
    const mv=v=>{if(!v.buttons)return g.releasePointerCapture(v.pointerId);const s=clampN(s0+(R?v.clientX:v.clientY)-p0,min,tot-min);a.w=w*s/tot;b.w=w-a.w;ea.style.flexGrow=a.w;eb.style.flexGrow=b.w};
    const up=()=>{g.classList.remove('on');g.removeEventListener('pointermove',mv);onchange()};g.addEventListener('pointermove',mv);g.addEventListener('lostpointercapture',up,{once:true})});
  root.addEventListener('dblclick',e=>{const t=e.target.closest('.tab');if(t&&!flat){big=big?'':t.dataset.dock;render()}});
  root.addEventListener('keydown',e=>{const g=e.target.closest('.gut');if(!g)return;const[n,h,i]=g._n,d={ArrowLeft:-1,ArrowUp:-1,ArrowRight:1,ArrowDown:1}[e.key];if(!d)return;e.preventDefault();const a=n.kids[h],b=n.kids[i],w=a.w+b.w;a.w=clampN(a.w+d*w*.04,w*.15,w*.85);b.w=w-a.w;g.previousSibling.style.flexGrow=a.w;g.nextSibling.style.flexGrow=b.w;onchange()});
  /* drag a tab: follow the pointer 1:1, show where it lands */
  document.addEventListener('pointerdown',e=>{
    if(e.button||flat)return;const grip=e.target.closest('.fgrip');
    if(grip){const el=grip.parentNode,f=el._f,x=e.clientX,y=e.clientY,w=f.w,h=f.h;grip.setPointerCapture(e.pointerId);const mv=v=>{if(!v.buttons)return grip.releasePointerCapture(v.pointerId);f.w=clampN(w+v.clientX-x,240,innerWidth);f.h=clampN(h+v.clientY-y,160,innerHeight);el.style.width=f.w+'px';el.style.height=f.h+'px'};grip.addEventListener('pointermove',mv);grip.addEventListener('lostpointercapture',()=>{grip.removeEventListener('pointermove',mv);onchange()},{once:true});return}
    const tab=e.target.closest('.tab');if(!tab||locked)return;const id=tab.dataset.dock,fl=tab.closest('.float'),x0=e.clientX,y0=e.clientY;let on=false,hit=null;
    const mv=v=>{
      if(v.pointerId!==e.pointerId)return;if(!v.buttons)return end(v,true); // let go while another window was in front
      if(!on){if(Math.hypot(v.clientX-x0,v.clientY-y0)<6)return;on=true;ghost.innerHTML=ic(D[id].icon,16)+'<b></b>';ghost.lastChild.textContent=D[id].name;ghost.classList.add('on');document.body.classList.add('dragging');tab.classList.add('lift')}
      if(fl&&fl._f){const f=fl._f;fl.style.transform=`translate(${(v.clientX-x0)/Z()}px,${(v.clientY-y0)/Z()}px)`}
      ghost.style.transform=`translate(${v.clientX/Z()+12}px,${v.clientY/Z()+10}px)`;hit=null;
      const t=document.elementsFromPoint(v.clientX,v.clientY).find(q=>q.classList?.contains('group')&&!q.classList.contains('float'));
      if(t){const r=t.getBoundingClientRect(),px=(v.clientX-r.left)/r.width,py=(v.clientY-r.top)/r.height,near=[['left',px],['right',1-px],['top',py],['bottom',1-py]].sort((a,b)=>a[1]-b[1])[0];
        const side=v.clientY-r.top<38||near[1]>.26?'mid':near[0];hit={g:t._g,side};
        const o=side==='left'?[0,0,.5,1]:side==='right'?[.5,0,.5,1]:side==='top'?[0,0,1,.5]:side==='bottom'?[0,.5,1,.5]:[0,0,1,1];
        Object.assign(drop.style,{left:(r.left+r.width*o[0])/Z()+'px',top:(r.top+r.height*o[1])/Z()+'px',width:r.width*o[2]/Z()+'px',height:r.height*o[3]/Z()+'px'});drop.classList.add('on')}else drop.classList.remove('on')};
    const end=(v,cancel)=>{document.removeEventListener('pointermove',mv);document.removeEventListener('pointerup',up);document.removeEventListener('pointercancel',no);document.removeEventListener('keydown',esc,true);
      ghost.classList.remove('on');drop.classList.remove('on');document.body.classList.remove('dragging');tab.classList.remove('lift');if(fl)fl.style.transform='';if(!on||v.type==='pointermove')return;
      const kill=c=>{c.stopPropagation();c.preventDefault()};addEventListener('click',kill,true);setTimeout(()=>removeEventListener('click',kill,true),0);
      if(cancel)return;if(hit)move(id,hit.g,hit.side);else if(fl){const f=fl._f;f.x=clampN(f.x+(v.clientX-x0)/Z(),0,innerWidth/Z()-80);f.y=clampN(f.y+(v.clientY-y0)/Z(),40,innerHeight/Z()-80);render()}else float(id,v.clientX/Z()-60,v.clientY/Z()-16)};
    const up=v=>v.pointerId===e.pointerId&&end(v),no=v=>end(v,true),esc=v=>{if(v.key==='Escape'){v.stopPropagation();end(v,true)}};
    document.addEventListener('pointermove',mv);document.addEventListener('pointerup',up);document.addEventListener('pointercancel',no);document.addEventListener('keydown',esc,true)});
  function pick(id){if(flat)flatOn=id;else{const g=where(id);if(!g||g.active===id)return;g.active=id}render()}
  document.addEventListener('click',e=>{const t=e.target.closest('.tab');if(t&&t.getAttribute('aria-selected')!=='true')pick(t.dataset.dock);const m=e.target.closest('[data-dockmenu]');if(m)menu(m.dataset.dockmenu,m)});
  document.addEventListener('contextmenu',e=>{const t=e.target.closest('.tab');if(t&&!flat){e.preventDefault();menu(t.dataset.dock,t)}});
  document.addEventListener('keydown',e=>{const t=e.target.closest?.('.tab');if(!t||!/Arrow(Left|Right)/.test(e.key))return;const a=[...t.parentNode.children],n=a[(a.indexOf(t)+(e.key==='ArrowRight'?1:-1)+a.length)%a.length];const id=n.dataset.dock;pick(id);document.getElementById('tab-'+id)?.focus()});
  let rw=innerWidth<860;addEventListener('resize',()=>{const n=innerWidth<860;if(n!==rw){rw=n;render()}});
  return {D,render,open,close,hide,isHid:id=>hid.has(id),float,move,isOpen,where,groups,
    init(o){onchange=o.onchange;menu=o.menu;if(o.list)list=o.list;ic=o.icon;T=o.tree||base();floats=o.floats||[];locked=!!o.locked;(o.hid||[]).forEach(id=>D[id]&&hid.add(id));
      const ok=id=>D[id];groups().forEach(g=>{g.tabs=g.tabs.filter(ok);if(!ok(g.active))g.active=g.tabs[0]});floats=floats.filter(f=>ok(f.id));T=prune(T);render()},
    add(id,d){D[id]=d;d.el.id='dock-'+id;d.el.classList.add('dock');d.el.setAttribute('role','tabpanel');d.el.setAttribute('aria-labelledby','tab-'+id)},
    drop(id){detach(id);T=prune(T);delete D[id];render()},
    reset(){hid.clear();T=base();floats=[];render()},
    /* rows and columns written as [weight, ...tabs] or {dir,w,kids} */
    load(t){const mk=n=>n.kids?N(n.dir,n.w||1,...n.kids.map(mk)):G(n.tabs.filter(k=>D[k]),n.w||1);T=prune(mk(clone0(t)));hid.clear();floats=[];big='';render()},lock(v){locked=v;render()},get locked(){return locked},get flat(){return flat},
    big(id){big=big===id?'':id;render()},isBig:id=>big===id,
    dump:()=>({tree:T,floats,locked,hid:[...hid]})};
})();
