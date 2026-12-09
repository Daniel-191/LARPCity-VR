#include "cockpit.h"
#include <math.h>
#include <string.h>

static int valid_pose(XrPosef pose) {
    XrQuaternionf q = pose.orientation;
    float norm = q.x*q.x + q.y*q.y + q.z*q.z + q.w*q.w;
    return fabsf(norm-1) < 0.0001f && isfinite(pose.position.x)
        && isfinite(pose.position.y) && isfinite(pose.position.z);
}

static Matrix4 inverse_pose(XrPosef pose) {
    XrQuaternionf q = pose.orientation;
    float x=q.x, y=q.y, z=q.z, w=q.w;
    Matrix4 a = {{ {1-2*(y*y+z*z), 2*(x*y+w*z), 2*(x*z-w*y), 0},
                   {2*(x*y-w*z), 1-2*(x*x+z*z), 2*(y*z+w*x), 0},
                   {2*(x*z+w*y), 2*(y*z-w*x), 1-2*(x*x+y*y), 0},
                   {0,0,0,1} }};
    for (int i=0; i<3; ++i) {
        const float *r = a.m[i];
        a.m[i][3] = -(r[0]*pose.position.x + r[1]*pose.position.y + r[2]*pose.position.z);
    }
    return a;
}

static Matrix4 multiply(Matrix4 a, Matrix4 b) {
    Matrix4 result = {0};
    for (int i=0; i<4; ++i)
        for (int j=0; j<4; ++j)
            for (int k=0; k<4; ++k)
                result.m[i][j] += a.m[i][k]*b.m[k][j];
    return result;
}

static int projection(XrFovf fov, float n, float f, Matrix4 *out) {
    const float half_pi = 1.57079632679f;
    if (!(fov.angleLeft > -half_pi && fov.angleRight < half_pi &&
          fov.angleLeft < fov.angleRight && fov.angleDown > -half_pi &&
          fov.angleUp < half_pi && fov.angleDown < fov.angleUp)) return 0;
    float l=tanf(fov.angleLeft), r=tanf(fov.angleRight);
    float b=tanf(fov.angleDown), t=tanf(fov.angleUp);
    *out = (Matrix4){{{2/(r-l),0,(r+l)/(r-l),0},
                      {0,2/(t-b),(t+b)/(t-b),0},
                      {0,0,-f/(f-n),-n*(f/(f-n))},{0,0,-1,0}}};
    return 1;
}

int cockpit_frame(SeatedOrigin origin, XrPosef anchor, XrViewStateFlags flags,
                  const XrView views[2], float n, float f, EyeCamera out[2]) {
    const XrViewStateFlags valid = XR_VIEW_STATE_POSITION_VALID_BIT | XR_VIEW_STATE_ORIENTATION_VALID_BIT;
    if ((flags & valid) != valid || !(n>0 && f>n && isfinite(f)) || !valid_pose(anchor)) return 0;
    EyeCamera pair[2];
    Matrix4 world_to_seat = inverse_pose(anchor);
    for (int i=0; i<2; ++i) {
        if (!valid_pose(views[i].pose) || !projection(views[i].fov,n,f,&pair[i].projection)) return 0;
        XrPosef relative = seated_eye(origin, views[i].pose);
        if (!valid_pose(relative)) return 0;
        pair[i].view = multiply(inverse_pose(relative), world_to_seat);
    }
    memcpy(out,pair,sizeof pair);
    return 1;
}
