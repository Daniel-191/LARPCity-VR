#include "graphics.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>

int create_device(Cockpit *c,const XrGraphicsRequirementsD3D11KHR *req) {
    IDXGIFactory1 *factory=NULL;
    if(FAILED(CreateDXGIFactory1(&IID_IDXGIFactory1,(void**)&factory))) return 0;
    IDXGIAdapter1 *adapter=NULL;
    for(UINT i=0;IDXGIFactory1_EnumAdapters1(factory,i,&adapter)==S_OK;i++) {
        DXGI_ADAPTER_DESC1 desc;
        if(SUCCEEDED(IDXGIAdapter1_GetDesc1(adapter,&desc)) &&
           !memcmp(&desc.AdapterLuid,&req->adapterLuid,sizeof(LUID))) {
            D3D_FEATURE_LEVEL levels[]={D3D_FEATURE_LEVEL_11_1,D3D_FEATURE_LEVEL_11_0};
            UINT n=req->minFeatureLevel>D3D_FEATURE_LEVEL_11_0?1:2;
            if(req->minFeatureLevel<=levels[0])
                D3D11CreateDevice((IDXGIAdapter*)adapter,D3D_DRIVER_TYPE_UNKNOWN,NULL,0,levels,n,
                                  D3D11_SDK_VERSION,&c->device,NULL,&c->context);
            IDXGIAdapter1_Release(adapter);break;
        }
        IDXGIAdapter1_Release(adapter);
    }
    IDXGIFactory1_Release(factory);
    return c->device!=NULL;
}
typedef struct {float position[4],color[3];} Vertex;
enum {MAX_VERTICES=256};
static ID3DBlob *shader(const char *source,const char *entry,const char *profile) {
    ID3DBlob *code=NULL,*error=NULL;
    HRESULT result=D3DCompile(source,strlen(source),NULL,NULL,NULL,entry,profile,0,0,&code,&error);
    if(error){fprintf(stderr,"%s\n",(char*)ID3D10Blob_GetBufferPointer(error));ID3D10Blob_Release(error);}
    return SUCCEEDED(result)?code:NULL;
}
int init_scene(Cockpit *c) {
    const char *source="struct V{float4 p:POSITION;float3 c:COLOR;};"
        "struct P{float4 p:SV_POSITION;float3 c:COLOR;};"
        "P vs(V v){P o;o.p=v.p;o.c=v.c;return o;}float4 ps(P v):SV_TARGET{return float4(v.c,1);}";
    ID3DBlob *vs=shader(source,"vs","vs_5_0"),*ps=shader(source,"ps","ps_5_0");
    D3D11_INPUT_ELEMENT_DESC fields[]={{"POSITION",0,DXGI_FORMAT_R32G32B32A32_FLOAT,0,0,0,0},
                                       {"COLOR",0,DXGI_FORMAT_R32G32B32_FLOAT,0,16,0,0}};
    int ok=vs && ps &&
        SUCCEEDED(ID3D11Device_CreateVertexShader(c->device,ID3D10Blob_GetBufferPointer(vs),ID3D10Blob_GetBufferSize(vs),NULL,&c->vs)) &&
        SUCCEEDED(ID3D11Device_CreatePixelShader(c->device,ID3D10Blob_GetBufferPointer(ps),ID3D10Blob_GetBufferSize(ps),NULL,&c->ps)) &&
        SUCCEEDED(ID3D11Device_CreateInputLayout(c->device,fields,2,ID3D10Blob_GetBufferPointer(vs),ID3D10Blob_GetBufferSize(vs),&c->layout));
    if(vs)ID3D10Blob_Release(vs);
    if(ps)ID3D10Blob_Release(ps);
    D3D11_BUFFER_DESC desc={0};desc.ByteWidth=sizeof(Vertex)*MAX_VERTICES;desc.BindFlags=D3D11_BIND_VERTEX_BUFFER;
    return ok && SUCCEEDED(ID3D11Device_CreateBuffer(c->device,&desc,NULL,&c->buffer));
}
int create_targets(Cockpit *c,int eye,DXGI_FORMAT format) {
    EyeSurface *s=&c->frame.eye[eye];uint32_t count=0;
    if(XR_FAILED(xrEnumerateSwapchainImages(s->chain,0,&count,NULL)) || !count) return 0;
    XrSwapchainImageD3D11KHR *images=calloc(count,sizeof(*images));
    c->targets[eye]=calloc(count,sizeof(*c->targets[eye]));
    c->count[eye]=count;
    if(!images || !c->targets[eye]){free(images);return 0;}
    for(UINT i=0;i<count;i++) images[i].type=XR_TYPE_SWAPCHAIN_IMAGE_D3D11_KHR;
    int ok=XR_SUCCEEDED(xrEnumerateSwapchainImages(s->chain,count,&count,(XrSwapchainImageBaseHeader*)images));
    D3D11_RENDER_TARGET_VIEW_DESC desc={0};desc.Format=format;desc.ViewDimension=D3D11_RTV_DIMENSION_TEXTURE2D;
    for(UINT i=0;ok && i<count;i++)
        ok=SUCCEEDED(ID3D11Device_CreateRenderTargetView(c->device,(ID3D11Resource*)images[i].texture,&desc,&c->targets[eye][i]));
    free(images);return ok;
}
static void transform(const Matrix4 *m,const float in[4],float out[4]) {
    for(int i=0;i<4;i++){out[i]=0;for(int j=0;j<4;j++)out[i]+=m->m[i][j]*in[j];}
}
typedef struct {Vertex v[MAX_VERTICES];UINT n;const EyeCamera *camera;} Lines;
static void line(Lines *l,XrVector3f a,XrVector3f b,const float rgb[3]) {
    if(l->n+2>MAX_VERTICES)return;
    XrVector3f endpoints[]={a,b};
    for(int k=0;k<2;k++){
        XrVector3f p=endpoints[k];float world[]={p.x,p.y,p.z,1},eye[4];
        Vertex *v=&l->v[l->n++];transform(&l->camera->view,world,eye);
        transform(&l->camera->projection,eye,v->position);memcpy(v->color,rgb,sizeof(v->color));
    }
}
int draw_scene(void *ptr,int eye,uint32_t image,const EyeCamera *camera) {
    Cockpit *c=ptr;if(image>=c->count[eye])return 0;
    Lines l={0};l.camera=camera;
    const float dash[]={1,.45f,.14f},road[]={.3f,.75f,.85f};
    XrVector3f corners[]={{-.68f,-.16f,-.65f},{.68f,-.16f,-.65f},{.68f,.5f,-.92f},{-.68f,.5f,-.92f}};
    for(int i=0;i<4;i++)line(&l,corners[i],corners[(i+1)%4],dash);
    for(int i=0;i<32;i++){
        float a=i*.19634954f,b=(i+1)*.19634954f;
        line(&l,(XrVector3f){.17f*cosf(a),-.23f+.17f*sinf(a),-.48f},
                (XrVector3f){.17f*cosf(b),-.23f+.17f*sinf(b),-.48f},dash);
    }
    for(int x=-4;x<=4;x+=4)line(&l,(XrVector3f){x,-1,2},(XrVector3f){x,-1,-45},road);
    for(int z=-4;z>=-40;z-=4)line(&l,(XrVector3f){-4,-1,z},(XrVector3f){4,-1,z},road);
    line(&l,(XrVector3f){1,-1,-8},(XrVector3f){1,1,-8},road);
    line(&l,(XrVector3f){.5f,1,-8},(XrVector3f){1.5f,1,-8},road);
    ID3D11DeviceContext *ctx=c->context;
    ID3D11RenderTargetView *target=c->targets[eye][image];
    const float clear[]={.018f,.035f,.055f,1};
    ID3D11DeviceContext_ClearRenderTargetView(ctx,target,clear);
    ID3D11DeviceContext_OMSetRenderTargets(ctx,1,&target,NULL);
    D3D11_VIEWPORT vp={0,0,(float)c->frame.eye[eye].width,(float)c->frame.eye[eye].height,0,1};
    ID3D11DeviceContext_RSSetViewports(ctx,1,&vp);
    D3D11_BOX area={0,0,0,l.n*sizeof(Vertex),1,1};
    ID3D11DeviceContext_UpdateSubresource(ctx,(ID3D11Resource*)c->buffer,0,&area,l.v,0,0);
    UINT stride=sizeof(Vertex),offset=0;
    ID3D11DeviceContext_IASetVertexBuffers(ctx,0,1,&c->buffer,&stride,&offset);
    ID3D11DeviceContext_IASetInputLayout(ctx,c->layout);
    ID3D11DeviceContext_IASetPrimitiveTopology(ctx,D3D11_PRIMITIVE_TOPOLOGY_LINELIST);
    ID3D11DeviceContext_VSSetShader(ctx,c->vs,NULL,0);ID3D11DeviceContext_PSSetShader(ctx,c->ps,NULL,0);
    ID3D11DeviceContext_Draw(ctx,l.n,0);ID3D11DeviceContext_OMSetRenderTargets(ctx,0,NULL,NULL);
    return SUCCEEDED(ID3D11Device_GetDeviceRemovedReason(c->device));
}
void close_graphics(Cockpit *c) {
    if(c->context)ID3D11DeviceContext_ClearState(c->context);
    for(int i=0;i<2;i++) if(c->targets[i]){
        for(UINT j=0;j<c->count[i];j++) if(c->targets[i][j])ID3D11RenderTargetView_Release(c->targets[i][j]);
        free(c->targets[i]);
    }
    if(c->buffer)ID3D11Buffer_Release(c->buffer);
    if(c->layout)ID3D11InputLayout_Release(c->layout);
    if(c->ps)ID3D11PixelShader_Release(c->ps);
    if(c->vs)ID3D11VertexShader_Release(c->vs);
    if(c->context)ID3D11DeviceContext_Flush(c->context);
}
