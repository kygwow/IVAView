#pragma once
#include <cstdint>

// The caller owns the buffers. Never transfer a CRT allocation across DLLs.
struct StillBuffer {
    void* owner;
    bool (*allocate)(StillBuffer*,unsigned,unsigned,int,int,bool);
    uint16_t* samples;
    float* linear;
    uint8_t* alpha;
};
using ReadStill=bool(*)(const wchar_t*,bool,StillBuffer*);
#define IVA_STILL extern "C" __declspec(dllexport) bool ivaReadStill(const wchar_t* path,bool preview,StillBuffer* out)
