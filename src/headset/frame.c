#include "frame.h"
#include <stdio.h>

static int checked(XrResult result,const char *operation) {
    if (XR_SUCCEEDED(result)) return 1;
    fprintf(stderr,"%s failed (%d)\n",operation,(int)result);
    return 0;
}
#define XR_OK(call) checked((call),#call)

static int render_views(CockpitSession *s,XrTime time,XrCompositionLayerProjectionView out[2]) {
    XrViewLocateInfo locate={XR_TYPE_VIEW_LOCATE_INFO};
    locate.displayTime=time; locate.space=s->local;
    locate.viewConfigurationType=XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO;
    XrViewState state={XR_TYPE_VIEW_STATE};
    XrView views[2]={{XR_TYPE_VIEW},{XR_TYPE_VIEW}};
    uint32_t count=0;
    if(!XR_OK(xrLocateViews(s->session,&locate,&state,2,&count,views))) return -1;
    const XrViewStateFlags valid=XR_VIEW_STATE_POSITION_VALID_BIT|XR_VIEW_STATE_ORIENTATION_VALID_BIT;
    if(count!=2 || (state.viewStateFlags&valid)!=valid) return 0;
    if(s->nextSpaceChange && time>=s->nextSpaceChange){
        s->recenter=1;s->nextSpaceChange=0;
    }
    if(s->recenter) {
        XrSpaceLocation head={XR_TYPE_SPACE_LOCATION};
        if(!XR_OK(xrLocateSpace(s->head,s->local,time,&head))) return -1;
        XrSpaceLocationFlags needed=XR_SPACE_LOCATION_POSITION_VALID_BIT|XR_SPACE_LOCATION_ORIENTATION_VALID_BIT;
        if((head.locationFlags&needed)!=needed || !seated_recenter(&s->seat,head.pose)) return 0;
        s->recenter=0;
    }
    XrPosef anchor={{0,0,0,1},{0,0,0}};
    EyeCamera camera[2];
    if(!cockpit_frame(s->seat,anchor,state.viewStateFlags,views,.05f,100,camera)) return 0;
    for(int i=0;i<2;i++) {
        EyeSurface *surface=&s->eye[i];
        XrSwapchainImageAcquireInfo acquire={XR_TYPE_SWAPCHAIN_IMAGE_ACQUIRE_INFO};
        XrSwapchainImageWaitInfo wait={XR_TYPE_SWAPCHAIN_IMAGE_WAIT_INFO};
        wait.timeout=XR_INFINITE_DURATION;
        XrSwapchainImageReleaseInfo release={XR_TYPE_SWAPCHAIN_IMAGE_RELEASE_INFO};
        uint32_t image=0;
        if(!XR_OK(xrAcquireSwapchainImage(surface->chain,&acquire,&image))) return -1;
        XrResult waited=xrWaitSwapchainImage(surface->chain,&wait);
        if(waited!=XR_SUCCESS) {fprintf(stderr,"Image wait ended: %d\n",(int)waited);return -1;}
        int drawn=s->draw(s->renderer,i,image,&camera[i]);
        if(!XR_OK(xrReleaseSwapchainImage(surface->chain,&release)) || !drawn) return -1;
        out[i].pose=views[i].pose; out[i].fov=views[i].fov;
        if(i==0) s->lastEye=views[0].pose;
        out[i].subImage.swapchain=surface->chain;
        out[i].subImage.imageRect.extent=(XrExtent2Di){surface->width,surface->height};
    }
    return 1;
}
int cockpit_render_frame(CockpitSession *s) {
    XrFrameWaitInfo wait={XR_TYPE_FRAME_WAIT_INFO};
    XrFrameState state={XR_TYPE_FRAME_STATE};
    XrFrameBeginInfo begin={XR_TYPE_FRAME_BEGIN_INFO};
    if(!XR_OK(xrWaitFrame(s->session,&wait,&state)) || !XR_OK(xrBeginFrame(s->session,&begin))) return 0;
    XrCompositionLayerProjectionView views[2]={{XR_TYPE_COMPOSITION_LAYER_PROJECTION_VIEW},{XR_TYPE_COMPOSITION_LAYER_PROJECTION_VIEW}};
    int rendered=state.shouldRender?render_views(s,state.predictedDisplayTime,views):0;
    XrCompositionLayerProjection layer={XR_TYPE_COMPOSITION_LAYER_PROJECTION};
    layer.space=s->local; layer.viewCount=2; layer.views=views;
    const XrCompositionLayerBaseHeader *layers[]={(const XrCompositionLayerBaseHeader*)&layer};
    XrFrameEndInfo end={XR_TYPE_FRAME_END_INFO};
    end.displayTime=state.predictedDisplayTime;end.environmentBlendMode=XR_ENVIRONMENT_BLEND_MODE_OPAQUE;
    end.layerCount=rendered==1?1:0;end.layers=end.layerCount?layers:NULL;
    if(!XR_OK(xrEndFrame(s->session,&end))) return 0;
    if(rendered==1 && s->submitted++==0) puts("First stereo cockpit frame submitted.");
    if(rendered==1) s->drawn++; else s->skipped++;
    if(state.predictedDisplayTime-s->lastReport>=1000000000) {
        XrVector3f p=s->lastEye.position; XrQuaternionf q=s->lastEye.orientation;
        printf("frames drawn %u, skipped %u | left eye at %.3f %.3f %.3f m, turn %.2f %.2f %.2f %.2f\n",
               s->drawn,s->skipped,p.x,p.y,p.z,q.x,q.y,q.z,q.w);
        fflush(stdout);
        s->drawn=s->skipped=0; s->lastReport=state.predictedDisplayTime;
        if(s->snapshotEverySecond) s->snapshot=1;
    }
    return rendered>=0;
}
