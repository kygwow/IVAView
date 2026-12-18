#define NOMINMAX
#include <windows.h>
#include <wincodec.h>
#include <wrl/client.h>
#include <filesystem>
#include <fstream>
#include <memory>
#include <vector>
#include <algorithm>
#include <cmath>
#include <stdexcept>
#include <zlib.h>
#include <webp/demux.h>
#include <jxl/decode.h>
#include <libheif/heif.h>
#include "codec_api.h"

using namespace std;
using Microsoft::WRL::ComPtr;
namespace fs=std::filesystem;
using Bytes=vector<uint8_t>;
static void require(bool ok){if(!ok)throw runtime_error("Invalid image or missing decoder");}
static void check(HRESULT hr){require(SUCCEEDED(hr));}
static size_t rgbaBytes(unsigned w,unsigned h){
    require(w && h && w<=1000000 && h<=1000000 && uint64_t(w)*h<=100000000);
    return size_t(w)*h*4;
}
extern "C" IMAGE_DOS_HEADER __ImageBase;
static HMODULE load(const wchar_t* file){
    wchar_t path[32768]{};
    GetModuleFileNameW((HMODULE)&__ImageBase,path,32768);
    auto lib=LoadLibraryExW((fs::path(path).parent_path()/file).c_str(),nullptr,
                            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR|LOAD_LIBRARY_SEARCH_SYSTEM32);
    require(lib!=nullptr);
    return lib;
}
template<typename T> static T symbol(HMODULE lib,const char* name){
    auto fn=reinterpret_cast<T>(GetProcAddress(lib,name));
    require(fn!=nullptr);
    return fn;
}
#define API(fn) symbol<decltype(&fn)>(lib,#fn)

struct Decoder {
    CodecImage info;
    Bytes input,canvas;
    virtual ~Decoder()=default;
    virtual void read(unsigned page)=0;
    void open(const fs::path& path){
        ifstream file(path,ios::binary|ios::ate);
        auto n=file.tellg();
        require(n>0 && n<=512*1024*1024);
        input.resize(size_t(n));
        file.seekg(0);require(bool(file.read((char*)input.data(),input.size())));
    }
    void allocate(unsigned w,unsigned h){
        canvas.resize(rgbaBytes(w,h));info.width=w;info.height=h;
    }
};

struct WebP final:Decoder {
    static HMODULE library(){static auto lib=load(L"libwebpdemux-2.dll");return lib;}
    HMODULE lib=library();
    WebPAnimDecoder* decoder=nullptr;
    unsigned next=0;
    int previous=0;
    ~WebP(){if(decoder)API(WebPAnimDecoderDelete)(decoder);}
    void read(unsigned page) override {
        if(!decoder){
            WebPData data{input.data(),input.size()};
            // Reject oversized animation canvases before allocating decoder buffers.
            unique_ptr<WebPDemuxer,decltype(&WebPDemuxDelete)> probe(
                API(WebPDemuxInternal)(&data,1,nullptr,WEBP_DEMUX_ABI_VERSION),API(WebPDemuxDelete));
            require(bool(probe));
            rgbaBytes(API(WebPDemuxGetI)(probe.get(),WEBP_FF_CANVAS_WIDTH),
                      API(WebPDemuxGetI)(probe.get(),WEBP_FF_CANVAS_HEIGHT));
            decoder=API(WebPAnimDecoderNewInternal)(&data,nullptr,WEBP_DEMUX_ABI_VERSION);
            WebPAnimInfo meta{};
            require(decoder && API(WebPAnimDecoderGetInfo)(decoder,&meta));
            rgbaBytes(meta.canvas_width,meta.canvas_height);
            info.width=meta.canvas_width;info.height=meta.canvas_height;
            info.count=meta.frame_count;info.passes=meta.loop_count;
        }
        require(page<info.count);
        if(page<next){API(WebPAnimDecoderReset)(decoder);next=previous=0;}
        while(next<=page){
            uint8_t* rgba=nullptr;int end=0;
            require(API(WebPAnimDecoderGetNext)(decoder,&rgba,&end) && end>=previous);
            info.rgba=rgba;info.delay=end-previous;previous=end;++next;
        }
    }
};

