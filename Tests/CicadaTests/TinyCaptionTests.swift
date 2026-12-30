import Testing
@testable import Cicada

@Suite struct TinyCaptionTests {
    @Test func overlap() {
        let prefix = "Es ist kein Schleim, es ist nur Wasser."
        #expect(HeardText.removingEcho("Es ist nur Wasser. Wir sprechen weiter.", after: prefix) == "Wir sprechen weiter.")
        #expect(HeardText.removingEcho(prefix, after: prefix).isEmpty)
        #expect(HeardText.removingEcho("Ja, ja, das ist sehr sehr wichtig.", after: "Ja.") == "Ja, ja, das ist sehr sehr wichtig.")
        #expect(HeardText.removingEcho("Wir sind wieder im Haus. Wir sind wieder im Haus. Heute.", after: "") == "Wir sind wieder im Haus. Heute.")
    }

    @Test func incompleteClause() {
        let head = "Das ist ja diese Sache."
        #expect(HeardText.unfinishedTail(head + " Es ist aber bewiesen, dass")?.head == head)
        #expect(HeardText.unfinishedTail(head + " Es geht weiter.") == nil)
        #expect(HeardText.unfinishedTail("Die Nummer 8. Zu sprechen") == nil)
    }
}

extension TinyCaptionTests {
    @MainActor @Test func captionFlow() {
        let view = OverlayView()
        func rows(_ key: String) -> [String] {
            Mirror(reflecting: view).descendant(key) as? [String] ?? []
        }
        let a = ListenEngine.SubtitlePhrase(id: 1, segment: 1, text: "Добрый день.")
        let b = ListenEngine.SubtitlePhrase(id: 2, segment: 2, text: "Спасибо.")
        let c = ListenEngine.SubtitlePhrase(id: 3, segment: 3, text: String(repeating: "Продолжаем разговор. ", count: 8))
        view.setPhrases([a], width: 500)
        view.setPhrases([a, b], width: 500)
        #expect(rows("rows") == ["Добрый день. Спасибо."])
        view.setPhrases([a, b, c], width: 500)
        #expect(rows("rows").count == 1)
        #expect(rows("pending").count > 2)
        #expect(!view.advanceRow())
        let all = (rows("rows") + rows("pending")).joined(separator: " ")
        #expect(all == "Добрый день. Спасибо. " + c.text.dropLast())
        view.setPhrases([b, c], width: 500)
        #expect((rows("rows") + rows("pending")).joined(separator: " ") == all)
        view.setPhrases([], width: 500)
        #expect(rows("rows").isEmpty && rows("pending").isEmpty)
    }
}
