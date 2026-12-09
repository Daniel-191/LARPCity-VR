const canvas=document.querySelector("canvas"),ctx=canvas.getContext("2d");
const get=id=>document.getElementById(id),keys=new Set();
let state=initialState(), stereo=false, drag=null, feedback="", feedbackUntil=0;
function act(){feedback=interact(state);feedbackUntil=performance.now()+1500;}
get("action").onclick=act;
get("center").onclick=()=>recenter(state);
get("reset").onclick=()=>{state=initialState();keys.clear();feedback="";};
get("stereo").onclick=()=>{stereo=!stereo;get("stereo").textContent=stereo?"Stereo on":"Stereo off";get("stereo").setAttribute("aria-pressed",stereo);};
onkeydown=e=>{
    const k=e.key.toLowerCase();
    if(!["w","a","s","d"," ","e","r","j","l","arrowleft","arrowright","arrowup","arrowdown"].includes(k))return;
    if(k===" " && e.target.tagName==="BUTTON")return;
    e.preventDefault();
    if(!e.repeat && k==="e")act();
    if(!e.repeat && k==="r")recenter(state);
    keys.add(k);
};
onkeyup=e=>keys.delete(e.key.toLowerCase());
onblur=()=>{keys.clear();drag=null;};
canvas.onpointerdown=e=>{canvas.focus();drag=[e.clientX,e.clientY];canvas.setPointerCapture(e.pointerId);};
canvas.onpointermove=e=>{if(drag){lookAround(state,(e.clientX-drag[0])*.006,(e.clientY-drag[1])*.006);drag=[e.clientX,e.clientY];}};
canvas.onlostpointercapture=canvas.onpointerup=()=>{drag=null;};

