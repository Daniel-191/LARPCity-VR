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
    /* Status counters, printed about once a second. */
    unsigned drawn,skipped;
    XrTime lastReport;
    XrPosef lastEye;
    /* Set to save the next left-eye image; snapshotEverySecond (COCKPIT_SNAPSHOTS=1) numbers them. */
    int snapshot,snapshotEverySecond;
    unsigned snapshots;
} CockpitSession;
int cockpit_render_frame(CockpitSession *session);
#endif
