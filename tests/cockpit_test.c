#include "cockpit.h"
#include <assert.h>
#include <math.h>
#include <string.h>
static int close_to(float a,float b) { return fabsf(a-b)<0.0001f; }
int main(void) {
    SeatedOrigin origin={{0,0,0},0};
    XrPosef anchor={{0,0,0,1},{10,2,3}};
    XrView eyes[2]={0};
    EyeCamera output[2];
    for(int i=0;i<2;i++) {
        eyes[i].pose.orientation.w=1;
        eyes[i].pose.position.x=i?.032f:-.032f;
        eyes[i].fov=(XrFovf){-.9f,.75f,.8f,-.7f};
    }
    eyes[1].fov.angleLeft=-.75f;
    eyes[1].fov.angleRight=.9f;
    const XrViewStateFlags valid=XR_VIEW_STATE_POSITION_VALID_BIT|XR_VIEW_STATE_ORIENTATION_VALID_BIT;
    assert(cockpit_frame(origin,anchor,valid,eyes,.1f,100,output));
    for(int i=0;i<2;i++) {
        Matrix4 p=output[i].projection;
        assert(close_to(p.m[0][0]*tanf(eyes[i].fov.angleLeft)-p.m[0][2],-1));
        assert(close_to(p.m[1][1]*tanf(eyes[i].fov.angleUp)-p.m[1][2],1));
        assert(close_to((-0.1f*p.m[2][2]+p.m[2][3])/.1f,0));
        assert(close_to((-100*p.m[2][2]+p.m[2][3])/100,1));
        assert(close_to(output[i].view.m[0][3],-10-eyes[i].pose.position.x));
    }
    anchor.orientation=(XrQuaternionf){0,.70710678f,0,.70710678f};
    assert(cockpit_frame(origin,anchor,valid,eyes,.1f,100,output));
    /* Landmark 2m ahead of the turned vehicle is 2m in front of each eye. */
    for(int i=0;i<2;i++) {
        Matrix4 v=output[i].view;
        assert(close_to(v.m[2][0]*8+v.m[2][1]*2+v.m[2][2]*3+v.m[2][3],-2));
    }
    EyeCamera saved[2]; memcpy(saved,output,sizeof saved);
    assert(!cockpit_frame(origin,anchor,0,eyes,.1f,100,output));
    eyes[1].fov.angleRight=NAN;
    assert(!cockpit_frame(origin,anchor,valid,eyes,.1f,100,output));
    assert(!memcmp(saved,output,sizeof saved));
    return 0;
}
