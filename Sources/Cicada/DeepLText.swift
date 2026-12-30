import Foundation

// MARK: - DeepL text translation

enum DeepLFailure: Error, Equatable {
    case noKey
    case invalidKey
    case wrongHost
    case quota
    case rateLimited
    case http(Int)
    case timeout
    case network
    case parse
    case empty

    var reason: String {
        switch self {
        case .noKey: "noKey"
        case .invalidKey: "invalidKey"
        case .wrongHost: "wrongHost"
        case .quota: "quota"
        case .rateLimited: "rateLimited"
        case .http(let code): "http\(code)"
        case .timeout: "timeout"
        case .network: "network"
        case .parse: "parse"
        case .empty: "empty"
        }
    }
}

struct DeepLUsage: Equatable {
    var characters: Int = 0
    var characterLimit: Int?
    var speechMinutes: Double?
    var speechLimit: Double?
    var speechToSpeechMinutes: Double?
    var speechToSpeechLimit: Double?
    var voiceAvailable: Bool { (speechLimit ?? 0) > 0 }
}

enum DeepLText {
    typealias Sender = (URLRequest) async throws -> (Data, HTTPURLResponse)

    struct Request: Encodable, Equatable {
        var text: [String]
        var sourceLang: String?
        var targetLang: String
        var context: String?
        var modelType: String?

        enum CodingKeys: String, CodingKey {
            case text, context
            case sourceLang = "source_lang"
            case targetLang = "target_lang"
            case modelType = "model_type"
        }
    }

    static func isFree(_ key: String) -> Bool {
        key.trimmingCharacters(in: .whitespacesAndNewlines).hasSuffix(":fx")
    }

    static func host(for key: String) -> URL {
        URL(string: isFree(key) ? "https://api-free.deepl.com" : "https://api.deepl.com")!
    }

    static func sourceCode(_ code: String) -> String? {
        let raw = code.trimmingCharacters(in: .whitespaces)
        guard !raw.isEmpty, raw != "auto" else { return nil }
        if raw.hasPrefix("zh") { return "ZH" }
        return raw.split(separator: "-").first.map { $0.uppercased() }
    }

    static func targetCode(_ code: String) -> String {
        switch code {
        case "zh-CN": return "ZH-HANS"
        case "zh-TW": return "ZH-HANT"
        case "en": return "EN-US"
        case "pt": return "PT-BR"
        default:
            return code.split(separator: "-").first.map { $0.uppercased() } ?? code.uppercased()
        }
    }

    static func body(text: String, source: String, target: String, context: String? = nil) -> Request {
        Request(text: [text], sourceLang: sourceCode(source), targetLang: targetCode(target), context: context,
               modelType: nil)
    }

    static func request(_ body: Request, key: String, timeout: TimeInterval = 10) throws -> URLRequest {
        let trimmed = key.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { throw DeepLFailure.noKey }
        var req = URLRequest(url: host(for: trimmed).appendingPathComponent("v2/translate"))
        req.httpMethod = "POST"
        req.timeoutInterval = timeout
        req.setValue("DeepL-Auth-Key \(trimmed)", forHTTPHeaderField: "Authorization")
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        req.setValue("Cicada/1.1", forHTTPHeaderField: "User-Agent")
        req.httpBody = try JSONEncoder().encode(body)
        return req
    }

    static func translate(_ text: String, source: String, target: String, key: String,
                          context: String? = nil, send: Sender = DeepLText.send) async throws -> String {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { throw DeepLFailure.empty }
        let (data, http) = try await send(request(body(text: trimmed, source: source, target: target, context: context),
                                                 key: key))
        guard http.statusCode == 200 else { throw failure(http.statusCode, data) }
        guard
            let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
            let list = root["translations"] as? [[String: Any]],
            let out = list.first?["text"] as? String
        else { throw DeepLFailure.parse }
        let clean = out.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !clean.isEmpty else { throw DeepLFailure.empty }
        return clean
    }

    static func usage(key: String, send: Sender = DeepLText.send) async throws -> DeepLUsage {
        let trimmed = key.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { throw DeepLFailure.noKey }
        var req = URLRequest(url: host(for: trimmed).appendingPathComponent("v2/usage"))
        req.timeoutInterval = 10
        req.setValue("DeepL-Auth-Key \(trimmed)", forHTTPHeaderField: "Authorization")
        let (data, http) = try await send(req)
        guard http.statusCode == 200 else { throw failure(http.statusCode, data) }
        guard let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else { throw DeepLFailure.parse }
        var usage = DeepLUsage()
        usage.characters = number(root["character_count"]) ?? 0
        usage.characterLimit = number(root["character_limit"])
        usage.speechMinutes = double(root["speech_to_text_minutes_count"])
        usage.speechLimit = double(root["speech_to_text_minutes_limit"])
        usage.speechToSpeechMinutes = double(root["speech_to_speech_minutes_count"])
        usage.speechToSpeechLimit = double(root["speech_to_speech_minutes_limit"])
        return usage
    }

