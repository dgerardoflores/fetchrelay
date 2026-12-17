// Regenerate the macOS and Windows icon assets with:
// swift assets/generate-icons.swift public
import AppKit
import CoreGraphics
import Foundation

func color(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat) -> CGColor {
    CGColor(red: r/255, green: g/255, blue: b/255, alpha: 1)
}
func icon(_ size: Int) -> Data {
    let ctx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: size * 4, space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    let scale = CGFloat(size) / 200
    ctx.scaleBy(x: scale, y: scale)
    ctx.translateBy(x: 0, y: 200)
    ctx.scaleBy(x: 1, y: -1)
    ctx.addPath(CGPath(roundedRect: CGRect(x: 0, y: 0, width: 200, height: 200), cornerWidth: 46, cornerHeight: 46, transform: nil))
    ctx.clip()
    let gradient = CGGradient(colorsSpace: CGColorSpaceCreateDeviceRGB(), colors: [color(255,133,79),color(244,81,30)] as CFArray, locations: [0,1])!
    ctx.drawLinearGradient(gradient, start: .zero, end: CGPoint(x:200,y:200), options: [])
    ctx.setStrokeColor(color(255,255,255)); ctx.setLineWidth(13); ctx.setLineCap(.round); ctx.setLineJoin(.round)
    ctx.move(to: CGPoint(x:43,y:66)); ctx.addLine(to: CGPoint(x:75,y:66))
    ctx.addCurve(to: CGPoint(x:131,y:100), control1: CGPoint(x:99,y:66), control2: CGPoint(x:106,y:100))
    ctx.addLine(to: CGPoint(x:156,y:100)); ctx.strokePath()
    ctx.move(to: CGPoint(x:43,y:134)); ctx.addLine(to: CGPoint(x:75,y:134))
    ctx.addCurve(to: CGPoint(x:131,y:100), control1: CGPoint(x:99,y:134), control2: CGPoint(x:106,y:100)); ctx.strokePath()
    ctx.move(to: CGPoint(x:138,y:82)); ctx.addLine(to: CGPoint(x:157,y:100)); ctx.addLine(to: CGPoint(x:138,y:118)); ctx.strokePath()
    return NSBitmapImageRep(cgImage: ctx.makeImage()!).representation(using: .png, properties: [:])!
}
let root = CommandLine.arguments[1]
try icon(1024).write(to: URL(fileURLWithPath: root + "/icon.png"))
let png = icon(256)
var ico = Data([0,0,1,0,1,0,0,0,0,0,1,0,32,0])
func append32(_ n: UInt32) { var v = n.littleEndian; withUnsafeBytes(of: &v) { ico.append(contentsOf: $0) } }
append32(UInt32(png.count)); append32(22); ico.append(png)
try ico.write(to: URL(fileURLWithPath: root + "/icon.ico"))
