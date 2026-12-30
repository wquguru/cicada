#if CICADA_TINYASR
import AVFoundation
import CCicadaASR
import Foundation

enum TinyASR {
    static let defaultThreads: UInt32 = 2
    static let vadFile = "silero_vad.onnx"
    static let lidFile = "tinylid.bin"
    static let packEnRuUk = "en-ru-uk.tzf"
    static let packFrDe = "fr-de.tzf"
    static let supportedCodes: Set<String> = ["en", "ru", "uk", "de", "fr"]
    static let baseURL = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/"

    static let audioFormat = AVAudioFormat(commonFormat: .pcmFormatFloat32, sampleRate: 16_000, channels: 1, interleaved: false)!

    static var available: Bool { true }

    static var modelsDir: URL {
        if let override = ProcessInfo.processInfo.environment["CICADA_TINYASR_MODELS_DIR"], !override.isEmpty {
            return URL(fileURLWithPath: override)
        }
        return FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent(DevBuild.supportFolder)
            .appendingPathComponent("models/tinyasr")
    }

    static func baseCode(_ locale: String) -> String {
        locale.lowercased().replacingOccurrences(of: "_", with: "-").split(separator: "-").first.map(String.init) ?? ""
    }

    static func packFile(for locale: String) -> String? {
        switch baseCode(locale) {
        case "en", "ru", "uk": packEnRuUk
        case "fr", "de": packFrDe
        default: nil
        }
    }

    static func hasVAD() -> Bool {
        FileManager.default.fileExists(atPath: modelsDir.appendingPathComponent(vadFile).path)
    }

    static func hasLID() -> Bool {
        FileManager.default.fileExists(atPath: modelsDir.appendingPathComponent(lidFile).path)
    }

    static func isInstalled(_ locale: String) -> Bool {
        guard let pack = packFile(for: locale), hasVAD(), hasLID() else { return false }
        return FileManager.default.fileExists(atPath: modelsDir.appendingPathComponent(pack).path)
    }

    static func installedLocales() -> Set<String> {
        var out = Set<String>()
        for lang in sourceLanguages where isInstalled(lang.locale) {
            out.insert(lang.locale)
        }
        return out
    }

    static func status(_ locale: String) -> Recognition.ModelStatus {
        guard packFile(for: locale) != nil else { return .unsupported }
        return isInstalled(locale) ? .installed : .downloadable
    }

    static func install(_ locale: String, progress: @MainActor (Progress) -> Void = { _ in }) async throws {
        guard let pack = packFile(for: locale) else { throw Recognition.unsupported(locale) }
        let dir = modelsDir
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        var needed = [pack]
        if !hasVAD() { needed.insert(vadFile, at: 0) }
        if !hasLID() { needed.insert(lidFile, at: 0) }
        let p = Progress(totalUnitCount: Int64(needed.count))
        await progress(p)
        for file in needed {
            let dest = dir.appendingPathComponent(file)
            if FileManager.default.fileExists(atPath: dest.path) {
                p.completedUnitCount += 1
                continue
            }
            let url = URL(string: baseURL + file + ".gz")!
            let (tmpGz, response) = try await URLSession.shared.download(from: url)
            defer { try? FileManager.default.removeItem(at: tmpGz) }
            if let http = response as? HTTPURLResponse, !(200...299).contains(http.statusCode) {
                throw NSError(domain: "TinyASR", code: http.statusCode,
                              userInfo: [NSLocalizedDescriptionKey: "Failed to download \(file).gz (HTTP \(http.statusCode))"])
            }
            let tmpRaw = dir.appendingPathComponent(".\(UUID().uuidString).part")
            defer { try? FileManager.default.removeItem(at: tmpRaw) }
            try gunzip(from: tmpGz, to: tmpRaw)
            do { try FileManager.default.moveItem(at: tmpRaw, to: dest) }
            catch where FileManager.default.fileExists(atPath: dest.path) {}
            p.completedUnitCount += 1
        }
    }

    private static func gunzip(from src: URL, to dst: URL) throws {
        guard FileManager.default.createFile(atPath: dst.path, contents: nil) else {
            throw CocoaError(.fileWriteUnknown)
        }
        let handle = try FileHandle(forWritingTo: dst)
        defer { try? handle.close() }
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/usr/bin/gzip")
        proc.arguments = ["-dc", src.path]
        proc.standardOutput = handle
        proc.standardError = FileHandle.nullDevice
        try proc.run()
        proc.waitUntilExit()
        if proc.terminationStatus != 0 {
            throw NSError(domain: "TinyASR", code: Int(proc.terminationStatus),
                          userInfo: [NSLocalizedDescriptionKey: "Failed to decompress \(src.lastPathComponent)"])
        }
    }

