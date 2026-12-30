import Foundation
import Testing
@testable import Cicada

@Suite struct DeepLTextTests {
    private final class Capture {
        var request: URLRequest?
        var body: [String: Any]? {
            request?.httpBody.flatMap { try? JSONSerialization.jsonObject(with: $0) as? [String: Any] }
        }
    }

    private func sender(_ status: Int, _ body: String, _ capture: Capture? = nil) -> DeepLText.Sender {
        { request in
            capture?.request = request
            let response = HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: nil, headerFields: nil)!
            return (Data(body.utf8), response)
        }
    }

    @Test func freeKeysGoToTheFreeHost() {
        #expect(DeepLText.host(for: "abc:fx").host == "api-free.deepl.com")
        #expect(DeepLText.host(for: "abc").host == "api.deepl.com")
        #expect(DeepLText.isFree("abc:fx"))
        #expect(!DeepLText.isFree("abc"))
    }

    @Test func codesMatchWhatDeepLExpects() {
        #expect(DeepLText.sourceCode("ru") == "RU")
        #expect(DeepLText.sourceCode("zh-CN") == "ZH")
        #expect(DeepLText.sourceCode("zh-TW") == "ZH")
        #expect(DeepLText.sourceCode("auto") == nil)
        #expect(DeepLText.sourceCode("") == nil)
        #expect(DeepLText.targetCode("en") == "EN-US")
        #expect(DeepLText.targetCode("zh-CN") == "ZH-HANS")
        #expect(DeepLText.targetCode("zh-TW") == "ZH-HANT")
        #expect(DeepLText.targetCode("pt") == "PT-BR")
        #expect(DeepLText.targetCode("ru") == "RU")
        #expect(DeepLText.targetCode("ja") == "JA")
    }

    @Test func requestCarriesTheKeyAndTheLanguages() throws {
        let capture = Capture()
        let req = try DeepLText.request(DeepLText.body(text: "Привет", source: "ru", target: "en"), key: "secret:fx")
        #expect(req.url?.absoluteString == "https://api-free.deepl.com/v2/translate")
        #expect(req.httpMethod == "POST")
        #expect(req.value(forHTTPHeaderField: "Authorization") == "DeepL-Auth-Key secret:fx")
        #expect(req.value(forHTTPHeaderField: "Content-Type") == "application/json")
        capture.request = req
        #expect(capture.body?["text"] as? [String] == ["Привет"])
        #expect(capture.body?["source_lang"] as? String == "RU")
        #expect(capture.body?["target_lang"] as? String == "EN-US")
    }

    @Test func autoSourceLeavesTheSourceOut() throws {
        let capture = Capture()
        capture.request = try DeepLText.request(DeepLText.body(text: "hello", source: "auto", target: "ru"), key: "k")
        #expect(capture.body?["source_lang"] == nil)
        #expect(capture.body?["target_lang"] as? String == "RU")
    }

    @Test func translateReturnsTheFirstTranslation() async throws {
        let body = #"{"translations":[{"detected_source_language":"RU","text":"Hi, how are you?"}]}"#
        let out = try await DeepLText.translate("Привет, как дела?", source: "ru", target: "en", key: "k",
                                                send: sender(200, body))
        #expect(out == "Hi, how are you?")
    }

    @Test func translateRejectsEmptyTextWithoutCalling() async {
        await #expect(throws: DeepLFailure.empty) {
            try await DeepLText.translate("   ", source: "ru", target: "en", key: "k", send: sender(200, "{}"))
        }
    }

    @Test func errorsAreTyped() async {
        await #expect(throws: DeepLFailure.invalidKey) {
            try await DeepLText.translate("hi", source: "en", target: "ru", key: "k", send: sender(401, "{}"))
        }
        await #expect(throws: DeepLFailure.quota) {
            try await DeepLText.translate("hi", source: "en", target: "ru", key: "k", send: sender(456, "{}"))
        }
        await #expect(throws: DeepLFailure.wrongHost) {
            try await DeepLText.translate("hi", source: "en", target: "ru", key: "k",
                                          send: sender(403, #"{"message":"Wrong endpoint. Use https://api-free.deepl.com."}"#))
        }
        await #expect(throws: DeepLFailure.invalidKey) {
            try await DeepLText.translate("hi", source: "en", target: "ru", key: "k",
                                          send: sender(403, #"{"message":"Forbidden"}"#))
        }
        await #expect(throws: DeepLFailure.rateLimited) {
            try await DeepLText.translate("hi", source: "en", target: "ru", key: "k", send: sender(429, "{}"))
        }
    }

    @Test func malformedReplyIsAParseFailure() async {
        await #expect(throws: DeepLFailure.parse) {
            try await DeepLText.translate("hi", source: "en", target: "ru", key: "k", send: sender(200, "not json"))
        }
        await #expect(throws: DeepLFailure.empty) {
            try await DeepLText.translate("hi", source: "en", target: "ru", key: "k",
                                          send: sender(200, #"{"translations":[{"text":""}]}"#))
        }
    }

    @Test func usageReadsCharactersAndVoiceMinutes() async throws {
        let body = #"{"character_count":1234,"character_limit":500000,"speech_to_text_minutes_count":12.5,"speech_to_text_minutes_limit":600}"#
        let usage = try await DeepLText.usage(key: "k", send: sender(200, body))
        #expect(usage.characters == 1234)
        #expect(usage.characterLimit == 500000)
        #expect(usage.speechMinutes == 12.5)
        #expect(usage.speechLimit == 600)
        #expect(usage.voiceAvailable)
    }

    @Test func freeUsageHasNoVoiceMinutes() async throws {
        let usage = try await DeepLText.usage(key: "k:fx", send: sender(200, #"{"character_count":0,"character_limit":1000000}"#))
        #expect(usage.characterLimit == 1000000)
        #expect(!usage.voiceAvailable)
        #expect(usage.speechLimit == nil)
    }

    @Test func emptyKeyIsRefusedBeforeAnyCall() async {
        await #expect(throws: DeepLFailure.noKey) {
            try await DeepLText.usage(key: "  ", send: sender(200, "{}"))
        }
    }

    @Test func healthPausesAfterRepeatedFailures() {
        var health = DeepLHealth()
        #expect(health.open())
        health.unreachable()
        #expect(health.open())
        health.unreachable()
        #expect(!health.open())
        health.succeeded()
        #expect(health.open())
    }
}
