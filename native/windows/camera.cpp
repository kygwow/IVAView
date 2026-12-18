#define NOMINMAX
#define WIN32_LEAN_AND_MEAN
#include <algorithm>
#include <windows.h>
#include <wincodec.h>
#include <wrl/client.h>
#include <libraw/libraw.h>
#include <memory>
#include <vector>
#include "still_api.h"

using Microsoft::WRL::ComPtr;
using Picture=std::unique_ptr<libraw_processed_image_t,decltype(&libraw_dcraw_clear_mem)>;

// The thumbnail worker needs only the camera's embedded preview, when available.
static bool embedded(libraw_data_t* raw,StillBuffer* out){
    if(libraw_unpack_thumb(raw))return false;
    int status=0;
    Picture p(libraw_dcraw_make_mem_thumb(raw,&status),libraw_dcraw_clear_mem);
    if(status || !p || p->type!=LIBRAW_IMAGE_JPEG || !p->data_size)return false;
    ComPtr<IWICImagingFactory> factory;
    ComPtr<IWICStream> stream;
    ComPtr<IWICBitmapDecoder> decoder;
    ComPtr<IWICBitmapFrameDecode> frame;
    ComPtr<IWICBitmapScaler> scaler;
    ComPtr<IWICFormatConverter> rgb;
    UINT w=0,h=0;
    if(FAILED(CoCreateInstance(CLSID_WICImagingFactory,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&factory))) ||
       FAILED(factory->CreateStream(&stream)) || FAILED(stream->InitializeFromMemory(p->data,p->data_size)) ||
       FAILED(factory->CreateDecoderFromStream(stream.Get(),nullptr,WICDecodeMetadataCacheOnDemand,&decoder)) ||
       FAILED(decoder->GetFrame(0,&frame)) || FAILED(frame->GetSize(&w,&h)) || !w || !h)return false;
    auto scale=std::min(1.,320./std::max(w,h));
    w=std::max(1u,UINT(w*scale));h=std::max(1u,UINT(h*scale));
    if(FAILED(factory->CreateBitmapScaler(&scaler)) ||
       FAILED(scaler->Initialize(frame.Get(),w,h,WICBitmapInterpolationModeLinear)) ||
       FAILED(factory->CreateFormatConverter(&rgb)) ||
       FAILED(rgb->Initialize(scaler.Get(),GUID_WICPixelFormat24bppRGB,WICBitmapDitherTypeNone,
                              nullptr,0,WICBitmapPaletteTypeCustom)))return false;
    std::vector<BYTE> data(w*h*3);
    if(FAILED(rgb->CopyPixels(nullptr,w*3,UINT(data.size()),data.data())) ||
       !out->allocate(out,w,h,3,8,false))return false;
    std::copy(data.begin(),data.end(),out->samples);
    return true;
}

IVA_STILL {
    try{
        std::unique_ptr<libraw_data_t,decltype(&libraw_close)> ctx(libraw_init(0),libraw_close);
        auto raw=ctx.get();
        if(!raw || libraw_open_wfile(raw,path))return false;
        if(preview && embedded(raw,out))return true;
        if(uint64_t(libraw_get_raw_width(raw))*libraw_get_raw_height(raw)>200000000)return false;
        if(libraw_unpack(raw))return false;
        libraw_set_output_bps(raw,16);
        libraw_set_output_color(raw,1);
        if(libraw_get_cam_mul(raw,0)>0 && libraw_get_cam_mul(raw,1)>0 && libraw_get_cam_mul(raw,2)>0){
            for(int c=0;c<4;c++)libraw_set_user_mul(raw,c,libraw_get_cam_mul(raw,c));
        }
        if(libraw_dcraw_process(raw))return false;
        int status=0;
        Picture p(libraw_dcraw_make_mem_image(raw,&status),libraw_dcraw_clear_mem);
        if(!p || status || p->type!=LIBRAW_IMAGE_BITMAP || p->bits!=16 ||
           (p->colors!=3 && p->colors!=1) ||
           p->data_size!=uint64_t(p->width)*p->height*p->colors*2 ||
           !out->allocate(out,p->width,p->height,p->colors,16,false))return false;
        memcpy(out->samples,p->data,p->data_size);
        return true;
    }catch(...){return false;}
}
