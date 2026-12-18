#pragma once
#include <cstdint>

// The extension owns all memory until the next decode or close.
struct CodecImage {
    unsigned width=0,height=0,count=1,delay=0,passes=1;
    const uint8_t* rgba=nullptr;
};
using CodecRead=bool (*)(void**,const wchar_t*,unsigned,CodecImage*);
using CodecClose=void (*)(void*);