struct Jxl final:Decoder {
    void read(unsigned page) override {
        static auto lib=load(L"libjxl.dll");
        require(!page);
        unique_ptr<JxlDecoder,decltype(&JxlDecoderDestroy)> dec(API(JxlDecoderCreate)(nullptr),API(JxlDecoderDestroy));
        auto p=dec.get();
        require(p && API(JxlDecoderSubscribeEvents)(p,JXL_DEC_BASIC_INFO|JXL_DEC_FULL_IMAGE)==JXL_DEC_SUCCESS);
        require(API(JxlDecoderSetInput)(p,input.data(),input.size())==JXL_DEC_SUCCESS);
        API(JxlDecoderCloseInput)(p);
        JxlPixelFormat fmt{4,JXL_TYPE_UINT8,JXL_NATIVE_ENDIAN,0};
        for(;;){
            auto event=API(JxlDecoderProcessInput)(p);
            if(event==JXL_DEC_BASIC_INFO){
                JxlBasicInfo meta{};
                require(API(JxlDecoderGetBasicInfo)(p,&meta)==JXL_DEC_SUCCESS);
                allocate(meta.xsize,meta.ysize);
            }else if(event==JXL_DEC_NEED_IMAGE_OUT_BUFFER){
                require(API(JxlDecoderSetImageOutBuffer)(p,&fmt,canvas.data(),canvas.size())==JXL_DEC_SUCCESS);
            }else if(event==JXL_DEC_FULL_IMAGE)return;
            else require(false);
        }
    }
};

struct Heif final:Decoder {
    void read(unsigned page) override {
        static auto lib=load(L"heif.dll");
        require(!page);
        unique_ptr<heif_context,decltype(&heif_context_free)> ctx(API(heif_context_alloc)(),API(heif_context_free));
        require(ctx && !API(heif_context_read_from_memory_without_copy)(ctx.get(),input.data(),input.size(),nullptr).code);
        heif_image_handle* h=nullptr;
        require(!API(heif_context_get_primary_image_handle)(ctx.get(),&h).code);
        unique_ptr<heif_image_handle,decltype(&heif_image_handle_release)> handle(h,API(heif_image_handle_release));
        allocate(API(heif_image_handle_get_width)(h),API(heif_image_handle_get_height)(h));
        heif_image* image=nullptr;
        require(!API(heif_decode_image)(h,&image,heif_colorspace_RGB,heif_chroma_interleaved_RGBA,nullptr).code);
        unique_ptr<heif_image,decltype(&heif_image_release)> decoded(image,API(heif_image_release));
        int stride=0;
        auto data=API(heif_image_get_plane_readonly)(image,heif_channel_interleaved,&stride);
        require(data && stride>=int(info.width*4) && API(heif_image_get_height)(image,heif_channel_interleaved)==info.height);
        for(unsigned y=0;y<info.height;y++)
            memcpy(canvas.data()+size_t(y)*info.width*4,data+size_t(y)*stride,info.width*4);
    }
};

struct Svg final:Decoder {
    struct Rect{double x,y,w,h;};
    void read(unsigned page) override {
        require(!page);
        static auto svg=load(L"librsvg-2-2.dll");
        static auto cairo=load(L"libcairo-2.dll");
        static auto gobject=load(L"libgobject-2.0-0.dll");
        using Release=void(*)(void*);
        // No base URI: do not resolve external file references.
        unique_ptr<void,Release> handle(symbol<void*(*)(const BYTE*,size_t,void*)>(svg,"rsvg_handle_new_from_data")
            (input.data(),input.size(),nullptr),symbol<Release>(gobject,"g_object_unref"));
        require(bool(handle));
        double w=0,h=0;
        if(!symbol<int(*)(void*,double*,double*)>(svg,"rsvg_handle_get_intrinsic_size_in_pixels")(handle.get(),&w,&h)){
            int has=0;Rect box{};
            symbol<void(*)(void*,int*,void*,int*,void*,int*,Rect*)>(svg,"rsvg_handle_get_intrinsic_dimensions")
                (handle.get(),nullptr,nullptr,nullptr,nullptr,&has,&box);
            w=has?box.w:300;h=has?box.h:150;
        }
        require(w>0 && h>0 && w<=100000 && h<=100000);
        allocate(unsigned(ceil(w)),unsigned(ceil(h)));
        unique_ptr<void,Release> surface(symbol<void*(*)(BYTE*,int,int,int,int)>(cairo,"cairo_image_surface_create_for_data")
            (canvas.data(),0,info.width,info.height,info.width*4),symbol<Release>(cairo,"cairo_surface_destroy"));
        unique_ptr<void,Release> cr(symbol<void*(*)(void*)>(cairo,"cairo_create")(surface.get()),symbol<Release>(cairo,"cairo_destroy"));
        Rect viewport{0,0,w,h};
        require(symbol<int(*)(void*,void*,Rect*,void*)>(svg,"rsvg_handle_render_document")(handle.get(),cr.get(),&viewport,nullptr)!=0);
        symbol<Release>(cairo,"cairo_surface_flush")(surface.get());
        for(size_t i=0;i<canvas.size();i+=4){
            swap(canvas[i],canvas[i+2]);
            int alpha=canvas[i+3];
            if(alpha && alpha!=255)for(int c=0;c<3;c++)canvas[i+c]=uint8_t(min(255,(canvas[i+c]*255+alpha/2)/alpha));
        }
    }
};

