'use strict';
/* Small Lottie animations, authored here as data and played with lottie-web (MIT). */
const LOT=(()=>{
  const still=k=>({a:0,k}),E={i:{x:[.32],y:[1]},o:{x:[.23],y:[0]}};
  const anim=(...f)=>({a:1,k:f.map(([t,s],i)=>i<f.length-1?{t,s:[].concat(s),...E}:{t,s:[].concat(s)})});
  const tr={ty:'tr',p:still([0,0]),a:still([0,0]),s:still([100,100]),r:still(0),o:still(100)};
  const el=d=>({ty:'el',p:still([0,0]),s:still([d,d])}),fl=c=>({ty:'fl',c:still([...c,1]),o:still(100)}),st=(c,w)=>({ty:'st',c:still([...c,1]),o:still(100),w:still(w),lc:2,lj:2});
  const path=(v,i,o,c)=>({ty:'sh',ks:still({v,i:i||v.map(()=>[0,0]),o:o||v.map(()=>[0,0]),c})});
  const L=(ind,op,p,shapes,{s=still([100,100]),o=still(100),r=still(0)}={})=>({ddd:0,ind,ty:4,nm:'l'+ind,sr:1,ks:{o,r,p:p.a!=null?p:still([...p,0]),a:still([0,0,0]),s},ao:0,shapes:[{ty:'gr',it:[...shapes,tr]}],ip:0,op,st:0,bm:0});
  const doc=(w,h,op,layers)=>({v:'5.7.0',fr:60,ip:0,op,w,h,nm:'jsp',ddd:0,assets:[],layers});
  const W=[1,1,1];
  const live=c=>doc(48,48,110,[L(1,110,[24,24],[el(17),fl(c)],{s:anim([0,[100,100]],[12,[125,125]],[40,[100,100]],[110,[100,100]])}),
    ...[0,24].map((d,i)=>L(i+2,110,[24,24],[el(32),st(c,4)],{s:anim([d,[40,40]],[d+70,[140,140]]),o:anim([d,100],[d+70,0])}))]);
  const rec=c=>doc(48,48,120,[L(1,120,[24,24],[el(20),fl(c)],{o:anim([0,100],[50,35],[110,100],[120,100])}),L(2,120,[24,24],[el(36),st(c,3)])]);
  const heart=path([[0,34],[-38,-6],[0,-22],[38,-6]],[[0,0],[0,20],[-8,-24],[0,-26]].map(p=>p),[[0,0],[0,-26],[8,-24],[0,20]],true);
  const burst=doc(300,300,200,[
    L(1,200,[150,150],[heart,fl([.93,.25,.36])],{s:anim([0,[0,0]],[18,[150,150]],[34,[125,125]],[160,[125,125]],[180,[0,0]]),r:anim([0,-24],[20,8],[36,0])}),
    ...Array.from({length:10},(_,i)=>{const a=i/10*6.2832,p=q=>[150+Math.cos(a)*q,150+Math.sin(a)*q,0],c=[[1,.77,.24],[.31,.71,.85],[.84,.48,.71]][i%3];return L(i+3,200,anim([8,p(30)],[60,p(118)]),[el(i%2?14:20),fl(c)],{s:anim([8,[0,0]],[22,[100,100]],[80,[0,0]])})}),
    L(2,200,[150,150],[el(150),st([1,1,1],8)],{s:anim([4,[20,20]],[50,[150,150]]),o:anim([4,100],[50,0])})]);
  const done=doc(48,48,50,[L(1,50,[24,24],[path([[-9,1],[-3,7],[10,-7]],0,0,false),{ty:'tm',s:still(0),e:anim([10,0],[34,100]),o:still(0),m:1},st(W,4)]),L(2,50,[24,24],[el(40),fl([.11,.37,.84])],{s:anim([0,[60,60]],[20,[100,100]])})]);
  const calm=matchMedia('(prefers-reduced-motion: reduce)'),on=new Map();
  /* the player is only loaded once something needs it */
  let lib;const need=()=>lib??=new Promise(r=>{const s=document.createElement('script');s.src='lottie_light.min.js';s.onload=s.onerror=r;document.head.append(s)});
  function mount(node,data,{loop=true,stillAt=30}={}){
    if(!node)return;
    if(!self.lottie)return void need().then(()=>node.isConnected&&self.lottie&&mount(node,data,{loop,stillAt}));
    const a=lottie.loadAnimation({container:node,renderer:'svg',loop:loop&&!calm.matches,autoplay:!calm.matches,animationData:JSON.parse(JSON.stringify(data)),rendererSettings:{preserveAspectRatio:'xMidYMid meet'}});
    if(calm.matches)a.goToAndStop(stillAt,true);on.set(node,a);return a}
  const sweep=()=>on.forEach((a,n)=>{if(!n.isConnected){a.destroy();on.delete(n)}});
  return {live:live(W),liveRed:live([1,.5,.58]),rec:rec(W),recRed:rec([1,.5,.58]),burst,done,mount,sweep};
})();
