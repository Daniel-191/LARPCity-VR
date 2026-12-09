#include "cockpit.h"
#include <math.h>

/* One reusable camera pair for the desktop simulation. The host reads row-major floats. */
static EyeCamera pair[2];
const EyeCamera *desktop_camera(float x,float height,float z,float body_yaw,
                                float look_yaw,float pitch,float aspect) {
    XrPosef anchor={{0,sinf(body_yaw/2),0,cosf(body_yaw/2)},{x,height,z}};
    SeatedOrigin origin={{0,0,0},0};
    float sy=sinf(look_yaw/2), cy=cosf(look_yaw/2), sp=sinf(pitch/2), cp=cosf(pitch/2);
    XrView eyes[2]={0};
    for(int i=0;i<2;i++) {
        float offset=i?.032f:-.032f;
        eyes[i].pose.orientation=(XrQuaternionf){cy*sp,sy*cp,-sy*sp,cy*cp};
        eyes[i].pose.position=(XrVector3f){cosf(look_yaw)*offset,0,-sinf(look_yaw)*offset};
        float side=atanf(tanf(.67f)*aspect);
        eyes[i].fov=(XrFovf){-side,side,.67f,-.67f};
    }
    if(!cockpit_frame(origin,anchor,XR_VIEW_STATE_POSITION_VALID_BIT|XR_VIEW_STATE_ORIENTATION_VALID_BIT,
                      eyes,.06f,300,pair)) return 0;
    return pair;
}
