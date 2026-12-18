// Dynamically loaded only for formats outside the Rust decoders.
#include <CoreGraphics/CoreGraphics.h>
#include <ImageIO/ImageIO.h>
#include <string.h>
#include <stdbool.h>

typedef uint16_t *(*allocate_fn)(void *, uint32_t, uint32_t);

int iva_imageio(const char *path, void *owner, allocate_fn allocate) {
    CFURLRef url = CFURLCreateFromFileSystemRepresentation(NULL, (const UInt8 *)path, strlen(path), false);
    if (!url) return 0;
    CGImageSourceRef source = CGImageSourceCreateWithURL(url, NULL);
    CFRelease(url);
    if (!source) return 0;
    CGImageRef image = CGImageSourceCreateImageAtIndex(source, 0, NULL);
    CFRelease(source);
    if (!image) return 0;

    size_t w = CGImageGetWidth(image), h = CGImageGetHeight(image);
    int ok = 0;
    if (w && h && w <= 134217728 / h) {
        uint16_t *pixels = allocate(owner, (uint32_t)w, (uint32_t)h);
        CGColorSpaceRef space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
        CGContextRef ctx = pixels && space ? CGBitmapContextCreate(pixels, w, h, 16, w*8, space,
            kCGBitmapByteOrder16Host | kCGImageAlphaPremultipliedLast) : NULL;
        if (space) CGColorSpaceRelease(space);
        if (ctx) {
            CGContextDrawImage(ctx, CGRectMake(0, 0, w, h), image);
            CGContextRelease(ctx);
            // The viewer composites straight alpha.
            for (size_t i = 0; i < w*h*4; i += 4) {
                unsigned a = pixels[i+3];
                if (a && a != 65535) {
                    for (int c = 0; c < 3; c++) {
                        unsigned v = (pixels[i+c]*65535u + a/2) / a;
                        pixels[i+c] = v > 65535 ? 65535 : v;
                    }
                }
            }
            ok = 1;
        }
    }
    CGImageRelease(image);
    return ok;
}