struct Part {
    unsigned x=0,y=0,w=0,h=0,delay=0,dispose=0;
    bool over=true;
    Bytes png;
};
static unsigned be(const BYTE* p){return (unsigned(p[0])<<24)|(p[1]<<16)|(p[2]<<8)|p[3];}
static void number(Bytes& v,unsigned x){for(int i=24;i>=0;i-=8)v.push_back(BYTE(x>>i));}
static void chunk(Bytes& v,const char* name,const BYTE* data,unsigned size){
    number(v,size);
    auto pos=v.size();
    v.insert(v.end(),name,name+4);
    if(size)v.insert(v.end(),data,data+size);
    number(v,crc32(0,v.data()+pos,size+4));
}
static unsigned tag(IWICMetadataQueryReader* reader,const wchar_t* path,unsigned fallback=0){
    PROPVARIANT v{};
    unsigned n=fallback;
    if(SUCCEEDED(reader->GetMetadataByName(path,&v))){
        if(v.vt==VT_UI2)n=v.uiVal;
        else if(v.vt==VT_UI1)n=v.bVal;
    }
    PropVariantClear(&v);
    return n;
}

struct Animation final:Decoder {
    ComPtr<IWICImagingFactory> factory;
    ComPtr<IWICBitmapDecoder> gif;
    vector<Part> parts;
    unsigned next=0;
    Bytes restore,header;
    ComPtr<IWICBitmapDecoder> decoder(Bytes& bytes){
        ComPtr<IWICStream> stream;
        check(factory->CreateStream(&stream));
        check(stream->InitializeFromMemory(bytes.data(),DWORD(bytes.size())));
        ComPtr<IWICBitmapDecoder> result;
        check(factory->CreateDecoderFromStream(stream.Get(),nullptr,WICDecodeMetadataCacheOnDemand,&result));
        return result;
    }
    void gifHeader(){
        gif=decoder(input);
        ComPtr<IWICMetadataQueryReader> r;
        check(gif->GetMetadataQueryReader(&r));
        allocate(tag(r.Get(),L"/logscrdesc/Width"),tag(r.Get(),L"/logscrdesc/Height"));
        check(gif->GetFrameCount(&info.count));
        require(info.count && info.count<=100000);
        parts.resize(info.count);
        for(auto name:{"NETSCAPE2.0","ANIMEXTS1.0"}){
            auto p=search(input.begin(),input.end(),name,name+11);
            if(p-input.begin()>=3 && input.end()-p>=16 && p[-3]==0x21 && p[-2]==0xff && p[-1]==11 && p[11]==3 && p[12]==1){
                unsigned loops=p[13]+256*p[14];info.passes=loops?loops+1:0;break;
            }
        }
    }
    void pngHeader(){
        require(input.size()>=33 && !memcmp(input.data(),"\x89PNG\r\n\x1a\n",8));
        auto p=input.data();
        require(be(p+8)==13 && !memcmp(p+12,"IHDR",4));
        allocate(be(p+16),be(p+20));
        bool seenData=false,actl=false;
        unsigned sequence=0;
        for(size_t off=33;off+12<=input.size();){
            unsigned n=be(p+off);
            auto type=p+off+4,d=type+4;
            require(n<=input.size()-off-12 && crc32(0,type,n+4)==be(d+n));
            off+=n+12;
            if(!memcmp(type,"acTL",4)){
                require(!actl && !seenData && n==8);
                actl=true;info.count=be(d);info.passes=be(d+4);
                require(info.count && info.count<=100000);
            }else if(!memcmp(type,"fcTL",4)){
                require(actl && n==26 && be(d)==sequence++ && parts.size()<info.count);
                Part a;
                a.w=be(d+4);a.h=be(d+8);a.x=be(d+12);a.y=be(d+16);
                unsigned den=d[22]*256+d[23];
                a.delay=unsigned(round((d[20]*256+d[21])*1000./(den?den:100)));
                a.dispose=d[24];a.over=d[25]!=0;
                require(a.dispose<=2 && d[25]<=1);
                parts.push_back(std::move(a));
            }else if(!memcmp(type,"IDAT",4)){
                seenData=true;
                // An IDAT preceding the first fcTL is only a fallback poster.
                if(!parts.empty())chunk(parts.back().png,"IDAT",d,n);
            }else if(!memcmp(type,"fdAT",4)){
                require(!parts.empty() && n>=4 && be(d)==sequence++);
                chunk(parts.back().png,"IDAT",d+4,n-4);
            }else if(!memcmp(type,"PLTE",4)||!memcmp(type,"tRNS",4)){
                require(header.size()+n<4096);
                chunk(header,(const char*)type,d,n);
            }else if(!memcmp(type,"IEND",4))break;
        }
        require(actl && parts.size()==info.count);
    }
    void dispose(const Part& a){
        if(a.dispose==2)canvas.swap(restore);
        if(a.dispose==1)for(unsigned y=0;y<a.h;y++)
            memset(canvas.data()+((y+a.y)*info.width+a.x)*4,0,a.w*4);
    }
    void compose(unsigned index){
        auto& a=parts[index];
        Bytes png;
        ComPtr<IWICBitmapFrameDecode> src;
        if(gif){
            check(gif->GetFrame(index,&src));
            ComPtr<IWICMetadataQueryReader> r;
            check(src->GetMetadataQueryReader(&r));
            a.x=tag(r.Get(),L"/imgdesc/Left");a.y=tag(r.Get(),L"/imgdesc/Top");
            a.delay=10*tag(r.Get(),L"/grctlext/Delay");
            unsigned op=tag(r.Get(),L"/grctlext/Disposal");
            a.dispose=op==2?1:op==3?2:0;
            check(src->GetSize(&a.w,&a.h));
        }else{
            png.assign(input.begin(),input.begin()+8);
            Bytes ihdr;
            number(ihdr,a.w);number(ihdr,a.h);
            ihdr.insert(ihdr.end(),input.begin()+24,input.begin()+29);
            chunk(png,"IHDR",ihdr.data(),13);
            png.insert(png.end(),header.begin(),header.end());
            png.insert(png.end(),a.png.begin(),a.png.end());
            chunk(png,"IEND",nullptr,0);
            check(decoder(png)->GetFrame(0,&src));
        }
        require(a.w && a.h && a.w<=info.width && a.h<=info.height &&
                a.x<=info.width-a.w && a.y<=info.height-a.h);
        ComPtr<IWICBitmapSource> rgba;
        check(WICConvertBitmapSource(GUID_WICPixelFormat32bppRGBA,src.Get(),&rgba));
        Bytes tile(rgbaBytes(a.w,a.h));
        check(rgba->CopyPixels(nullptr,a.w*4,UINT(tile.size()),tile.data()));
        if(index)dispose(parts[index-1]);
        if(a.dispose==2)restore=canvas;
        for(unsigned y=0;y<a.h;y++)for(unsigned x=0;x<a.w;x++){
            auto s=&tile[(y*a.w+x)*4];
            auto d=&canvas[((y+a.y)*info.width+x+a.x)*4];
            if(!a.over || s[3]==255 || !d[3])memcpy(d,s,4);
            else if(s[3]){
                unsigned srcWeight=s[3]*255,oldWeight=d[3]*(255-s[3]),sum=srcWeight+oldWeight;
                for(int c=0;c<3;c++)d[c]=BYTE((s[c]*srcWeight+d[c]*oldWeight+sum/2)/sum);
                d[3]=BYTE((sum+127)/255);
            }
        }
        info.delay=a.delay;
    }
    void read(unsigned page) override {
        if(!factory){
            check(CoCreateInstance(CLSID_WICImagingFactory,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&factory)));
            if(input.size()>=6 && !memcmp(input.data(),"GIF",3))gifHeader();else pngHeader();
        }
        require(page<parts.size());
        if(page<next){fill(canvas.begin(),canvas.end(),0);next=0;}
        while(next<=page){compose(next);++next;}
    }
};
extern "C" __declspec(dllexport) void ivaClose(void* session){delete static_cast<Decoder*>(session);}
extern "C" __declspec(dllexport) bool ivaRead(void** session,const wchar_t* path,unsigned page,CodecImage* result){
    try{
        if(!*session){
            auto ext=fs::path(path).extension().wstring();
            unique_ptr<Decoder> d;
            if(!_wcsicmp(ext.c_str(),L".webp"))d=make_unique<WebP>();
            else if(!_wcsicmp(ext.c_str(),L".jxl"))d=make_unique<Jxl>();
            else if(!_wcsicmp(ext.c_str(),L".svg"))d=make_unique<Svg>();
            else if(!_wcsicmp(ext.c_str(),L".gif")||!_wcsicmp(ext.c_str(),L".png")||!_wcsicmp(ext.c_str(),L".apng"))d=make_unique<Animation>();
            else d=make_unique<Heif>();
            d->open(path);
            *session=d.release();
        }
        auto d=static_cast<Decoder*>(*session);
        d->read(page);
        *result=d->info;
        if(!result->rgba)result->rgba=d->canvas.data();
        return result->rgba!=nullptr;
    }catch(...){
        ivaClose(*session);*session=nullptr;return false;
    }
}