    static func failure(_ status: Int, _ data: Data) -> DeepLFailure {
        let text = String(decoding: data, as: UTF8.self).lowercased()
        switch status {
        case 401: return .invalidKey
        case 403: return text.contains("wrong endpoint") ? .wrongHost : .invalidKey
        case 456: return .quota
        case 429: return .rateLimited
        default: return .http(status)
        }
    }

    static func send(_ req: URLRequest) async throws -> (Data, HTTPURLResponse) {
        do {
            let (data, response) = try await URLSession.shared.data(for: req)
            guard let http = response as? HTTPURLResponse else { throw DeepLFailure.parse }
            return (data, http)
        } catch let failure as DeepLFailure {
            throw failure
        } catch let error as URLError {
            throw error.code == .timedOut ? DeepLFailure.timeout : DeepLFailure.network
        }
    }

    private static func number(_ value: Any?) -> Int? {
        if let n = value as? Int { return n }
        if let n = value as? Double { return Int(n) }
        if let s = value as? String { return Int(s) }
        return nil
    }

    private static func double(_ value: Any?) -> Double? {
        if let n = value as? Double { return n }
        if let n = value as? Int { return Double(n) }
        if let s = value as? String { return Double(s) }
        return nil
    }
}

struct DeepLHealth {
    static let downAfter = 2
    static let pause: TimeInterval = 60
    private(set) var failures = 0
    private(set) var until = Date.distantPast
    private(set) var down = false

    func open(_ now: Date = Date()) -> Bool { now >= until }

    mutating func succeeded() { failures = 0; until = .distantPast; down = false }

    mutating func unreachable(_ now: Date = Date()) {
        failures += 1
        if failures >= Self.downAfter { down = true; until = now.addingTimeInterval(Self.pause) }
    }

    mutating func rateLimited(_ now: Date = Date()) { until = now.addingTimeInterval(10) }

    mutating func networkChanged() { until = .distantPast }
}

// MARK: - DeepL service

@MainActor
final class DeepLService: ObservableObject {
    enum Plan: Equatable {
        case free, pro
        var name: String { self == .free ? "Free" : "Pro" }
    }

    enum State: Equatable {
        case none
        case unchecked
        case checking
        case ok(Plan)
        case invalidKey
        case quota
        case unreachable
    }

    @Published private(set) var state: State
    @Published private(set) var usage: DeepLUsage?
    @Published private(set) var lastSeconds: Double?
    @Published private(set) var checking = false

    var send: DeepLText.Sender = DeepLText.send

    init() {
        state = AIKey.read("deepl") == nil ? .none : .unchecked
    }

    var key: String? {
        AIKey.read("deepl")
    }

    var hasKey: Bool { key != nil }

    var plan: Plan? {
        guard let key else { return nil }
        return DeepLText.isFree(key) ? .free : .pro
    }

    var voiceAvailable: Bool {
        guard let plan, plan == .pro else { return false }
        return usage?.voiceAvailable ?? false
    }

    func setKey(_ raw: String) async {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        guard AIKey.save(trimmed, "deepl") else {
            state = .invalidKey
            return
        }
        state = .unchecked
        usage = nil
        await check()
    }

    func removeKey() {
        AIKey.remove("deepl")
        state = .none
        usage = nil
        lastSeconds = nil
    }

    func check() async {
        guard let key else {
            state = .none
            usage = nil
            return
        }
        guard !checking else { return }
        checking = true
        state = .checking
        defer { checking = false }
        do {
            usage = try await DeepLText.usage(key: key, send: send)
            state = .ok(plan ?? .pro)
        } catch let failure as DeepLFailure {
            switch failure {
            case .invalidKey, .wrongHost:
                state = .invalidKey
            case .quota:
                state = .quota
            case .network, .timeout:
                state = .unreachable
            default:
                state = .unreachable
            }
        } catch {
            state = .unreachable
        }
    }

    func translate(_ text: String, source: String, target: String, context: String? = nil) async throws -> String {
        guard let key else { throw DeepLFailure.noKey }
        let started = Date()
        do {
            let out = try await DeepLText.translate(text, source: source, target: target, key: key,
                                                    context: context, send: send)
            guard self.key == key else { throw DeepLFailure.noKey }
            lastSeconds = Date().timeIntervalSince(started)
            if !checking { state = .ok(plan ?? .pro) }
            return out
        } catch let failure as DeepLFailure {
            if self.key == key {
                switch failure {
                case .invalidKey, .wrongHost: state = .invalidKey
                case .quota: state = .quota
                case .network, .timeout: state = .unreachable
                default: break
                }
            }
            throw failure
        }
    }

}
