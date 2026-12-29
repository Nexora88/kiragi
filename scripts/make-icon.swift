// Draws the Kırağı app icon at 1024 px: an icy snowflake framed by a winter window and snowdrift.
 // Usage: swift scripts/make-icon.swift <output.png>
import AppKit
import CoreGraphics

let size: CGFloat = 1024
let inset: CGFloat = 72
let body = CGRect(x: inset, y: inset, width: size - inset * 2, height: size - inset * 2)
let output = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "AppIcon.png"

func color(_ hex: UInt32, _ alpha: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: CGFloat((hex >> 16) & 0xFF) / 255,
            green: CGFloat((hex >> 8) & 0xFF) / 255,
            blue: CGFloat(hex & 0xFF) / 255, alpha: alpha)
}

func squircle(in rect: CGRect) -> CGPath {
    let path = CGMutablePath()
    let n: CGFloat = 5
    let a = rect.width / 2, b = rect.height / 2
    for step in 0...720 {
        let t = CGFloat(step) / 720 * 2 * .pi
        let c = cos(t), s = sin(t)
        let x = rect.midX + a * (c < 0 ? -1 : 1) * pow(abs(c), 2 / n)
        let y = rect.midY + b * (s < 0 ? -1 : 1) * pow(abs(s), 2 / n)
        if step == 0 { path.move(to: CGPoint(x: x, y: y)) } else { path.addLine(to: CGPoint(x: x, y: y)) }
    }
    path.closeSubpath()
    return path
}

let space = CGColorSpace(name: CGColorSpace.sRGB)!
let ctx = CGContext(data: nil, width: Int(size), height: Int(size), bitsPerComponent: 8, bytesPerRow: 0,
                    space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
let outline = squircle(in: body)

ctx.saveGState()
ctx.addPath(outline)
ctx.clip()
let background = CGGradient(colorsSpace: space,
    colors: [color(0x111c2c), color(0x07111f), color(0x020812)] as CFArray,
    locations: [0, 0.55, 1])!
ctx.drawLinearGradient(background, start: CGPoint(x: body.minX, y: body.maxY),
                       end: CGPoint(x: body.maxX, y: body.minY), options: [])
let glow = CGGradient(colorsSpace: space,
    colors: [color(0xb9e7ff, 0.34), color(0x8acfff, 0)] as CFArray, locations: [0, 1])!
ctx.drawRadialGradient(glow, startCenter: CGPoint(x: size/2, y: size/2), startRadius: 0,
                       endCenter: CGPoint(x: size/2, y: size/2), endRadius: 430, options: [])

ctx.setStrokeColor(color(0xa8dfff, 0.22))
ctx.setLineWidth(22)
ctx.setLineCap(.round)
let frame = CGMutablePath()
frame.move(to: CGPoint(x: 190, y: 790)); frame.addLine(to: CGPoint(x: 770, y: 790))
frame.addQuadCurve(to: CGPoint(x: 835, y: 725), control: CGPoint(x: 835, y: 790))
frame.addLine(to: CGPoint(x: 835, y: 250))
ctx.addPath(frame); ctx.strokePath()

let ice = CGGradient(colorsSpace: space,
    colors: [color(0xffffff), color(0xdff5ff), color(0x8bd5ff), color(0x4a92dc)] as CFArray,
    locations: [0, 0.42, 0.75, 1])!
let flake = CGMutablePath()
flake.move(to: CGPoint(x: 512, y: 825)); flake.addLine(to: CGPoint(x: 512, y: 205))
flake.move(to: CGPoint(x: 512, y: 505)); flake.addLine(to: CGPoint(x: 260, y: 360))
flake.move(to: CGPoint(x: 512, y: 505)); flake.addLine(to: CGPoint(x: 764, y: 360))
flake.move(to: CGPoint(x: 512, y: 505)); flake.addLine(to: CGPoint(x: 260, y: 650))
flake.move(to: CGPoint(x: 512, y: 505)); flake.addLine(to: CGPoint(x: 764, y: 650))
// Branches at the ends of the six crystal arms.
let branches: [(CGFloat, CGFloat, CGFloat, CGFloat)] = [(512,300, -62,-62),(512,300,62,-62),(512,710,-62,62),(512,710,62,62),
                       (345,410,-8,-86),(345,410,-76,44),(679,410,8,-86),(679,410,76,44),
                       (345,600,-8,86),(345,600,-76,-44),(679,600,8,86),(679,600,76,-44)]
for (x, y, dx, dy) in branches {
    flake.move(to: CGPoint(x: x, y: y)); flake.addLine(to: CGPoint(x: x + dx, y: y + dy))
}
ctx.saveGState()
ctx.addPath(flake)
ctx.setLineWidth(30)
ctx.setLineCap(.round)
ctx.setLineJoin(.round)
ctx.replacePathWithStrokedPath()
ctx.clip()
ctx.drawLinearGradient(ice, start: CGPoint(x: 230, y: 800), end: CGPoint(x: 790, y: 210), options: [])
ctx.restoreGState()

for (x, y, r) in [(205,650,8),(820,655,11),(780,440,7),(255,390,7),(700,245,7),(410,835,8)] as [(CGFloat,CGFloat,CGFloat)] {
    ctx.setFillColor(color(0xdff4ff, 0.8))
    ctx.fillEllipse(in: CGRect(x: x-r, y: y-r, width: r*2, height: r*2))
}

let drift = CGMutablePath()
drift.move(to: CGPoint(x: body.minX-10, y: body.minY-10))
drift.addLine(to: CGPoint(x: body.minX-10, y: body.minY+190))
drift.addCurve(to: CGPoint(x: 512, y: body.minY+165),
               control1: CGPoint(x: 280, y: body.minY+225), control2: CGPoint(x: 410, y: body.minY+135))
drift.addCurve(to: CGPoint(x: body.maxX+10, y: body.minY+185),
               control1: CGPoint(x: 650, y: body.minY+180), control2: CGPoint(x: 780, y: body.minY+145))
drift.addLine(to: CGPoint(x: body.maxX+10, y: body.minY-10))
drift.closeSubpath()
ctx.addPath(drift)
ctx.clip()
let snow = CGGradient(colorsSpace: space,
    colors: [color(0xffffff), color(0xd9efff), color(0x83b7e7)] as CFArray, locations: [0, 0.45, 1])!
ctx.drawLinearGradient(snow, start: CGPoint(x: 0, y: body.minY+220),
                       end: CGPoint(x: 0, y: body.minY-5), options: [])
ctx.restoreGState()

ctx.addPath(outline)
ctx.setStrokeColor(color(0xffffff, 0.12))
ctx.setLineWidth(3)
ctx.strokePath()

let image = ctx.makeImage()!
let rep = NSBitmapImageRep(cgImage: image)
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: output))
print("Wrote \(output)")
