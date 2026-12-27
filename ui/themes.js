'use strict';
/* Themes people make: a few colours in a small JSON file. Everything else (hover, borders, text on
   buttons) is worked out here, and checked so it stays readable. */
const Themes=(()=>{
  const COLORS=[['background','Background','Behind everything'],['panel','Panels','Docks and dialogs'],['field','Fields','Inputs, sliders and quiet buttons'],['line','Lines','Borders'],['text','Text',''],['muted','Quiet text','Notes and labels'],['accent','Accent','Selected things and focus'],['button','Main buttons','Start stream'],['live','Live','While you are live'],['warning','Warnings','']];
  const START={midnight:{background:'#050607',panel:'#16181c',field:'#1d2025',line:'#24272d',text:'#f1f2f4',muted:'#a2a7b0',accent:'#2f7bff',button:'#1d5fd6',live:'#d22b4b',warning:'#f5a524'}};
  const MADE=[
    {name:'Paper',author:'Orbyte',base:'midnight',radius:10,font:'Inter',colors:{background:'#dfe3ea',panel:'#fbfcfe',field:'#e9edf3',line:'#cfd6e1',text:'#10151f',muted:'#4c586c',accent:'#1a5fd0',button:'#1a5fd0',live:'#c4213f',warning:'#8a5200'}},
    {name:'Ember',author:'Orbyte',base:'midnight',radius:6,font:'Barlow',colors:{background:'#0d0705',panel:'#1a100c',field:'#2b1b14',line:'#3b261c',text:'#fff3ea',muted:'#c9a994',accent:'#ff7a33',button:'#c2480c',live:'#d92b52',warning:'#ffc04d'}},
    {name:'Contrast',author:'Orbyte',base:'midnight',radius:4,font:'Inter',colors:{background:'#000000',panel:'#000000',field:'#1c1c1c',line:'#8a8a8a',text:'#ffffff',muted:'#dedede',accent:'#5cc8ff',button:'#ffe14a',live:'#ff5c7a',warning:'#ffe14a'}}];
  const hex=/^#[0-9a-f]{6}$/i,rgb=h=>[1,3,5].map(i=>parseInt(h.slice(i,i+2),16)),un=c=>'#'+c.map(v=>Math.round(Math.max(0,Math.min(255,v))).toString(16).padStart(2,'0')).join('');
  const mix=(a,b,t)=>{const x=rgb(a),y=rgb(b);return un(x.map((v,i)=>v+(y[i]-v)*t))};
  const lum=h=>{const[r,g,b]=rgb(h).map(v=>(v/=255)<=.04045?v/12.92:((v+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
  const contrast=(a,b)=>{const x=lum(a),y=lum(b);return(Math.max(x,y)+.05)/(Math.min(x,y)+.05)};
  const on=c=>contrast('#ffffff',c)>=4.5||contrast('#ffffff',c)>=contrast('#0b0d12',c)?'#ffffff':'#0b0d12';
  /* move a colour toward black or white until it can be read on `bg` */
  const readable=(c,bg,want=4.5)=>{const to=lum(bg)>.18?'#000000':'#ffffff';for(let t=0;t<=1;t+=.04){const x=mix(c,to,t);if(contrast(x,bg)>=want)return x}return to};
  const PAIRS=[['text','panel',4.5],['text','background',4.5],['text','field',4.5],['muted','panel',4.5],['muted','background',4.5],['warning','panel',4.5],['accent','panel',3]];
  const check=c=>PAIRS.filter(([a,b,w])=>contrast(c[a],c[b])<w).map(([a,b,w])=>({a,b,want:w,is:contrast(c[a],c[b])}));
  const fix=c=>{const n={...c};for(let i=0;i<3;i++)for(const[a,b,w]of PAIRS)if(contrast(n[a],n[b])<w)n[a]=readable(n[a],n[b],w+.05);return n};
  /* a file or pasted text: say exactly what's wrong */
  function read(text){let t;try{t=typeof text==='string'?JSON.parse(text):text}catch{throw Error("That isn't a theme file. It needs to be JSON.")}
    if(!t||typeof t!=='object'||!t.colors)throw Error('That file has no "colors" in it, so it isn\'t a theme.');
    const colors={...START.midnight};for(const[k,v]of Object.entries(t.colors)){if(!(k in colors))throw Error(`There is no colour called "${k}". Use ${COLORS.map(c=>c[0]).join(', ')}.`);if(typeof v!=='string'||!hex.test(v))throw Error(`"${k}" needs a colour like #2f7bff.`);colors[k]=v.toLowerCase()}
    return{name:String(t.name||'My theme').slice(0,30),author:String(t.author||'').slice(0,40),base:t.base==='control'?'control':'midnight',radius:Math.max(0,Math.min(20,+(t.radius??8)||0)),font:String(t.font||'Inter').replace(/[^\p{L}\p{N} _-]/gu,'').slice(0,40)||'Inter',colors}}
  const write=t=>JSON.stringify({'orbyte-theme':1,name:t.name,author:t.author,base:t.base,radius:t.radius,font:t.font,colors:t.colors},null,2);
  const isLight=t=>lum(t.colors.panel)>.4;
  function vars(t){const c=t.colors,r=t.radius,f=`"${t.font}",Inter,"Segoe UI",system-ui,sans-serif`,light=isLight(t);
    return{'--bg':c.background,'--panel':c.panel,'--fill':c.panel,'--well':light?mix(c.panel,'#ffffff',.6):mix(c.panel,c.background,.72),'--edge':mix(c.line,c.text,light?.1:.06),'--pop':light?'#ffffff':mix(c.panel,'#ffffff',.04),'--in':c.field,'--hov':mix(c.field,c.text,.1),'--line':c.line,'--line2':mix(c.line,c.text,.18),'--text':c.text,'--mut':c.muted,'--acc':c.accent,'--acc-fill':c.button,'--on-acc':on(c.button),'--hot':readable(c.accent,c.panel),'--live':c.live,'--on-live':on(c.live),'--livetx':readable(c.live,c.panel),'--warn':c.warning,'--sel':mix(c.panel,c.accent,light?.16:.26),'--glow':'none','--r':r+'px','--rs':Math.round(r*.75)+'px','--font':f,'--disp':'var(--font)'}}
  const KEYS=Object.keys(vars({colors:START.midnight,radius:8,font:'Inter'}));
  function apply(t){const s=document.documentElement;KEYS.forEach(k=>s.style.removeProperty(k));s.style.colorScheme='';s.classList.toggle('light',!!t&&isLight(t));s.classList.toggle('made',!!t);s.dataset.look=t?t.base:s.dataset.look;if(t){const v=vars(t);for(const k in v)s.style.setProperty(k,v[k]);s.style.colorScheme=isLight(t)?'light':'dark'}}
  return{COLORS,START,MADE,read,write,vars,apply,check,fix,contrast,on,isLight,readable}})();
