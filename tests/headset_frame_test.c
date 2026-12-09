#include "../src/headset/frame.h"
#include <assert.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

/* Deterministic runtime double. Each call must follow the real OpenXR frame contract. */
static int phase, acquired, ready, releases, draws, layers, head_locations;
static int visible=1, tracked=1, fail_eye=-1;
static XrTime display_time=100;
static XrSwapchain current;
/* OpenXR declares these bits as static const objects, which MSVC C rejects in a static initializer. */
#define VALID_VIEW_FLAGS (XR_VIEW_STATE_POSITION_VALID_BIT|XR_VIEW_STATE_ORIENTATION_VALID_BIT)

XrResult xrWaitFrame(XrSession s,const XrFrameWaitInfo *i,XrFrameState *f){
    (void)s;(void)i;assert(phase==0);phase=1;f->predictedDisplayTime=++display_time;f->shouldRender=visible;return XR_SUCCESS;
}
XrResult xrBeginFrame(XrSession s,const XrFrameBeginInfo *i){
    (void)s;(void)i;assert(phase==1);phase=2;return XR_SUCCESS;
}
XrResult xrLocateViews(XrSession s,const XrViewLocateInfo *i,XrViewState *state,uint32_t cap,uint32_t *n,XrView *v){
    (void)s;assert(phase==2 && visible && cap==2 && i->displayTime==display_time);
    *n=2;state->viewStateFlags=tracked?VALID_VIEW_FLAGS:0;
    for(int j=0;j<2;j++){
        v[j].pose=(XrPosef){{0,0,0,1},{2+(j?.032f:-.032f),3,4}};
        v[j].fov=(XrFovf){-.8f,.8f,.7f,-.7f};
    }
    return XR_SUCCESS;
}
XrResult xrLocateSpace(XrSpace a,XrSpace b,XrTime t,XrSpaceLocation *p){
    (void)a;(void)b;assert(phase==2 && t==display_time);head_locations++;
    p->pose=(XrPosef){{0,0,0,1},{2,3,4}};
    p->locationFlags=XR_SPACE_LOCATION_POSITION_VALID_BIT|XR_SPACE_LOCATION_ORIENTATION_VALID_BIT;return XR_SUCCESS;
}
XrResult xrAcquireSwapchainImage(XrSwapchain s,const XrSwapchainImageAcquireInfo *i,uint32_t *index){
    (void)i;assert(!acquired && phase==2);acquired=1;current=s;*index=1;return XR_SUCCESS;
}
XrResult xrWaitSwapchainImage(XrSwapchain s,const XrSwapchainImageWaitInfo *i){
    assert(acquired && !ready && current==s && i->timeout==XR_INFINITE_DURATION);ready=1;return XR_SUCCESS;
}
XrResult xrReleaseSwapchainImage(XrSwapchain s,const XrSwapchainImageReleaseInfo *i){
    (void)i;assert(acquired && ready && current==s);releases++;acquired=ready=0;return XR_SUCCESS;
}
static int draw(void *p,int eye,uint32_t image,const EyeCamera *camera){
    (void)p;assert(acquired && ready && image==1);
    assert(fabsf(camera->view.m[0][3]-(eye?-.032f:.032f))<.0001f);
    draws++;return eye!=fail_eye;
}
XrResult xrEndFrame(XrSession s,const XrFrameEndInfo *e){
    (void)s;assert(phase==2 && !acquired && e->displayTime==display_time);
    phase=0;layers=e->layerCount;
    if(layers){
        const XrCompositionLayerProjection *p=(const XrCompositionLayerProjection*)e->layers[0];
        assert(layers==1 && p->viewCount==2);
        assert(p->views[0].subImage.swapchain!=p->views[1].subImage.swapchain);
        assert(p->views[0].pose.position.y==3 && p->views[1].subImage.imageRect.extent.width==1024);
    }
    return XR_SUCCESS;
}
int main(void){
    CockpitSession s={0};s.recenter=1;s.draw=draw;
    for(int i=0;i<2;i++)s.eye[i]=(EyeSurface){(XrSwapchain)(uintptr_t)(i+1),1024,960};
    assert(cockpit_render_frame(&s) && layers==1 && draws==2 && releases==2 && s.submitted==1);
    visible=0;assert(cockpit_render_frame(&s) && layers==0 && draws==2);
    visible=1;tracked=0;assert(cockpit_render_frame(&s) && !layers && draws==2);
    tracked=1;s.nextSpaceChange=display_time+2;
    assert(cockpit_render_frame(&s) && layers && head_locations==1);
    assert(cockpit_render_frame(&s) && layers && head_locations==2);
    fail_eye=1;assert(!cockpit_render_frame(&s) && !layers && releases==8 && s.submitted==3);
    return 0;
}
