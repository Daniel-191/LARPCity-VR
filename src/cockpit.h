#ifndef LARPCITY_COCKPIT_H
#define LARPCITY_COCKPIT_H
#include "seated_view.h"

/* Renderer-neutral world in metres, +Y up, -Z forward. Matrices are row-major
   and multiply column vectors. Depth after projection runs from 0 to 1. */
typedef struct { float m[4][4]; } Matrix4;
typedef struct { Matrix4 view, projection; } EyeCamera;

/* seat_anchor is the world pose of the driver's neutral eye centre.
   On invalid tracking or geometry, leave both output views untouched. */
int cockpit_frame(SeatedOrigin origin, XrPosef seat_anchor,
                  XrViewStateFlags flags, const XrView views[2],
                  float near_z, float far_z, EyeCamera out[2]);
#endif
