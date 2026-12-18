// Load the provider without registering a shell extension on the test machine.
#define NOMINMAX
#include <windows.h>
#include <shlwapi.h>
#include <thumbcache.h>
#include <shobjidl.h>
#include <wrl/client.h>
#include <algorithm>
#include <cstdint>
#include <cstdio>

using Microsoft::WRL::ComPtr;
static void check(HRESULT hr) { if (FAILED(hr)) throw hr; }

int wmain(int argc, wchar_t** argv) {
    if ((argc != 3 && argc != 4) || FAILED(CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED))) return 1;
    const CLSID id={0x76042778,0x7292,0x4256,{0xb8,0x37,0x3d,0x4e,0xb6,0x04,0x20,0xb9}};
    using Factory = HRESULT (WINAPI*)(REFCLSID, REFIID, void**);
    HMODULE dll = LoadLibraryExW(argv[1], nullptr, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!dll) return 2;
    HBITMAP bitmap=nullptr;
    int result=0;
    try {
        auto get=reinterpret_cast<Factory>(GetProcAddress(dll,"DllGetClassObject"));
        if(!get) throw E_FAIL;
        ComPtr<IClassFactory> factory;
        check(get(id,IID_PPV_ARGS(&factory)));
        ComPtr<IInitializeWithStream> init;
        check(factory->CreateInstance(nullptr,IID_PPV_ARGS(&init)));
        ComPtr<IStream> stream;
        check(SHCreateStreamOnFileEx(argv[2],STGM_READ|STGM_SHARE_DENY_NONE,0,FALSE,nullptr,&stream));
        check(init->Initialize(stream.Get(),STGM_READ));
        ComPtr<IThumbnailProvider> provider;
        check(init.As(&provider));
        WTS_ALPHATYPE alpha;
        check(provider->GetThumbnail(192,&bitmap,&alpha));
        BITMAP b{};
        if(!GetObjectW(bitmap,sizeof(b),&b) || !b.bmBits) throw E_FAIL;
        auto pixels=static_cast<const uint32_t*>(b.bmBits);
        if(argc==4) {
            const int w=b.bmWidth,h=b.bmHeight;
            if(w<24 || h<24 || alpha!=WTSAT_ARGB || pixels[0]!=0 ||
               pixels[w-1]!=0xffd6deea || pixels[(h-1)*w]!=0xffd6deea ||
               pixels[h*w-1]!=0) throw E_FAIL;
            puts("IVAThumb: layered TIFF stack with transparent corners");
        } else {
        if(b.bmWidth!=192 || b.bmHeight!=128) throw E_FAIL;
        auto bounds=std::minmax_element(pixels,pixels+b.bmWidth*b.bmHeight);
        if((*bounds.first & 255) != 0 || (*bounds.second & 255) != 255) throw E_FAIL;
        puts("IVAThumb: 192 x 128, 16-bit contrast expanded to 0..255");
        }
    } catch(HRESULT hr) {
        fprintf(stderr,"Thumbnail error 0x%08lx\n",hr);
        result=3;
    }
    if(bitmap) DeleteObject(bitmap);
    FreeLibrary(dll);
    CoUninitialize();
    return result;
}
