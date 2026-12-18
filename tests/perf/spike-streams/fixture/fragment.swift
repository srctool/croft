// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors
// Remuxes the clip into fragmented MP4 (macOS), which Media Source needs, without re-encoding:
// `swift fixture/fragment.swift fixture/clip.mp4 fixture/clip-frag.mp4`. One fragment per second.

import AVFoundation
import UniformTypeIdentifiers

final class Segments: NSObject, AVAssetWriterDelegate {
    var data = Data()
    func assetWriter(
        _ writer: AVAssetWriter, didOutputSegmentData segment: Data,
        segmentType: AVAssetSegmentType, segmentReport: AVAssetSegmentReport?
    ) { data.append(segment) }
}

let source = URL(fileURLWithPath: CommandLine.arguments[1])
let target = URL(fileURLWithPath: CommandLine.arguments[2])
let asset = AVURLAsset(url: source)
let track = try await asset.loadTracks(withMediaType: .video)[0]
let format = try await track.load(.formatDescriptions)[0]

let reader = try AVAssetReader(asset: asset)
let output = AVAssetReaderTrackOutput(track: track, outputSettings: nil)
reader.add(output)

let writer = AVAssetWriter(contentType: .mpeg4Movie)
writer.outputFileTypeProfile = .mpeg4AppleHLS
writer.preferredOutputSegmentInterval = CMTime(value: 1, timescale: 1)
writer.initialSegmentStartTime = .zero
let segments = Segments()
writer.delegate = segments
let input = AVAssetWriterInput(mediaType: .video, outputSettings: nil, sourceFormatHint: format)
writer.add(input)

guard reader.startReading(), writer.startWriting() else { fatalError("\(String(describing: writer.error))") }
writer.startSession(atSourceTime: .zero)
while let sample = output.copyNextSampleBuffer() {
    while !input.isReadyForMoreMediaData { try await Task.sleep(nanoseconds: 5_000_000) }
    input.append(sample)
}
input.markAsFinished()
await writer.finishWriting()
guard writer.status == .completed else { fatalError("\(String(describing: writer.error))") }
try segments.data.write(to: target)