    static func flatten(_ buffers: [AVAudioPCMBuffer]) -> [Float] {
        let conv = PCMConverter()
        var samples: [Float] = []
        for b in buffers {
            guard let c = conv.convert(b, to: audioFormat), let d = c.floatChannelData else { continue }
            samples.append(contentsOf: UnsafeBufferPointer(start: d[0], count: Int(c.frameLength)))
        }
        return samples
    }

    static func detectLanguage(_ buffers: [AVAudioPCMBuffer], candidates: [Lang]) -> (lang: Lang, prob: Float)? {
        guard hasLID(), hasVAD() else { return nil }
        let samples = flatten(buffers)
        guard !samples.isEmpty else { return nil }
        let csv = candidates.map { baseCode($0.locale) }.filter { supportedCodes.contains($0) }.joined(separator: ",")
        guard !csv.isEmpty else { return nil }
        var outLang = [CChar](repeating: 0, count: 32)
        var prob: Float = 0
        let rc = modelsDir.path.withCString { dirPtr in
            csv.withCString { csvPtr in
                samples.withUnsafeBufferPointer { buf in
                    cicada_asr_detect_lang(dirPtr, buf.baseAddress, buf.count, 16_000, csvPtr, defaultThreads, &outLang, outLang.count, &prob)
                }
            }
        }
        guard rc == 1 else { return nil }
        let code = String(cString: outLang)
        guard let matched = candidates.first(where: { baseCode($0.locale) == code }) else { return nil }
        return (matched, prob)
    }

    static func transcribe(_ buffers: [AVAudioPCMBuffer], locale: String, beam: UInt32 = 4,
                           contextTitle: String? = nil) -> (text: String, confidence: Double, letters: Int)? {
        guard isInstalled(locale) else { return nil }
        let samples = flatten(buffers)
        guard !samples.isEmpty else { return nil }
        let code = baseCode(locale)
        var errBuf = [CChar](repeating: 0, count: 512)
        let rawPtr: UnsafeMutablePointer<CChar>? = modelsDir.path.withCString { dirPtr in
            code.withCString { langPtr in
                samples.withUnsafeBufferPointer { buf in
                    if let title = contextTitle, !title.isEmpty {
                        return title.withCString { ctxPtr in
                            cicada_asr_transcribe_pcm(dirPtr, langPtr, buf.baseAddress, buf.count, 16_000, defaultThreads, beam, ctxPtr, &errBuf, errBuf.count)
                        }
                    }
                    return cicada_asr_transcribe_pcm(dirPtr, langPtr, buf.baseAddress, buf.count, 16_000, defaultThreads, beam, nil, &errBuf, errBuf.count)
                }
            }
        }
        guard let rawPtr else {
            let msg = String(cString: errBuf)
            debugLog("tinyasr transcribe error: \(msg)")
            return nil
        }
        defer { cicada_asr_free_string(rawPtr) }
        let json = String(cString: rawPtr)
        guard let data = json.data(using: .utf8),
              let pieces = try? JSONSerialization.jsonObject(with: data) as? [[String: Any]] else {
            return nil
        }
        let text = pieces.compactMap { ($0["text"] as? String)?.trimmingCharacters(in: .whitespaces) }
            .filter { !$0.isEmpty }
            .joined(separator: " ")
        let letters = text.filter { !$0.isWhitespace && !$0.isPunctuation }.count
        return (text, letters > 0 ? 0.92 : 0.0, letters)
    }
}

final class TinyASRStream: RecognitionStream, @unchecked Sendable {
    private final class EngineHolder: @unchecked Sendable {
        let ptr: OpaquePointer
        init(_ ptr: OpaquePointer) { self.ptr = ptr }
        deinit { cicada_asr_destroy(ptr) }
    }

    let format = TinyASR.audioFormat
    let results: AsyncThrowingStream<Recognition.Piece, Error>
    private let engine: EngineHolder
    private let lock = NSLock()
    private var closed = false
    private let pump: Task<Void, Never>

