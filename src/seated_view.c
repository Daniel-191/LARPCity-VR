#include "seated_view.h"
#include <math.h>

int seated_recenter(SeatedOrigin *seat, XrPosef head) {
    XrQuaternionf q = head.orientation;
    float forward_x = -2 * (q.x*q.z + q.w*q.y);
    float forward_z = 2 * (q.x*q.x + q.y*q.y) - 1;
    if (forward_x*forward_x + forward_z*forward_z < 0.0001f) return 0;
    seat->origin = head.position;
    seat->yaw = atan2f(-forward_x, -forward_z);
    return 1;
}

XrPosef seated_eye(SeatedOrigin seat, XrPosef eye) {
    float x = eye.position.x - seat.origin.x;
    float z = eye.position.z - seat.origin.z;
    float c = cosf(seat.yaw), s = sinf(seat.yaw);
    eye.position.x = c*x - s*z;
    eye.position.y -= seat.origin.y;
    eye.position.z = s*x + c*z;
    /* Pre-multiply orientation by the inverse recenter yaw. */
    float h = cosf(-seat.yaw/2), k = sinf(-seat.yaw/2);
    XrQuaternionf q = eye.orientation;
    eye.orientation = (XrQuaternionf){h*q.x + k*q.z, h*q.y + k*q.w,
                                      h*q.z - k*q.x, h*q.w - k*q.y};
    return eye;
}
