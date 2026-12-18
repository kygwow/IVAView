// Windows Explorer loads this provider in a separate host. It only receives a stream.
#define NOMINMAX
#include <windows.h>
#include <wincodec.h>
#include <wrl/client.h>
#include <cstdint>
#include <vector>
#include <algorithm>
using Microsoft::WRL::ComPtr;
using std::vector;
using std::min;
using std::max;
using Pixel = uint32_t;
static void check(HRESULT hr) { if (FAILED(hr)) throw hr; }
#include <thumbcache.h>
#include <shobjidl.h>
#include <atomic>

static std::atomic<long> live{0};
static const CLSID provider={0x76042778,0x7292,0x4256,{0xb8,0x37,0x3d,0x4e,0xb6,0x04,0x20,0xb9}};

struct Thumbnail final : IThumbnailProvider,IInitializeWithStream {
    std::atomic<ULONG> refs{1};
    ComPtr<IStream> stream;
    Thumbnail(){++live;}
    ~Thumbnail(){--live;}
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID id,void** out) override {
        if(!out)return E_POINTER;
        *out=nullptr;
        if(id==IID_IUnknown || id==__uuidof(IThumbnailProvider))*out=static_cast<IThumbnailProvider*>(this);
        else if(id==__uuidof(IInitializeWithStream))*out=static_cast<IInitializeWithStream*>(this);
        else return E_NOINTERFACE;
        AddRef();return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override{return ++refs;}
    ULONG STDMETHODCALLTYPE Release() override{auto n=--refs;if(!n)delete this;return n;}
    HRESULT STDMETHODCALLTYPE Initialize(IStream* input,DWORD) override {
        if(!input)return E_POINTER;
        if(stream)return HRESULT_FROM_WIN32(ERROR_ALREADY_INITIALIZED);
        stream=input;return S_OK;
    }
    HRESULT STDMETHODCALLTYPE GetThumbnail(UINT size,HBITMAP* bitmap,WTS_ALPHATYPE* alpha) override {
        if(!bitmap || !alpha)return E_POINTER;
        *bitmap=nullptr;*alpha=WTSAT_RGB;
        if(!stream || !size)return E_INVALIDARG;
        try {
            check(stream->Seek({},STREAM_SEEK_SET,nullptr));
            ComPtr<IWICImagingFactory> factory;
            check(CoCreateInstance(CLSID_WICImagingFactory,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&factory)));
            ComPtr<IWICBitmapDecoder> decoder;
            check(factory->CreateDecoderFromStream(stream.Get(),nullptr,WICDecodeMetadataCacheOnDemand,&decoder));
            ComPtr<IWICBitmapFrameDecode> src;
            check(decoder->GetFrame(0,&src));
            UINT w,h;
            check(src->GetSize(&w,&h));
            if(!w || !h || uint64_t(w)*h>400000000 || w>1000000 || h>1000000)return E_FAIL;
            double ratio=min(1.,double(min(size,1024u))/max(w,h));
            UINT x=max(1u,UINT(w*ratio)),y=max(1u,UINT(h*ratio));
            WICPixelFormatGUID format;
            check(src->GetPixelFormat(&format));
            ComPtr<IWICBitmapScaler> scaler;
            check(factory->CreateBitmapScaler(&scaler));
            check(scaler->Initialize(src.Get(),x,y,WICBitmapInterpolationModeNearestNeighbor));
            vector<Pixel> rgb(x*y);
            if(format==GUID_WICPixelFormat16bppGray) {
                vector<uint16_t> values(x*y);
                ComPtr<IWICBitmapSource> gray;
                check(WICConvertBitmapSource(GUID_WICPixelFormat16bppGray,scaler.Get(),&gray));
                check(gray->CopyPixels(nullptr,x*2,x*y*2,reinterpret_cast<BYTE*>(values.data())));
                // Same 0.1% tail clipping as the viewer, without linking its TIFF reader.
                vector<unsigned> hist(65536);
                for(auto value:values) ++hist[value];
                const auto tail = values.size()/1000;
                int lo=0, hi=65535;
                for(unsigned n=0; (n+=hist[lo])<=tail; ) ++lo;
                for(unsigned n=0; (n+=hist[hi])<=tail; ) --hi;
                if(hi<=lo) {
                    const auto bounds=std::minmax_element(values.begin(),values.end());
                    lo=*bounds.first; hi=*bounds.second;
                    if(lo==hi) {lo=0; hi=65535;}
                }
                for(size_t i=0;i<rgb.size();++i) {
                    const auto gray8=std::clamp((int(values[i])-lo)*255/(hi-lo),0,255);
                    rgb[i]=gray8*0x010101;
                }
            } else {
                ComPtr<IWICBitmapSource> color;
                check(WICConvertBitmapSource(GUID_WICPixelFormat32bppBGR,scaler.Get(),&color));
                check(color->CopyPixels(nullptr,x*4,x*y*4,reinterpret_cast<BYTE*>(rgb.data())));
            }
            // Show the same cover three times. Do not decode the other pages.
            UINT pages=1;
            if(min(x,y)>=24 && SUCCEEDED(decoder->GetFrameCount(&pages)) && pages>1){
                const auto step=std::clamp(min(x,y)/18,2u,9u);
                const UINT a=x-2*step,b=y-2*step;
                vector<Pixel> layers(x*y,0);
                for(UINT layer=0;layer<3;++layer){
                    for(UINT j=0;j<b;++j) for(UINT i=0;i<a;++i){
                        Pixel c=rgb[(j*y/b)*x+i*x/a] & 0xffffff;
                        if(layer<2)c=(c>>1)&0x7f7f7f;
                        if(!i || !j || i==a-1 || j==b-1)c=0xd6deea;
                        layers[(j+step*layer)*x+i+(2-layer)*step]=0xff000000|c;
                    }
                }
                rgb.swap(layers);
                *alpha=WTSAT_ARGB;
            }
            BITMAPINFO info{};
            auto& b=info.bmiHeader;
            b.biSize=sizeof(b);b.biWidth=x;b.biHeight=-int(y);b.biPlanes=1;b.biBitCount=32;
            void* dest=nullptr;
            *bitmap=CreateDIBSection(nullptr,&info,DIB_RGB_COLORS,&dest,nullptr,0);
            if(!*bitmap)return E_OUTOFMEMORY;
            memcpy(dest,rgb.data(),rgb.size()*4);
            return S_OK;
        }catch(...){return E_FAIL;}
    }
};
struct Factory final : IClassFactory {
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID id,void** out) override {
        if(!out)return E_POINTER;
        *out=nullptr;
        if(id!=IID_IUnknown && id!=IID_IClassFactory)return E_NOINTERFACE;
        *out=this;AddRef();return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override{++live;return 2;}
    ULONG STDMETHODCALLTYPE Release() override{--live;return 1;}
    HRESULT STDMETHODCALLTYPE CreateInstance(IUnknown* outer,REFIID id,void** out) override {
        if(!out)return E_POINTER;
        *out=nullptr;
        if(outer)return CLASS_E_NOAGGREGATION;
        auto p=new(std::nothrow) Thumbnail;
        if(!p)return E_OUTOFMEMORY;
        auto hr=p->QueryInterface(id,out);p->Release();return hr;
    }
    HRESULT STDMETHODCALLTYPE LockServer(BOOL lock) override{live+=lock?1:-1;return S_OK;}
};
extern "C" HRESULT WINAPI DllGetClassObject(REFCLSID cls,REFIID id,void** out) {
    static Factory factory;
    if(cls!=provider)return CLASS_E_CLASSNOTAVAILABLE;
    return factory.QueryInterface(id,out);
}
extern "C" HRESULT WINAPI DllCanUnloadNow(){return live?S_FALSE:S_OK;}
