import AppKit
import QuickLookThumbnailing
import Quartz

private func render(_ url: URL, _ edge: Int) throws -> CGImage {
    var dims = [UInt32](repeating: 0, count: 2)
    var pixels = [UInt8](repeating: 0, count: edge * edge * 4)
    let ok = url.path.withCString { iva_preview($0, UInt32(edge), &pixels, &dims) }
    guard ok, let provider = CGDataProvider(data: Data(pixels) as CFData),
          let image = CGImage(width: Int(dims[0]), height: Int(dims[1]), bitsPerComponent: 8,
              bitsPerPixel: 32, bytesPerRow: Int(dims[0]) * 4, space: CGColorSpaceCreateDeviceRGB(),
              bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
              provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    else { throw CocoaError(.fileReadCorruptFile) }
    return image
}

#if THUMB
@objc(IVAThumbnail)
final class IVAThumbnail: QLThumbnailProvider {
    override func provideThumbnail(for request: QLFileThumbnailRequest,
        _ handler: @escaping (QLThumbnailReply?, Error?) -> Void) {
        do {
            let limit = request.maximumSize
            let edge = min(1024, max(1, Int(max(limit.width, limit.height) * request.scale)))
            let image = try render(request.fileURL, edge)
            let scale = min(limit.width / CGFloat(image.width), limit.height / CGFloat(image.height))
            let size = CGSize(width: CGFloat(image.width) * scale, height: CGFloat(image.height) * scale)
            handler(QLThumbnailReply(contextSize: size, drawing: { ctx in
                ctx.draw(image, in: CGRect(origin: .zero, size: size))
                return true
            }), nil)
        } catch { handler(nil, error) }
    }
}
#else
@objc(IVAPreview)
final class IVAPreview: NSViewController, QLPreviewingController {
    override func loadView() { view = NSImageView(frame: NSMakeRect(0, 0, 840, 640)) }
    func preparePreviewOfFile(at url: URL, completionHandler handler: @escaping (Error?) -> Void) {
        do {
            let image = try render(url, 2048)
            let display = view as! NSImageView
            display.imageScaling = .scaleProportionallyUpOrDown
            display.image = NSImage(cgImage: image, size: .zero)
            handler(nil)
        } catch { handler(error) }
    }
}
#endif
