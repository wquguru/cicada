import Foundation
import Testing
@testable import Cicada

@Suite struct TranscriptDisplayTests {
    private func line(src: String = "Hello.", dst: String? = "你好。", srcLang: String = "en", dstLang: String = "zh-CN",
                      fixes: [LineFix]? = nil) -> TranscriptLine {
        TranscriptLine(id: "1", t: 1, speaker: "them", src: src, dst: dst, srcLang: srcLang, dstLang: dstLang, fixes: fixes)
    }

    @Test func distinctTranslationFiltersEmptyAndSameText() {
        #expect(TranscriptDisplay.distinctTranslation(line()) == "你好。")
        #expect(TranscriptDisplay.distinctTranslation(line(dst: nil)) == nil)
        #expect(TranscriptDisplay.distinctTranslation(line(dst: "")) == nil)
        #expect(TranscriptDisplay.distinctTranslation(line(src: "今天开会", dst: "今天开会", srcLang: "zh-CN", dstLang: "zh-CN")) == nil)

        let fix = LineFix(from: "知聊", to: "知了")
        #expect(TranscriptDisplay.distinctTranslation(line(src: "知聊", dst: "知聊", srcLang: "zh-CN", dstLang: "zh-CN", fixes: [fix])) == nil)
        #expect(TranscriptDisplay.distinctTranslation(line(src: "知聊", dst: "知了", srcLang: "zh-CN", dstLang: "zh-CN", fixes: [fix])) == nil)
    }

    @Test func waitingTranslationOnlyWhenLiveCrossLanguageAndMissingDst() {
        #expect(TranscriptDisplay.waitingTranslation(line(dst: nil), translating: true))
        #expect(!TranscriptDisplay.waitingTranslation(line(dst: nil), translating: false))
        #expect(!TranscriptDisplay.waitingTranslation(line(dst: ""), translating: true))
        #expect(!TranscriptDisplay.waitingTranslation(line(dst: "你好。"), translating: true))
        #expect(!TranscriptDisplay.waitingTranslation(line(src: "今天开会", dst: nil, srcLang: "zh-CN", dstLang: "zh-CN"), translating: true))
    }

    @Test func quoteShowsSingleLineForSameLanguageOrEndedUntranslated() {
        let bilingual = TranscriptDisplay.quote(line(), translating: false)
        #expect(bilingual == .init(showSource: true, sourcePrimary: false, translation: .text("你好。")))

        let sameLang = TranscriptDisplay.quote(line(src: "今天开会", dst: "今天开会", srcLang: "zh-CN", dstLang: "zh-CN"), translating: true)
        #expect(sameLang == .init(showSource: true, sourcePrimary: true, translation: nil))

        let liveWaiting = TranscriptDisplay.quote(line(dst: nil), translating: true)
        #expect(liveWaiting == .init(showSource: true, sourcePrimary: false, translation: .waiting))

        let endedNoDst = TranscriptDisplay.quote(line(dst: nil), translating: false)
        #expect(endedNoDst == .init(showSource: true, sourcePrimary: true, translation: nil))
    }

    @Test func lineRespectsBothSrcAndDstModes() {
        let bilingual = line()
        #expect(TranscriptDisplay.line(bilingual, view: "both", translating: false)
                == .init(showSource: true, sourcePrimary: false, translation: .text("你好。")))
        #expect(TranscriptDisplay.line(bilingual, view: "src", translating: false)
                == .init(showSource: true, sourcePrimary: true, translation: nil))
        #expect(TranscriptDisplay.line(bilingual, view: "dst", translating: false)
                == .init(showSource: false, sourcePrimary: false, translation: .text("你好。")))

        let sameLang = line(src: "今天开会", dst: "今天开会", srcLang: "zh-CN", dstLang: "zh-CN")
        #expect(TranscriptDisplay.line(sameLang, view: "both", translating: false)
                == .init(showSource: true, sourcePrimary: true, translation: nil))
        #expect(TranscriptDisplay.line(sameLang, view: "src", translating: false)
                == .init(showSource: true, sourcePrimary: true, translation: nil))
        #expect(TranscriptDisplay.line(sameLang, view: "dst", translating: false)
                == .init(showSource: false, sourcePrimary: false, translation: .text("今天开会")))

        let pending = line(dst: nil)
        #expect(TranscriptDisplay.line(pending, view: "both", translating: true)
                == .init(showSource: true, sourcePrimary: false, translation: .waiting))
        #expect(TranscriptDisplay.line(pending, view: "src", translating: true)
                == .init(showSource: true, sourcePrimary: true, translation: nil))
        #expect(TranscriptDisplay.line(pending, view: "dst", translating: true)
                == .init(showSource: false, sourcePrimary: false, translation: .waiting))

        #expect(TranscriptDisplay.line(pending, view: "both", translating: false)
                == .init(showSource: true, sourcePrimary: true, translation: nil))
        #expect(TranscriptDisplay.line(pending, view: "dst", translating: false)
                == .init(showSource: true, sourcePrimary: true, translation: nil))

        let emptyDst = line(dst: "")
        #expect(TranscriptDisplay.line(emptyDst, view: "dst", translating: false)
                == .init(showSource: true, sourcePrimary: true, translation: nil))
    }

    @Test func liveNowDeduplicatesSameTextAndRespectsOriginalMode() {
        let bilingual = TranscriptDisplay.live(source: " Hello ", translation: " 你好 ", subtitles: "both", askingLanguage: false)
        #expect(bilingual.source == "Hello")
        #expect(bilingual.translation == "你好")

        let same = TranscriptDisplay.live(source: "今天开会", translation: "今天开会", subtitles: "both", askingLanguage: false)
        #expect(same.source == "今天开会")
        #expect(same.translation == nil)

        let originalOnly = TranscriptDisplay.live(source: "Hello", translation: "你好", subtitles: "original", askingLanguage: false)
        #expect(originalOnly.source == "Hello")
        #expect(originalOnly.translation == nil)

        let asking = TranscriptDisplay.live(source: "Hello", translation: "你好", subtitles: "both", askingLanguage: true)
        #expect(asking.source == "Hello")
        #expect(asking.translation == nil)
    }
}
