#include "graphics.h"
#include <conio.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int check(XrResult result,const char *op){
    if(XR_SUCCEEDED(result))return 1;
    fprintf(stderr,"%s failed (%d)\n",op,(int)result);return 0;
}
#define OK(call) check((call),#call)

static int surfaces(Cockpit *c,XrInstance instance,XrSystemId system){
    uint32_t count=0;
    XrViewConfigurationView eyes[2]={{XR_TYPE_VIEW_CONFIGURATION_VIEW},{XR_TYPE_VIEW_CONFIGURATION_VIEW}};
    if(!OK(xrEnumerateViewConfigurationViews(instance,system,XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO,2,&count,eyes)) || count!=2)return 0;
    if(!OK(xrEnumerateSwapchainFormats(c->frame.session,0,&count,NULL)) || !count)return 0;
    int64_t *formats=calloc(count,sizeof(*formats));if(!formats)return 0;
    DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN;
    if(OK(xrEnumerateSwapchainFormats(c->frame.session,count,&count,formats))){
        for(UINT i=0;i<count;i++){
            if(formats[i]==DXGI_FORMAT_R8G8B8A8_UNORM_SRGB || formats[i]==DXGI_FORMAT_B8G8R8A8_UNORM_SRGB ||
               formats[i]==DXGI_FORMAT_R8G8B8A8_UNORM || formats[i]==DXGI_FORMAT_B8G8R8A8_UNORM){
                format=(DXGI_FORMAT)formats[i];break;
            }
        }
    }
    free(formats);
    if(format==DXGI_FORMAT_UNKNOWN){puts("No supported RGBA/BGRA render target.");return 0;}
    for(int i=0;i<2;i++){
        EyeSurface *s=&c->frame.eye[i];
        s->width=(int32_t)eyes[i].recommendedImageRectWidth;s->height=(int32_t)eyes[i].recommendedImageRectHeight;
        XrSwapchainCreateInfo info={XR_TYPE_SWAPCHAIN_CREATE_INFO};
        info.usageFlags=XR_SWAPCHAIN_USAGE_COLOR_ATTACHMENT_BIT;info.format=format;info.sampleCount=1;
        info.width=s->width;info.height=s->height;info.faceCount=info.arraySize=info.mipCount=1;
        if(!OK(xrCreateSwapchain(c->frame.session,&info,&s->chain)) || !create_targets(c,i,format))return 0;
    }
    return 1;
}
static int session_loop(Cockpit *c,XrInstance instance) {
    int running=0,exiting=0;
    puts("Look forward in your seat. Console controls: R recenter, S snapshot, Q quit.");
    for(;;){
        XrEventDataBuffer event={XR_TYPE_EVENT_DATA_BUFFER};
        XrResult result;
        while((result=xrPollEvent(instance,&event))==XR_SUCCESS){
            if(event.type==XR_TYPE_EVENT_DATA_INSTANCE_LOSS_PENDING){puts("Runtime shutting down.");return 0;}
            if(event.type==XR_TYPE_EVENT_DATA_REFERENCE_SPACE_CHANGE_PENDING){
                const XrEventDataReferenceSpaceChangePending *change=(const XrEventDataReferenceSpaceChangePending*)&event;
                if(change->referenceSpaceType==XR_REFERENCE_SPACE_TYPE_LOCAL)
                    c->frame.nextSpaceChange=change->changeTime;
            }
            if(event.type==XR_TYPE_EVENT_DATA_SESSION_STATE_CHANGED){
                XrSessionState state=((XrEventDataSessionStateChanged*)&event)->state;
                printf("Session state: %d\n",(int)state);
                if(state==XR_SESSION_STATE_READY && !running){
                    XrSessionBeginInfo info={XR_TYPE_SESSION_BEGIN_INFO};info.primaryViewConfigurationType=XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO;
                    if(!OK(xrBeginSession(c->frame.session,&info)))return 0;
                    running=1;c->frame.recenter=1;c->frame.snapshot=1;
                }
                if(state==XR_SESSION_STATE_STOPPING && running){
                    if(!OK(xrEndSession(c->frame.session)))return 0;
                    running=0;
                    if(exiting)return 1;
                }
                if(state==XR_SESSION_STATE_EXITING)return 1;
                if(state==XR_SESSION_STATE_LOSS_PENDING){puts("Headset session lost. Reopen the cockpit to reconnect.");return 0;}
            }
            event=(XrEventDataBuffer){XR_TYPE_EVENT_DATA_BUFFER};
        }
        if(result!=XR_EVENT_UNAVAILABLE && !OK(result))return 0;
        if(_kbhit()){
            int key=_getch();
            if(key=='r'||key=='R')c->frame.recenter=1;
            if(key=='s'||key=='S')c->frame.snapshot=1;
            if((key=='q'||key=='Q'||key==27) && !exiting){
                if(!running)return 1;
                if(!OK(xrRequestExitSession(c->frame.session)))return 0;
                exiting=1;
            }
        }
        if(running){if(!cockpit_render_frame(&c->frame))return 0;}
        else Sleep(20);
    }
}
int main(void){
    Cockpit c={0};XrInstance instance=XR_NULL_HANDLE;int status=1;
    XrInstanceCreateInfo info={XR_TYPE_INSTANCE_CREATE_INFO};
    const char *extension=XR_KHR_D3D11_ENABLE_EXTENSION_NAME;
    info.enabledExtensionCount=1;info.enabledExtensionNames=&extension;
    strcpy(info.applicationInfo.applicationName,"LarpCity Rift S cockpit");
    info.applicationInfo.apiVersion=XR_MAKE_VERSION(1,0,0);
    if(!OK(xrCreateInstance(&info,&instance)))goto done;
    XrSystemGetInfo get={XR_TYPE_SYSTEM_GET_INFO};get.formFactor=XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY;
    XrSystemId system=XR_NULL_SYSTEM_ID;
    if(!OK(xrGetSystem(instance,&get,&system)))goto done;
    PFN_xrGetD3D11GraphicsRequirementsKHR requirements=NULL;
    XrGraphicsRequirementsD3D11KHR req={XR_TYPE_GRAPHICS_REQUIREMENTS_D3D11_KHR};
    if(!OK(xrGetInstanceProcAddr(instance,"xrGetD3D11GraphicsRequirementsKHR",(PFN_xrVoidFunction*)&requirements)) ||
       !requirements || !OK(requirements(instance,system,&req)))goto done;
    if(!create_device(&c,&req)){puts("Could not create D3D11 device on headset runtime adapter.");goto done;}
    XrGraphicsBindingD3D11KHR binding={XR_TYPE_GRAPHICS_BINDING_D3D11_KHR};binding.device=c.device;
    XrSessionCreateInfo session={XR_TYPE_SESSION_CREATE_INFO};session.systemId=system;session.next=&binding;
    if(!OK(xrCreateSession(instance,&session,&c.frame.session)))goto done;
    XrReferenceSpaceCreateInfo space={XR_TYPE_REFERENCE_SPACE_CREATE_INFO};space.poseInReferenceSpace.orientation.w=1;
    space.referenceSpaceType=XR_REFERENCE_SPACE_TYPE_LOCAL;
    if(!OK(xrCreateReferenceSpace(c.frame.session,&space,&c.frame.local)))goto done;
    space.referenceSpaceType=XR_REFERENCE_SPACE_TYPE_VIEW;
    if(!OK(xrCreateReferenceSpace(c.frame.session,&space,&c.frame.head)))goto done;
    if(!surfaces(&c,instance,system) || !init_scene(&c)){puts("Cockpit graphics initialization failed.");goto done;}
    c.frame.renderer=&c;c.frame.draw=draw_scene;
    c.frame.snapshotEverySecond=getenv("COCKPIT_SNAPSHOTS")!=NULL;
    status=session_loop(&c,instance)?0:1;
done:
    close_graphics(&c);
    for(int i=0;i<2;i++)if(c.frame.eye[i].chain)xrDestroySwapchain(c.frame.eye[i].chain);
    if(c.frame.head)xrDestroySpace(c.frame.head);
    if(c.frame.local)xrDestroySpace(c.frame.local);
    if(c.frame.session)xrDestroySession(c.frame.session);
    if(c.context)ID3D11DeviceContext_Release(c.context);
    if(c.device)ID3D11Device_Release(c.device);
    if(instance)xrDestroyInstance(instance);
    return status;
}
