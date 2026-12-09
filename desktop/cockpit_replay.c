/* Generate a self-contained browser replay using the native camera path. */
#include "cockpit.h"
#include <math.h>
#include <stdio.h>

static XrVector3f transform(Matrix4 m,XrVector3f p) {
    XrVector3f v;
    v.x=m.m[0][0]*p.x+m.m[0][1]*p.y+m.m[0][2]*p.z+m.m[0][3];
    v.y=m.m[1][0]*p.x+m.m[1][1]*p.y+m.m[1][2]*p.z+m.m[1][3];
    v.z=m.m[2][0]*p.x+m.m[2][1]*p.y+m.m[2][2]*p.z+m.m[2][3];
    return v;
}
static void line(EyeCamera camera,XrVector3f a,XrVector3f b,const char *color) {
    XrVector3f v[2]={transform(camera.view,a),transform(camera.view,b)};
    float x[2],y[2];
    for(int i=0;i<2;i++) {
        if(v[i].z>=-.05f) return;
        XrVector3f clip=transform(camera.projection,v[i]);
        x[i]=240*(1+clip.x/-v[i].z);
        y[i]=160*(1-clip.y/-v[i].z);
    }
    printf("<line x1='%.2f' y1='%.2f' x2='%.2f' y2='%.2f' stroke='%s' stroke-width='3'/>",x[0],y[0],x[1],y[1],color);
}
static void draw(EyeCamera camera) {
    puts("<svg viewBox='0 0 480 320' aria-label='Projected cockpit scene'>");
    XrVector3f dash[4]={{-.6f,-.12f,-.58f},{.6f,-.12f,-.58f},{.55f,-.37f,-.55f},{-.55f,-.37f,-.55f}};
    for(int i=0;i<4;i++) line(camera,dash[i],dash[(i+1)%4],"#ffad66");
    line(camera,dash[0],(XrVector3f){-.67f,.45f,-.68f},"#ffad66");
    line(camera,dash[1],(XrVector3f){.67f,.45f,-.68f},"#ffad66");
    for(int i=-1;i<=1;i++) {
        float x=(float)i*2.4f;
        line(camera,(XrVector3f){x,-1,-1.5f},(XrVector3f){x,-1,-25},"#80d6e2");
    }
    XrVector3f sign[4]={{-.8f,.4f,-8},{.8f,.4f,-8},{.8f,1.3f,-8},{-.8f,1.3f,-8}};
    for(int i=0;i<4;i++) line(camera,sign[i],sign[(i+1)%4],"#80d6e2");
    line(camera,(XrVector3f){0,-1,-8},(XrVector3f){0,.4f,-8},"#80d6e2");
    puts("</svg>");
}
int main(void) {
    const char *labels[]={"Neutral","Lean left","Lean forward","Look right","Recenter here"};
    puts("<!doctype html><html lang='en'><meta charset='utf-8'><meta name='viewport' content='width=device-width, initial-scale=1'><title>Parked-car stereo replay</title><style>body{font:17px system-ui;background:#10202a;color:#f6f6f6;max-width:980px;margin:6vh auto;padding:1rem}button{padding:.6rem;margin:.2rem;font:inherit}button[aria-pressed=true]{background:#ffad66}svg{display:block;background:#172d3b;width:100%}.pair{display:grid;grid-template-columns:1fr 1fr;gap:1rem}figure{margin:0}figcaption{padding:.6rem 0}h1{margin-bottom:.5rem}</style><h1>Parked-car stereo replay</h1><p>Choose a simulated headset pose. Compare the orange dashboard against the blue roadside sign.</p><nav>");
    for(int i=0;i<5;i++) printf("<button onclick='selectPose(%d)' aria-pressed='%s'>%s</button>",i,i?"false":"true",labels[i]);
    puts("</nav>");
    SeatedOrigin origin={{0,0,0},0};
    XrPosef anchor={{0,0,0,1},{0,0,0}};
    for(int i=0;i<5;i++) {
        float yaw=i>=3?-.45f:0;
        XrPosef head={{0,sinf(yaw/2),0,cosf(yaw/2)},{i==1?-.15f:0,0,i==2?-.18f:0}};
        if(i==4 && !seated_recenter(&origin,head)) return 1;
        XrView eyes[2]={0};
        for(int j=0;j<2;j++) {
            float half_ipd=j?.032f:-.032f;
            eyes[j].pose=head;
            eyes[j].pose.position.x+=half_ipd*cosf(yaw);
            eyes[j].pose.position.z-=half_ipd*sinf(yaw);
            eyes[j].fov=(XrFovf){j?-.75f:-.85f,j?.85f:.75f,.75f,-.75f};
        }
        EyeCamera pair[2];
        if(!cockpit_frame(origin,anchor,XR_VIEW_STATE_POSITION_VALID_BIT|XR_VIEW_STATE_ORIENTATION_VALID_BIT,eyes,.05f,100,pair)) return 1;
        printf("<section %s><h2>%s</h2><div class='pair'>",i?"hidden":"",labels[i]);
        for(int j=0;j<2;j++) {
            printf("<figure><figcaption>%s eye</figcaption>",j?"Right":"Left"); draw(pair[j]); puts("</figure>");
        }
        puts("</div></section>");
    }
    puts("<p>Simulated eye spacing 64 mm. The field of view and scene are illustrative.</p><script>function selectPose(n){document.querySelectorAll('section').forEach((s,i)=>s.hidden=i!==n);document.querySelectorAll('button').forEach((b,i)=>b.setAttribute('aria-pressed',i===n))}</script></html>");
    return ferror(stdout)?1:0;
}
