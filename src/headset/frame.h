#ifndef RIFT_FRAME_H
#define RIFT_FRAME_H
#include "../cockpit.h"
typedef struct {
    XrSwapchain chain;
    int32_t width,height;
} EyeSurface;
typedef int (*DrawEye)(void *renderer,int eye,uint32_t image,const EyeCamera *camera);
typedef struct {
    XrSession session;
    XrSpace local,head;
    EyeSurface eye[2];
    SeatedOrigin seat;
    int recenter;
    XrTime nextSpaceChange;
    DrawEye draw;
    void *renderer;
    unsigned submitted;
} CockpitSession;
int cockpit_render_frame(CockpitSession *session);
#endif
