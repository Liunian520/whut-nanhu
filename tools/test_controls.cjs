// Contract test for the browser adapter. No browser, WebGL or live pointer required.
const { readFileSync } = require('node:fs');
const assert = require('node:assert/strict');
const vm = require('node:vm');
class Bus {
  constructor(){ this.events = {}; }
  addEventListener(name,fn){ this.events[name]=fn; }
  send(name,event={}){ this.events[name](event); }
}
const window=new Bus();
const data=new Map();
window.localStorage={getItem:key=>data.get(key)??null,setItem:(key,v)=>data.set(key,v)};
const document=new Bus();
const canvas=Object.assign(new Bus(), {focus(){},style:{},dataset:{},setAttribute(k,v){this[k]=v;}});
const message={};
const music=Object.assign(new Bus(),{paused:true,volume:1,currentTime:0,plays:0,play(){this.paused=false;this.plays++;this.send('playing');},pause(){this.paused=true;this.send('pause');}});
const env={};
document.hasFocus=()=>true;
document.getElementById=id=>id==='glcanvas'?canvas:id==='song'?music:message;
document.exitPointerLock=()=>{document.pointerLockElement=null;document.send('pointerlockchange');};
const grant=()=>{document.pointerLockElement=canvas; document.send('pointerlockchange');};
const deny=()=>document.send('pointerlockerror');
canvas.requestPointerLock=grant;
vm.runInNewContext(readFileSync(require.resolve('../web/controls.js'),'utf8'),{
  window,document,location:{protocol:'http:'},load(){},setTimeout(){},
  miniquad_add_plugin:plugin=>plugin.register_plugin({env}),
});
const sample=()=>[env.nanhu_dx(),env.nanhu_dy()];
const click=(x=0,y=0)=>canvas.send('mousedown',{button:0,clientX:x,clientY:y});
const move=(x,y,buttons=0)=>window.send('mousemove',{clientX:x,clientY:y,movementX:x,movementY:y,buttons});
const key=code=>canvas.send('keydown',{code,preventDefault(){}});
env.nanhu_mode(0);
assert.equal(typeof env.nanhu_record,'function');
assert.equal(env.nanhu_record(0),0);
env.nanhu_store(12,3417,6510);
assert.deepEqual([0,1,2].map(i=>env.nanhu_record(i)),[12,3417,6510]);
data.set([...data.keys()][0],'{');
assert.equal(env.nanhu_record(0),0);
Object.defineProperty(window,'localStorage',{get(){throw new Error("disabled");}});
assert.doesNotThrow(()=>env.nanhu_store(1,2,3));
assert.equal(env.nanhu_record(1),0);
assert.equal(env.nanhu_music(0, 0),0);
assert.equal(music.src,undefined);
assert.equal(env.nanhu_music(0, 1),1);
assert.equal(music.src,'./zhuoyue.mp3');
assert.equal(music.plays,0);
click();
assert.equal(music.volume,0);
assert.equal(music.paused,false);
assert.match(canvas['aria-label'],/播放中/);
assert.equal(env.nanhu_status(),1);
env.nanhu_mode(1);
assert.equal(env.nanhu_music(0.08),1);
assert.equal(music.volume,0.08);
music.currentTime=17;
for (const code of ['KeyI','KeyJ','KeyN','KeyK','KeyP','BracketRight','BracketLeft','KeyL','KeyG','Digit1','Digit7','Digit8','KeyF','KeyX','KeyC','KeyZ','Space','Enter','Tab','KeyU','F2']) {
  let taken=false;
  canvas.send('keydown',{code,preventDefault(){taken=true;}});
  assert.equal(taken,true,code);
}
move(11,-3); move(8,7); move(1400,400);
assert.deepEqual(sample(),[19,4]);
assert.deepEqual(sample(),[0,0]);
move(8,9);
env.nanhu_mode(2);
env.nanhu_music(0.04);
assert.equal(music.plays,1);
assert.equal(music.volume,0.04);
assert.equal(music.currentTime,17);
assert.deepEqual(sample(),[0,0]);
assert.equal(env.nanhu_status(),0);
key('KeyM'); env.nanhu_mode(1);
assert.equal(env.nanhu_status(),1);
for (const code of ['KeyL','Digit6','KeyU','KeyZ']) {
  env.nanhu_mode(code === 'KeyL' ? 3 : 2);
  key(code); env.nanhu_mode(1);
  assert.equal(env.nanhu_status(),1,code);
}
env.nanhu_mode(4);
assert.equal(canvas.dataset.mode,'journal');
key('Enter');env.nanhu_mode(1);
assert.equal(env.nanhu_status(),1);
key('KeyV');
assert.equal(env.nanhu_status(),2);
env.nanhu_event(1);
assert.equal(message.textContent,'');
env.nanhu_event(0);
assert.ok(message.textContent);
move(50,200); assert.deepEqual(sample(),[0,0]);
click(840,650); move(854,640,1); window.send('mouseup');
move(100,200);
assert.deepEqual(sample(),[14,-10]);
key('KeyV'); assert.equal(env.nanhu_status(),1);
window.send('blur'); assert.equal(env.nanhu_status(),0);
assert.equal(music.paused,true);
assert.match(canvas['aria-label'],/已暂停/);
assert.equal(music.volume,0);
env.nanhu_mode(0);
canvas.requestPointerLock=deny;click();env.nanhu_mode(1);
assert.equal(env.nanhu_status(),2);
click(5,10); move(9,32,1); window.send('resize');
assert.deepEqual(sample(),[0,0]);
document.hidden=true;document.send('visibilitychange');
env.nanhu_music(0.08);
assert.equal(music.paused,true);
assert.equal(music.currentTime,17);
assert.equal(env.nanhu_status(),-1);
document.hidden=false;
assert.equal(env.nanhu_status(),0);
console.log('Passed: capture, drain, spikes, map, toggle, drag, release, focus, denied lock, resize, visibility, ride keys, event reset and music');