function scene() {
    const faces=[];
    function face(color,...points){faces.push({color,points});}
    function box(x,y,z,w,h,d,color,top,side,car=false) {
        const p=(a,b,c)=>{const [px,pz]=car?localPoint(state.car,a,c):[a,c];return [px,b,pz];};
        const l=x-w/2,r=x+w/2,n=z-d/2,f=z+d/2,u=y+h;
        const A=p(l,y,n),B=p(r,y,n),C=p(r,y,f),D=p(l,y,f);
        const E=p(l,u,n),F=p(r,u,n),G=p(r,u,f),H=p(l,u,f);
        face(color,A,B,F,E);face(color,D,C,G,H);face(side,A,D,H,E);face(side,B,C,G,F);face(top,E,F,G,H);
    }
    for(let i=-65;i<=65;i+=10){
        face("#ece6ca",[-.08,.015,i], [.08,.015,i],[.08,.015,i+4],[-.08,.015,i+4]);
        for(const x of [-7,7]) box(x,0,i,.32,.65,.32,"#d96e41","#ffe3a2","#ac4a32");
    }
    for(let i=-60;i<=60;i+=15) {
        for(const x of [-45,45])box(x,0,i,8,4+Math.abs(i%7),9,"#69828b","#afc0b7","#506d78");
    }
    if(state.mode==="walk"){
        box(0,.28,0,1.7,.55,3.6,"#b85033","#f3925a","#ce6942",true);
        box(0,.83,.15,1.48,.56,1.6,"#344e59","#da8050","#466371",true);
        box(-.86,.7,.16,.05,.06,.3,"#eee6c5","#f7ebce","#dbc09c",true);
        for(const x of [-.82,.82])for(const z of [-1.12,1.12])box(x,.05,z,.22,.48,.55,"#202b31","#354047","#1c252b",true);
    } else {
        box(0,.68,-.88,1.76,.28,.42,"#344047","#526069","#29363b",true);
        box(-.38,.96,-.73,.42,.045,.07,"#d7a254","#edc57c","#83602d",true);
        for(const x of [-.81,.81])box(x,.84,-.94,.06,.65,.08,"#48555a","#6e7875","#384649",true);
        box(0,.76,1.15,1.6,.22,.55,"#66554a","#96745b","#56483e",true);
    }
    return faces;
}
function paintEye(view,projection,x0,w,h,faces) {
    const point=p=>[0,1,2].map(i=>view[i*4]*p[0]+view[i*4+1]*p[1]+view[i*4+2]*p[2]+view[i*4+3]);
    const screen=p=>[(projection[0]*p[0]/-p[2]-projection[2]+1)*w/2,
                      (1-projection[5]*p[1]/-p[2]+projection[6])*h/2];
    ctx.save();ctx.translate(x0,0);ctx.beginPath();ctx.rect(0,0,w,h);ctx.clip();
    ctx.fillStyle="#a8cbd2";ctx.fillRect(0,0,w,h);
    const horizon=h*(1+projection[5]*Math.tan(state.pitch))/2;
    ctx.fillStyle="#817f70";ctx.fillRect(0,horizon,w,h-horizon);
    const draw=[];
    for(const f of faces){
        const points=f.points.map(point),clipped=[];
        let a=points.at(-1);
        for(const b of points){
            if((a[2]<-.06)!==(b[2]<-.06)){
                const t=(-.06-a[2])/(b[2]-a[2]);
                clipped.push([a[0]+t*(b[0]-a[0]),a[1]+t*(b[1]-a[1]),-.06]);
            }
            if(b[2]<-.06)clipped.push(b);
            a=b;
        }
        if(clipped.length>=3)draw.push({color:f.color,dist:clipped.reduce((s,p)=>s+p[2],0)/clipped.length,poly:clipped.map(screen)});
    }
    draw.sort((a,b)=>a.dist-b.dist);
    for(const f of draw){ctx.fillStyle=f.color;ctx.beginPath();ctx.moveTo(...f.poly[0]);for(const p of f.poly.slice(1))ctx.lineTo(...p);ctx.closePath();ctx.fill();}
    ctx.restore();
}
async function start(){
    const bytes=Uint8Array.from(atob(cameraBytes),c=>c.charCodeAt(0));
    let memory;
    const imports={wasi_snapshot_preview1:{random_get(ptr,length){
        const data=new Uint8Array(memory.buffer,ptr,length);
        for(let i=0;i<length;i+=65536) crypto.getRandomValues(data.subarray(i,i+65536));
        return 0;
    }}};
    const {instance}=await WebAssembly.instantiate(bytes,imports);
    memory=instance.exports.memory;
    const api=instance.exports;api._initialize?.();
    let prev=0;
    function frame(now){
        const dt=Math.min((now-(prev||now))/1000,.05);prev=now;
        const dx=Number(keys.has("arrowright"))-Number(keys.has("arrowleft"));
        const dy=Number(keys.has("arrowdown"))-Number(keys.has("arrowup"));
        lookAround(state,dx*dt*1.7,dy*dt*1.3);advance(state,keys,dt);
        const w=Math.round(canvas.clientWidth),h=Math.round(canvas.clientHeight);
        if(w<1||h<1){requestAnimationFrame(frame);return;}
        if(canvas.width!==w || canvas.height!==h){canvas.width=w;canvas.height=h;}
        const ew=stereo?w/2:w;
        const ptr=api.desktop_camera(...viewpoint(state),state.look,state.pitch,ew/h);
        if(!ptr)throw Error("Camera rejected the simulated pose");
        const matrices=new Float32Array(api.memory.buffer,ptr,64),faces=scene();
        if(stereo){
            paintEye(matrices.subarray(0,16),matrices.subarray(16,32),0,ew,h,faces);
            paintEye(matrices.subarray(32,48),matrices.subarray(48),ew,ew,h,faces);
            ctx.fillStyle="#253339";ctx.fillRect(ew-1,0,2,h);
        }else{
            const center=matrices.slice(0,16);
            for(let i=0;i<16;i++)center[i]=(center[i]+matrices[32+i])/2;
            paintEye(center,matrices.subarray(16,32),0,w,h,faces);
        }
        get("status").textContent=state.mode==="walk"?"On foot":"Driver · "+Math.round(Math.abs(state.car.speed)*2.237)+" mph"+(state.car.speed<-.1?" · Reverse":"");
        get("prompt").textContent=feedback && now<feedbackUntil?feedback:state.mode==="drive"?
            (Math.abs(state.car.speed)>.2?"Space to brake":"W to drive · E to get out"):
            (doorDistance(state)<=1.8?"E to enter the driver’s seat":"Walk towards the driver’s door");
        requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
}
start().catch(e=>get("err").textContent="Camera initialization failed: "+e.message);