    init(locale: String?, drafts: Bool, candidates: [Lang] = sourceLanguages,
         phrases: Bool = false, beam: UInt32? = nil, lowCPU: Bool? = nil, threads: UInt32 = TinyASR.defaultThreads) throws {
        let dir = TinyASR.modelsDir.path
        let lang = locale.map { TinyASR.baseCode($0) } ?? "auto"
        let csv = candidates.map { TinyASR.baseCode($0.locale) }.filter { TinyASR.supportedCodes.contains($0) }.joined(separator: ",")
        let resolvedBeam: UInt32 = beam ?? (drafts ? 1 : 4)
        let resolvedLowCPU: Int32 = (lowCPU ?? drafts) ? 1 : 0
        var errBuf = [CChar](repeating: 0, count: 512)
        let created: OpaquePointer? = dir.withCString { dirPtr in
            lang.withCString { langPtr in
                csv.withCString { csvPtr in
                    var cfg = CicadaAsrConfig(
                        models_dir: dirPtr,
                        lang: langPtr,
                        candidates_csv: csvPtr,
                        threads: threads,
                        beam: resolvedBeam,
                        low_cpu: resolvedLowCPU,
                        phrases: phrases ? 1 : 0,
                        sample_rate: 16_000
                    )
                    return cicada_asr_create(&cfg, &errBuf, errBuf.count)
                }
            }
        }
        guard let created else {
            let reason = String(cString: errBuf)
            throw NSError(domain: "TinyASR", code: 1, userInfo: [NSLocalizedDescriptionKey: reason.isEmpty ? "TinyASR start failed" : reason])
        }
        let holder = EngineHolder(created)
        engine = holder
        let (stream, cont) = AsyncThrowingStream.makeStream(of: Recognition.Piece.self)
        results = stream
        pump = Task.detached(priority: .userInitiated) {
            defer { cont.finish() }
            while !Task.isCancelled {
                guard let cstr = cicada_asr_next_event(holder.ptr, 50) else { continue }
                let json = String(cString: cstr)
                cicada_asr_free_string(cstr)
                guard let data = json.data(using: .utf8),
                      let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                      let type = obj["type"] as? String else { continue }
                switch type {
                case "partial":
                    let text = (obj["text"] as? String) ?? ""
                    let start = (obj["start"] as? Double) ?? 0
                    let end = (obj["end"] as? Double) ?? start
                    cont.yield(.init(text: text, isFinal: false, start: start, end: end, confidence: nil))
                case "final":
                    let text = (obj["text"] as? String) ?? ""
                    let start = (obj["start"] as? Double) ?? 0
                    let end = (obj["end"] as? Double) ?? start
                    let evLang = obj["lang"] as? String
                    if !text.isEmpty {
                        cont.yield(.init(text: text, isFinal: true, start: start, end: end, confidence: nil, language: evLang))
                    }
                case "ready":
                    if let pack = obj["pack"] as? String, let chunk = obj["chunk_ms"] as? Int, let lang = obj["lang"] as? String {
                        debugLog("tinyasr ready: lang=\(lang) pack=\(pack) phrases=\(phrases) chunk=\(chunk)ms")
                    }
                case "lang":
                    if let lang = obj["lang"] as? String, let p = obj["prob"] as? Double {
                        debugLog(String(format: "tinyasr lid: %@ (%.2f)", lang, p))
                    }
                case "error":
                    let msg = (obj["message"] as? String) ?? "TinyASR error"
                    debugLog("tinyasr error: \(msg)")
                    cont.finish(throwing: NSError(domain: "TinyASR", code: 2, userInfo: [NSLocalizedDescriptionKey: msg]))
                    return
                case "eof":
                    return
                default:
                    break
                }
            }
        }
    }

    func setContext(title: String, description: String = "", caption: String = "", score: Float = 0) {
        lock.withLock {
            guard !closed else { return }
            title.withCString { t in
                description.withCString { d in
                    caption.withCString { c in
                        cicada_asr_set_context(engine.ptr, t, d, c, score)
                    }
                }
            }
        }
    }

    func append(_ buffer: AVAudioPCMBuffer) {
        let count = Int(buffer.frameLength)
        guard count > 0, let data = buffer.floatChannelData else { return }
        let rate = UInt32(buffer.format.sampleRate.rounded())
        lock.withLock {
            guard !closed else { return }
            _ = cicada_asr_push_audio(engine.ptr, data[0], count, rate)
        }
    }

    func finalize(through seconds: Double) async throws {
        lock.withLock {
            guard !closed else { return }
            cicada_asr_finalize(engine.ptr)
        }
    }

    func finish() async {
        lock.withLock {
            guard !closed else { return }
            cicada_asr_finish(engine.ptr)
        }
        await pump.value
    }

    func cancel() async {
        lock.withLock {
            guard !closed else { return }
            closed = true
            cicada_asr_cancel(engine.ptr)
        }
        pump.cancel()
        await pump.value
    }

    deinit {
        cicada_asr_cancel(engine.ptr)
    }
}
#endif
