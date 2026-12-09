const assert=require("node:assert/strict");
const fs=require("node:fs"),vm=require("node:vm"),path=require("node:path");
const root=path.join(__dirname,"..");
vm.runInNewContext(fs.readFileSync(path.join(root,"desktop/simulation.js"),"utf8")+`
const state=initialState();
function step(keys,frames){for(let i=0;i<frames;i++)advance(state,new Set(keys),1/60);}
assert(interact(state));
step(["w"],55); assert.equal(interact(state),"");assert.equal(state.mode,"drive");
step(["w","a"],60);const heading=state.car.yaw;
lookAround(state,1,.1);step(["l"],15);assert(state.lean>.1);assert.equal(state.car.yaw,heading);
assert(interact(state));recenter(state);assert.equal(state.look,0);
step(["s"],120);assert(state.car.speed<0);
step([" "],60);assert(state.car.speed===0);assert.equal(interact(state),"");
assert.equal(state.mode,"walk");assert(doorDistance(state)<1e-8);assert.equal(state.walker.yaw,heading);
`,{assert});
const page=fs.readFileSync(path.join(root,"Play","Free-Roam.html"),"utf8");
const wasm=new WebAssembly.Module(Buffer.from(page.match(/const cameraBytes="([^"]+)"/)[1],"base64"));
const instance=new WebAssembly.Instance(wasm,{wasi_snapshot_preview1:{random_get:()=>0}});
instance.exports._initialize();
const p=instance.exports.desktop_camera(0,1,0,0,0,0,1.5);assert(p);
const pair=new Float32Array(instance.exports.memory.buffer,p,64);
assert(Math.abs(pair[3]-pair[35]-.064)<1e-6);assert([...pair].every(Number.isFinite));
console.log("Passed free-roam sequence and bundled camera checks.");
