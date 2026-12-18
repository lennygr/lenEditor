import SwiftUI
import PhotosUI
import UIKit

/// A photo decoded to 8-bit sRGB RGBA for the preview (the original is not modified).
struct LoadedPhoto {
    let id = UUID()
    let rgba: Data
    let width: UInt32
    let height: UInt32

    /// Decodes and downsizes to at most `maxSide` pixels on the long side.
    static func decode(_ data: Data, maxSide: CGFloat = 2048) -> LoadedPhoto? {
        guard let image = UIImage(data: data), let cg = image.cgImage else { return nil }
        let size = CGSize(width: cg.width, height: cg.height)
        let scale = min(1, maxSide / max(size.width, size.height))
        // Respect EXIF orientation: draw the UIImage, not the raw CGImage.
        let oriented = image.size
        let w = Int((oriented.width * image.scale * scale).rounded())
        let h = Int((oriented.height * image.scale * scale).rounded())
        guard w > 0, h > 0,
              let space = CGColorSpace(name: CGColorSpace.sRGB),
              let ctx = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
                                  space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        else { return nil }
        UIGraphicsPushContext(ctx)
        ctx.translateBy(x: 0, y: CGFloat(h))
        ctx.scaleBy(x: 1, y: -1)
        image.draw(in: CGRect(x: 0, y: 0, width: w, height: h))
        UIGraphicsPopContext()
        guard let ptr = ctx.data else { return nil }
        return LoadedPhoto(rgba: Data(bytes: ptr, count: w * h * 4), width: UInt32(w), height: UInt32(h))
    }

    /// Procedural test photo (no bundled media) for the automated spike run.
    static func synthetic(width: Int = 4032, height: Int = 3024) -> LoadedPhoto {
        var bytes = [UInt8](repeating: 255, count: width * height * 4)
        for y in 0..<height {
            let v = Double(y) / Double(height)
            for x in 0..<width {
                let u = Double(x) / Double(width)
                let i = (y * width + x) * 4
                bytes[i] = UInt8(255 * u)
                bytes[i + 1] = UInt8(255 * (1 - v))
                bytes[i + 2] = UInt8(255 * (0.5 + 0.5 * sin(20 * u) * cos(14 * v)))
            }
        }
        return LoadedPhoto(rgba: Data(bytes), width: UInt32(width), height: UInt32(height))
    }
}
