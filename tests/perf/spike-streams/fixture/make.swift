// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors
// Writes the spike's 20 s H.264 clip (macOS): `swift fixture/make.swift fixture/clip.mp4`.
// The index (`moov`) is left at the end of the file, so a player has to ask for a later range.

import AVFoundation

let url = URL(fileURLWithPath: CommandLine.arguments[1])
try? FileManager.default.removeItem(at: url)
let (width, height, fps, seconds) = (320, 180, 30, 20)

let writer = try AVAssetWriter(outputURL: url, fileType: .mp4)
let input = AVAssetWriterInput(mediaType: .video, outputSettings: [
    AVVideoCodecKey: AVVideoCodecType.h264,
    AVVideoWidthKey: width,
    AVVideoHeightKey: height,
    AVVideoCompressionPropertiesKey: [
        AVVideoAverageBitRateKey: 500_000,
        AVVideoMaxKeyFrameIntervalKey: fps,
        AVVideoProfileLevelKey: AVVideoProfileLevelH264BaselineAutoLevel,
    ],
])
let adaptor = AVAssetWriterInputPixelBufferAdaptor(
    assetWriterInput: input,
    sourcePixelBufferAttributes: [
        kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA,
        kCVPixelBufferWidthKey as String: width,
        kCVPixelBufferHeightKey as String: height,
    ])
writer.add(input)
guard writer.startWriting() else { fatalError("\(writer.error!)") }
writer.startSession(atSourceTime: .zero)

var seed: UInt32 = 1
for frame in 0..<(fps * seconds) {
    while !input.isReadyForMoreMediaData { Thread.sleep(forTimeInterval: 0.005) }
    var buffer: CVPixelBuffer?
    CVPixelBufferPoolCreatePixelBuffer(nil, adaptor.pixelBufferPool!, &buffer)
    CVPixelBufferLockBaseAddress(buffer!, [])
    let base = CVPixelBufferGetBaseAddress(buffer!)!.assumingMemoryBound(to: UInt8.self)
    let stride = CVPixelBufferGetBytesPerRow(buffer!)
    for y in 0..<height {
        for x in 0..<width {
            // Moving blocks plus a little noise, so the file is big enough to need several ranges.
            seed = seed &* 1_103_515_245 &+ 12345
            let p = base + y * stride + x * 4
            p[0] = UInt8(truncatingIfNeeded: (x + frame * 4) / 32 * 40)
            p[1] = UInt8(truncatingIfNeeded: (y + frame) / 24 * 50)
            p[2] = UInt8(truncatingIfNeeded: seed >> 26)
            p[3] = 255
        }
    }
    CVPixelBufferUnlockBaseAddress(buffer!, [])
    adaptor.append(buffer!, withPresentationTime: CMTime(value: CMTimeValue(frame), timescale: CMTimeScale(fps)))
}
input.markAsFinished()
let done = DispatchSemaphore(value: 0)
writer.finishWriting { done.signal() }
done.wait()
guard writer.status == .completed else { fatalError("\(writer.error!)") }
