import Foundation
import AVFoundation

func emit(_ object: [String: Any], to url: URL? = nil) {
    guard let data = try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys]) else { return }
    if let url = url { try? data.write(to: url, options: .atomic) }
    else { FileHandle.standardOutput.write(data); FileHandle.standardOutput.write(Data([10])) }
}
func permission() -> String {
    switch AVCaptureDevice.authorizationStatus(for: .audio) {
    case .authorized: return "authorized"
    case .denied: return "denied"
    case .restricted: return "restricted"
    case .notDetermined: return "not-determined"
    @unknown default: return "unknown"
    }
}
if CommandLine.arguments.count == 2 && CommandLine.arguments[1] == "--status" {
    emit(["permission": permission(), "input": "System default microphone", "requested": false])
    exit(0)
}
guard CommandLine.arguments.count == 3, let seconds = Double(CommandLine.arguments[2]), seconds >= 1 && seconds <= 120 else {
    emit(["error": "Choose an owned recording folder and 1–120 seconds"]); exit(2)
}
let folder = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
let status = folder.appendingPathComponent("status.json")
let output = folder.appendingPathComponent("take.wav")
let control = folder.appendingPathComponent("control")
guard FileManager.default.fileExists(atPath: folder.path), !FileManager.default.fileExists(atPath: output.path) else { exit(2) }
emit(["phase": "permission", "elapsed": 0, "peak_db": -160], to: status)
if permission() == "not-determined" {
    var done = false
    AVCaptureDevice.requestAccess(for: .audio) { _ in DispatchQueue.main.async { done = true } }
    while !done { RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.05)) }
}
guard permission() == "authorized" else {
    emit(["phase": "error", "error": "Microphone access is denied. Allow Rig Lab in System Settings → Privacy & Security → Microphone, then retry.", "elapsed": 0, "peak_db": -160], to: status)
    exit(3)
}
do {
    let recorder = try AVAudioRecorder(url: output, settings: [
        AVFormatIDKey: kAudioFormatLinearPCM, AVSampleRateKey: 48000,
        AVNumberOfChannelsKey: 1, AVLinearPCMBitDepthKey: 16,
        AVLinearPCMIsFloatKey: false, AVLinearPCMIsBigEndianKey: false
    ])
    recorder.isMeteringEnabled = true
    guard recorder.prepareToRecord(), recorder.record(forDuration: seconds) else { throw NSError(domain: "Recorder", code: 1, userInfo: [NSLocalizedDescriptionKey: "Could not start the default input device"]) }
    var elapsed = 0.0
    while recorder.isRecording {
        recorder.updateMeters(); elapsed = recorder.currentTime
        emit(["phase": "recording", "elapsed": elapsed, "peak_db": recorder.peakPower(forChannel: 0)], to: status)
        if (try? String(contentsOf: control, encoding: .utf8)) == "stop" { recorder.stop(); break }
        RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.05))
    }
    recorder.stop()
    emit(["phase": "stopped", "elapsed": elapsed, "peak_db": -160], to: status)
} catch {
    emit(["phase": "error", "error": error.localizedDescription, "elapsed": 0, "peak_db": -160], to: status)
    exit(4)
}
