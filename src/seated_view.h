#ifndef LARPCITY_SEATED_VIEW_H
#define LARPCITY_SEATED_VIEW_H
#include <openxr/openxr.h>

/* Input poses share an OpenXR reference space (+Y up, metres, unit quaternions).
   Capture once on recenter. Apply to each located eye of the same frame. */
typedef struct { XrVector3f origin; float yaw; } SeatedOrigin;
int seated_recenter(SeatedOrigin *seat, XrPosef head);
XrPosef seated_eye(SeatedOrigin seat, XrPosef eye);
#endif
