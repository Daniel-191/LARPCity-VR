#ifndef RIFT_WINDOWS_H
#define RIFT_WINDOWS_H
#define COBJMACROS
#define XR_USE_PLATFORM_WIN32
#define XR_USE_GRAPHICS_API_D3D11
#include <windows.h>
#include <d3d11.h>
#include <dxgi1_2.h>
#include <d3dcompiler.h>
#include "frame.h"
#include <openxr/openxr_platform.h>
typedef struct {
    ID3D11Device *device;
    ID3D11DeviceContext *context;
    ID3D11VertexShader *vs;
    ID3D11PixelShader *ps;
    ID3D11InputLayout *layout;
    ID3D11Buffer *buffer;
    ID3D11RenderTargetView **targets[2];
    UINT count[2];
    CockpitSession frame;
} Cockpit;
int create_device(Cockpit *c,const XrGraphicsRequirementsD3D11KHR *requirements);
int init_scene(Cockpit *c);
int create_targets(Cockpit *c,int eye,DXGI_FORMAT format);
int draw_scene(void *ptr,int eye,uint32_t image,const EyeCamera *camera);
void close_graphics(Cockpit *c);
#endif
