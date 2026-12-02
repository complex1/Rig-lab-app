// Original Rig Lab geometry, matching apps/editor/assets/rig-lab-icon.svg.
// Rebuild the PNG with: xcrun swift scripts/render-app-icon.swift OUTPUT.png
import AppKit
let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 1024, pixelsHigh: 1024,
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
NSGraphicsContext.current!.cgContext.clear(CGRect(x:0,y:0,width:1024,height:1024))
let dark = NSColor(srgbRed: 19/255, green: 23/255, blue: 28/255, alpha: 1)
let teal = NSColor(srgbRed: 99/255, green: 208/255, blue: 185/255, alpha: 1)
dark.setFill()
NSBezierPath(roundedRect: NSRect(x:64,y:64,width:896,height:896),xRadius:200,yRadius:200).fill()
NSColor(srgbRed:49/255,green:58/255,blue:69/255,alpha:1).setStroke()
let border=NSBezierPath(roundedRect:NSRect(x:76,y:76,width:872,height:872),xRadius:188,yRadius:188)
border.lineWidth=8; border.stroke()
teal.setStroke()
let link=NSBezierPath();link.move(to:NSPoint(x:344,y:344));link.line(to:NSPoint(x:680,y:680))
link.lineWidth=72;link.lineCapStyle = .round;link.stroke()
let nodes: [(CGFloat,CGFloat)] = [(344,344),(680,680)]
for (x,y) in nodes {
    let joint=NSBezierPath(ovalIn:NSRect(x:x-108,y:y-108,width:216,height:216))
    dark.setFill();joint.fill();teal.setStroke();joint.lineWidth=44;joint.stroke()
    NSColor(srgbRed:225/255,green:231/255,blue:238/255,alpha:1).setFill()
    NSBezierPath(ovalIn:NSRect(x:x-36,y:y-36,width:72,height:72)).fill()
}
NSGraphicsContext.restoreGraphicsState()
try bitmap.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:CommandLine.arguments[1]))
