const LIMIT = 65;
const clamp = (v,a,b) => Math.min(b,Math.max(a,v));
function initialState() {
    return {mode:"walk", walker:{x:-1.6,z:4,yaw:0}, car:{x:0,z:0,yaw:0,speed:0},
            look:0,pitch:0,lean:0};
}
function localPoint(car,x,z) {
    const c=Math.cos(car.yaw),s=Math.sin(car.yaw);
    return [car.x+c*x+s*z,car.z-s*x+c*z];
}
function doorDistance(state) {
    const [x,z]=localPoint(state.car,-1.6,.1);
    return Math.hypot(state.walker.x-x,state.walker.z-z);
}
function recenter(state) {state.look=0;state.pitch=0;state.lean=0;}
function interact(state) {
    if(state.mode==="walk") {
        if(doorDistance(state)>1.8) return "Walk closer to the driver’s door";
        state.mode="drive";
    } else {
        if(Math.abs(state.car.speed)>.2) return "Stop the car before getting out";
        const [x,z]=localPoint(state.car,-1.6,.1);
        state.walker={x,z,yaw:state.car.yaw};state.car.speed=0;state.mode="walk";
    }
    recenter(state);return "";
}
function lookAround(state,dx,dy) {
    if(state.mode==="walk") state.walker.yaw-=dx;
    else state.look=clamp(state.look-dx,-2.8,2.8);
    state.pitch=clamp(state.pitch-dy,-1.1,1.1);
}
function advance(state,keys,dt) {
    const forward=Number(keys.has("w"))-Number(keys.has("s"));
    const right=Number(keys.has("d"))-Number(keys.has("a"));
    if(state.mode==="walk") {
        const w=state.walker, f=1/Math.max(1,Math.hypot(right,forward));
        const [x,z]=localPoint(w,right*dt*3*f,-forward*dt*3*f);
        w.x=clamp(x,-LIMIT-3,LIMIT+3); w.z=clamp(z,-LIMIT-3,LIMIT+3);
        return;
    }
    const c=state.car;
    const leanTarget=.24*(Number(keys.has("l"))-Number(keys.has("j")));
    state.lean+=(leanTarget-state.lean)*(1-Math.exp(-12*dt));
    if(keys.has(" ") || !forward) {
        const decel=keys.has(" ")?14:2;
        c.speed=Math.sign(c.speed)*Math.max(0,Math.abs(c.speed)-decel*dt);
    } else c.speed=clamp(c.speed+forward*5*dt,-5,16);
    c.yaw-=right*c.speed*.14*dt;
    const [x,z]=localPoint(c,0,-c.speed*dt);
    c.x=clamp(x,-LIMIT,LIMIT);c.z=clamp(z,-LIMIT,LIMIT);
    if(x!==c.x || z!==c.z) c.speed=0;
}
function viewpoint(state) {
    if(state.mode==="walk") return [state.walker.x,1.69,state.walker.z,state.walker.yaw];
    const [x,z]=localPoint(state.car,-.38+state.lean,-.03);
    return [x,1.19,z,state.car.yaw];
}
