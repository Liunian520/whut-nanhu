'use strict';
const get=id=>document.getElementById(id);
const frame=get('frame'), canvas=get('drawing'), ctx=canvas.getContext('2d');
const shots=[
 ['kerb','理工大道北侧','车道、路缘、铺装与绿带的连续横断面。'],
 ['ramp','实验楼支路','提示砖后下坡，与通往实验楼的支路接平。'],
 ['lawn-plan','中央草坪','中间留空，树列沿道路和南端弧线布置。'],
 ['lawn-ring','南端环形步道','环路由东西两条短路接入，两侧留出通行口。'],
 ['lawn-walk','草坪园路','路面贴合草坡，三处浅色扇形铺地连接岔路。'],
 ['axial','主轴东路','方形树池靠近车道，盲道从树池内侧通过。'],
 ['west-lawn','管理楼北侧','斜向小径交叉，东侧保留成组树冠。'],
 ['plaza','博学广场','花池边石和绿篱分开处理，地下入口前留出通道。'],
 ['houde','厚德广场','两侧树带环绕台阶，入口中部留空。'],
 ['avenue','理工大道与主轴交口','路口及过街线附近断开成排树带。'],
 ['zhi','智园生活区','斜街与支路交错，树带避让院门。'],
 ['zhiyuan','智园 12、13 舍','保留两栋楼的门位，调整临街步道的开口。'],
 ['hui','慧园弯道','路缘跟随道路折向，在院门前收坡。'],
 ['yueyuan','越园门前','东侧各组院落留出从道路进院的平坡。'],
 ['ligong','理工大道南侧','草带内种植乔木与低灌木。'],
 ['sports','体育馆周边','门前台阶与南侧林地之间保留道路。'],
 ['south','卓越门方向','环路内侧树列绕过草坪，外侧为分流车道留口。']
];
for(const [id,name,note] of shots){
 const url='views/landscape/'+id+'.png';
 get('photos').insertAdjacentHTML('beforeend','<figure><a href="'+url+'"><img loading="lazy" width="1280" height="720" src="'+url+'" alt="'+name+'"></a><figcaption><b>'+name+'</b>'+note+'</figcaption></figure>');
}
const total=ground.verges.reduce((sum,v)=>sum+(v[10]?(v[12]-v[11])*v[10]/84:Math.hypot(v[2]-v[0],v[3]-v[1])),0);
get('summary').textContent='本版记录 '+ground.verges.length+' 段路侧步道，按各侧路缘累计约 '+(total/1000).toFixed(2)+' 公里，另有 '+ground.beds.length+' 处高起花池及树池。图中包含全校模型的 '+ground.trees.length+' 个常规乔木点位。';
const views=[
 ['全校',-45,138,1360,1330],['中央草坪',-2,288,315,437],['博学与厚德',0,-100,335,449],
 ['理工大道',-99,82,459,152],['梅岭与东楼',157,-168,296,286],['智园',-396,-70,411,351],
 ['慧园',-439,261,220,353],['越园与卓园',289,380,300,629],['体育区',-267,520,483,390],['卓越门',-6,560,267,350]
];
const labels=[['将军桥',1,-394],['博学主楼',0,-259],['博学广场',0,-113],['梅岭公园',177,-154],['管理楼',-169,20],['南湖图书馆',0,0],['厚德广场',0,63],['智园',-462,-54],['慧园',-487,275],['越园',311,205],['卓园',311,511],['理工大道',-163,87],['中央草坪',-2,261],['体育场',-371,543],['体育馆',-172,496],['卓越门',-7,735]];
const pics={},files=['b','r','l','d','f'];
let w,h,k,cx,cz,ox,oz,selection=1,drag=null;
function load(id,url){
 const im=new Image();
 im.alt='';im.hidden=true;
 im.onload=()=>{
  if(pics[id])pics[id].remove();
  pics[id]=im;frame.insertBefore(im,canvas);paint();
 };
 im.onerror=()=>{if(id==='g' && get('base').value==='g'){get('base').value='n';paint();}};
 im.src=url;
}
get('chooseFiles').onclick=()=>get('pick').click();
get('pick').onchange=e=>{
 for(const file of e.target.files){
  const m=file.name.match(/^56889_南湖_([brldf])\.jpg$/i);
  const id=m?m[1].toLowerCase():file.name.toLowerCase()==='gimagery.jpg'?'g':'';
  if(id){get('base').value=id==='g'?'g':'p';load(id,URL.createObjectURL(file));}
 }
};
// 56889 face rays in the panorama frame. Intersect each ray with the
// horizontal datum using a CSS homography, retaining the local JPGs.
function project(id,im){
 const point=(x,y)=>{
  let u=2*x/im.naturalWidth-1,v=2*y/im.naturalHeight-1;
  const [a,b,c]=({d:[-u,-1,-v],b:[u,-v,-1],r:[-1,-v,-u],f:[-u,-v,1],l:[1,-v,u]})[id];
  const dx=.991326677*a-.008784221*b+.131126873*c;
  const dy=.011695258*a+.999701588*b-.021446576*c;
  const dz=-.130899351*a+.022794125*b+.991133587*c;
  return [(ox+104.03922*k)*-dy+162.019738*k*dx,(oz+303.206141*k)*-dy+162.019738*k*dz,-dy];
 };
 const z=point(0,0),x=point(1,0).map((t,i)=>t-z[i]),y=point(0,1).map((t,i)=>t-z[i]);
 const col=v=>[v[0],v[1],0,v[2]];
 im.style.transform='matrix3d('+[...col(x),...col(y),0,0,1,0,...col(z)].join(',')+')';
}
function references(){
 const base=get('base').value;
 for(const [id,im] of Object.entries(pics)){
  im.hidden=(id==='g'?'g':'p')!==base;
  im.style.display=im.hidden?'none':'block';
  if(im.hidden)continue;
  if(id==='g'){
   im.style.transform='matrix('+[1.009*k,-.207*k,.207*k,1.009*k,ox-(641*1.009+583*.207)*k,oz+(641*.207-583*1.009)*k].join(',')+')';
  }else project(id,im);
 }
 const available=base==='g'?pics.g:files.every(id=>pics[id]);
 get('status').textContent=base==='n'?'显示游戏模型。底图可在左上方切换。':available?
  (base==='g'?'后期俯视图已配准。可拖动透明度滑块查看被模型遮挡的地面。':'旧全景按地面投影。核对时请以路口和建筑落地点为准，树冠和屋顶有视差。'):
  '当前参考图尚未加载完整。可在下方选择本机图片，也可单独查看模型。';
}
function choose(i){
 selection=i;
 const [,x,z,width,depth]=views[i];cx=x;cz=z;k=Math.min(w/width,h/depth);
 for(const [j,b] of [...get('places').children].entries())b.setAttribute('aria-pressed',i===j);
 paint();
}
views.forEach(([name],i)=>{
 const b=document.createElement('button');b.textContent=name;b.onclick=()=>choose(i);get('places').appendChild(b);
});
function line(x,y,a,b,width,color){
 ctx.beginPath();ctx.moveTo(x,y);ctx.lineTo(a,b);ctx.strokeStyle=color;ctx.lineWidth=width;ctx.stroke();
}
function dot(x,y,r,color){
 ctx.fillStyle=color;ctx.beginPath();ctx.arc(x,y,r,0,Math.PI*2);ctx.fill();
}
function paint(){
 if(!w||!k)return;
 const d=canvas.width/w;
 ox=w*.5-cx*k;oz=h*.5-cz*k;
 references();
 ctx.setTransform(d,0,0,d,0,0);ctx.clearRect(0,0,w,h);
 ctx.save();ctx.translate(ox,oz);ctx.scale(k,k);
 ctx.globalAlpha=1-get('alpha').value/100;
 if(get('verges').checked){
  for(const [x,z,a,b,m,n,width,turf,,,r,t,u] of ground.verges){
   for(const [offset,size,color] of [[width/2,width,'#eeb761'],[width+turf/2,turf,'#94ce5b']]){
    if(!size)continue;
    if(r){
     ctx.strokeStyle=color;ctx.lineWidth=size;ctx.beginPath();
     ctx.arc(-2,412,r+offset*(r>84?1:-1),Math.PI/2-u/84,Math.PI/2-t/84);ctx.stroke();
    }else line(x+m*offset,z+n*offset,a+m*offset,b+n*offset,size,color);
   }
  }
  for(const x of [-86,82])for(const sign of [-1,1]){
   const p=x+sign*7.575;line(p,94,p,412,4.55,'#eeb761');
  }
  ctx.fillStyle='#94ce5b';
  for(const [x,y,b,l] of ground.beds)ctx.fillRect(x-b/2,y-l/2,b,l);
 }
 for(const [type,x,z,a,b,width] of ground.roads){
  if(type==='R'&&get(width<7?'verges':'roads').checked)line(x,z,a,b,width,width<7?'#eeb761':'#4e7687');
  if(type==='I'&&get('roads').checked){dot(x,z,a,'#4e7687');dot(x,z,b,'#94ce5b');}
  if(type==='Z'&&get('roads').checked)line(x,z,a,b,4,'#fff');
 }
 if(get('trees').checked)for(const [x,z,level,r] of ground.trees){
  if(Math.abs(x-cx)>w/(2*k)+8||Math.abs(z-cz)>h/(2*k)+8)continue;
  dot(x,z,r,'#205f42');
  if(k>2.5)dot(x,z,.42,'#f4ffce');
 }
 ctx.restore();
 ctx.textBaseline='middle';ctx.font='bold 13px "Microsoft YaHei",sans-serif';ctx.textAlign='center';
 const shown=[];
 if(get('names').checked)for(const [name,x,z] of labels){
  const i=ox+x*k,j=oz+z*k,t=ctx.measureText(name).width+14;
  if(i<t/2||i>w-t/2||j<13||j>h-13||shown.some(([a,b,c])=>Math.abs(a-i)<(t+c)/2+2&&Math.abs(j-b)<25))continue;
  ctx.fillStyle='#152e2ee0';ctx.fillRect(i-t/2,j-11,t,22);ctx.fillStyle='white';ctx.fillText(name,i,j+1);shown.push([i,j,t]);
 }
 const meters=[1,2,5,10,20,50,100,200,500].filter(n=>n*k<120).pop()||1;
 ctx.fillStyle='#152e2edb';ctx.fillRect(10,h-45,Math.max(64,meters*k+20),36);
 ctx.fillStyle='white';ctx.fillRect(20,h-19,k*meters,2);ctx.textAlign='left';ctx.fillText(meters+' 米',20,h-30);
 coords(cx,cz);
}
function coords(x,z){get('xy').textContent='X '+x.toFixed(1)+'　Z '+z.toFixed(1)+' 米';}
function zoom(f,x=w/2,y=h/2){
 const last=k;k=Math.max(.18,Math.min(22,k*f));cx+=(x-w/2)*(1/last-1/k);cz+=(y-h/2)*(1/last-1/k);paint();
}
frame.addEventListener('wheel',e=>{e.preventDefault();zoom(e.deltaY<0?1.2:1/1.2,e.offsetX,e.offsetY);},{passive:false});
frame.onpointerdown=e=>{
 if(e.target!==frame)return;
 frame.setPointerCapture(e.pointerId);drag=[e.clientX,e.clientY,cx,cz];
};
frame.onpointermove=e=>{
 if(drag){cx=drag[2]-(e.clientX-drag[0])/k;cz=drag[3]-(e.clientY-drag[1])/k;paint();}
 coords((e.offsetX-ox)/k,(e.offsetY-oz)/k);
};
frame.onlostpointercapture=frame.onpointerup=frame.onpointercancel=()=>{drag=null;};
frame.onkeydown=e=>{
 const delta=({ArrowUp:[0,-1],ArrowDown:[0,1],ArrowLeft:[-1,0],ArrowRight:[1,0]})[e.key];
 if(delta){e.preventDefault();cx+=delta[0]*45/k;cz+=delta[1]*45/k;paint();}
 if(e.key==='+'||e.key==='=')zoom(1.4);
 if(e.key==='-')zoom(1/1.4);
};
get('plus').onclick=()=>zoom(1.5);get('minus').onclick=()=>zoom(1/1.5);
for(const id of ['base','trees','verges','roads','names','alpha'])get(id).oninput=()=>{
 paint();
};
new ResizeObserver(()=>{
 w=frame.clientWidth;h=frame.clientHeight;
 canvas.width=Math.round(w*devicePixelRatio);canvas.height=Math.round(h*devicePixelRatio);choose(selection);
}).observe(frame);
