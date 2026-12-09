#include "seated_view.h"
#include <assert.h>
#include <math.h>
static int near(float a, float b) { return fabsf(a-b) < 0.0001f; }
int main(void) {
    XrPosef head = {{0,0.70710678f,0,0.70710678f},{5,2,3}};
    SeatedOrigin seat;
    assert(seated_recenter(&seat, head));
    XrPosef left = head, right = head;
    left.position.z += .032f;
    right.position.z -= .032f;
    left = seated_eye(seat, left);
    right = seated_eye(seat, right);
    assert(near(left.position.x,-.032f) && near(right.position.x,.032f));
    assert(near(left.position.y,0) && near(left.position.z,0));
    assert(near(left.orientation.w,1) && near(left.orientation.y,0));
    head.orientation = (XrQuaternionf){.70710678f,0,0,.70710678f};
    head.position.y = 8;
    assert(!seated_recenter(&seat, head) && near(seat.origin.y,2));
    return 0;
}
