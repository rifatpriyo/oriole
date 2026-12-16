// Draws the Mac app icon and the menu bar icons from docs/brand.
//
//   swift scripts/mac-icons.swift
//
// Run it on a Mac with the Command Line Tools. Nothing is downloaded.
//
// src-tauri/icons/icon.icns: Apple's grid puts an 824 px tile in the middle of
// a 1024 px canvas. oriole-app-icon.svg fills nearly the whole canvas, as a
// Windows icon does, so the tile is drawn here at Apple's size and shape and
// the glyph comes from the file. 16 and 32 px use oriole-app-icon-small.svg.
//
// src-tauri/icons/macos/menu-bar*.png: the mark in one colour on 22 x 22 pt at
// @2x, 18 pt tall. macOS colours a template image itself. The second one
// carries the unread dot, with a clear ring around it.

import AppKit
import SwiftUI

let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
let brand = root.appendingPathComponent("docs/brand")
let icons = root.appendingPathComponent("src-tauri/icons")

func source(_ name: String) -> String {
    try! String(contentsOf: brand.appendingPathComponent(name), encoding: .utf8)
}

func svg(_ text: String) -> NSImage { NSImage(data: Data(text.utf8))! }

func colour(_ hex: UInt32) -> NSColor {
    NSColor(srgbRed: CGFloat(hex >> 16 & 0xff) / 255, green: CGFloat(hex >> 8 & 0xff) / 255, blue: CGFloat(hex & 0xff) / 255, alpha: 1)
}

func bitmap(_ width: Int, _ height: Int, _ draw: (CGContext) -> Void) -> NSBitmapImageRep {
    let context = CGContext(
        data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
        space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    context.interpolationQuality = .high
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(cgContext: context, flipped: false)
    draw(context)
    NSGraphicsContext.restoreGraphicsState()
    return NSBitmapImageRep(cgImage: context.makeImage()!)
}

func write(_ image: NSBitmapImageRep, _ url: URL) {
    try! image.representation(using: .png, properties: [:])!.write(to: url)
}

/// Takes the Windows tile out of an icon file, which leaves the glyph.
func glyph(_ name: String) -> NSImage {
    svg(source(name).replacingOccurrences(of: "<rect[^>]*/>", with: "", options: .regularExpression))
}

/// `tile` is the width of the tile in the file's own 192 units.
func appIcon(_ size: Int, _ name: String, tile: CGFloat) -> NSBitmapImageRep {
    bitmap(size, size) { context in
        let unit = CGFloat(size) / 1024
        // Whole pixels at the small sizes, so the edges stay sharp.
        let margin = size > 32 ? 100 * unit : (100 * unit).rounded(.down)
        let frame = CGRect(x: 0, y: 0, width: size, height: size).insetBy(dx: margin, dy: margin)
        func shape(_ inset: CGFloat) -> CGPath {
            RoundedRectangle(cornerRadius: 185.4 * unit - inset, style: .continuous)
                .path(in: frame.insetBy(dx: inset, dy: inset)).cgPath
        }
        context.addPath(shape(0))
        context.setFillColor(colour(0x1C1916).cgColor)
        context.fillPath()
        // The edge is too thin to draw below this.
        if size > 64 {
            let line = max(1, 5.6 * unit)
            context.addPath(shape(line / 2))
            context.setStrokeColor(colour(0x2B2622).cgColor)
            context.setLineWidth(line)
            context.strokePath()
        }
        let side = frame.width * 192 / tile
        glyph(name).draw(in: CGRect(x: frame.midX - side / 2, y: frame.midY - side / 2, width: side, height: side))
    }
}

func menuBarIcon(unread: Bool) -> NSBitmapImageRep {
    // The wing and the eye are lost at this size, as in the small app icon.
    var mark = source("oriole-mark.svg")
        .replacingOccurrences(of: "<path d=\"M44 60[^>]*/>", with: "", options: .regularExpression)
        .replacingOccurrences(of: "<circle[^>]*/>", with: "", options: .regularExpression)
    mark = mark.replacingOccurrences(of: "#E4DCD0", with: "#000000")
    return bitmap(44, 44) { context in
        svg(mark).draw(in: CGRect(x: 10, y: 4, width: 24, height: 36))
        guard unread else { return }
        let dot = CGRect(x: 25, y: 3, width: 12, height: 12)
        context.setBlendMode(.clear)
        context.fillEllipse(in: dot.insetBy(dx: -3, dy: -3))
        context.setBlendMode(.normal)
        context.setFillColor(.black)
        context.fillEllipse(in: dot)
    }
}

let files = FileManager.default
let work = files.temporaryDirectory.appendingPathComponent("oriole-\(UUID().uuidString).iconset")
try! files.createDirectory(at: work, withIntermediateDirectories: true)
for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let size = points * scale
        let image = size <= 32
            ? appIcon(size, "oriole-app-icon-small.svg", tile: 192)
            : appIcon(size, "oriole-app-icon.svg", tile: 184)
        write(image, work.appendingPathComponent("icon_\(points)x\(points)\(scale == 2 ? "@2x" : "").png"))
    }
}
let iconutil = Process()
iconutil.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
iconutil.arguments = ["-c", "icns", work.path, "-o", icons.appendingPathComponent("icon.icns").path]
try! iconutil.run()
iconutil.waitUntilExit()
try? files.removeItem(at: work)
guard iconutil.terminationStatus == 0 else { fatalError("iconutil failed") }

let macos = icons.appendingPathComponent("macos")
try! files.createDirectory(at: macos, withIntermediateDirectories: true)
write(menuBarIcon(unread: false), macos.appendingPathComponent("menu-bar.png"))
write(menuBarIcon(unread: true), macos.appendingPathComponent("menu-bar-unread.png"))
