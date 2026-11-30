import Foundation

private let vietnameseBundle: Bundle? = {
    guard let url = Bundle.main.url(forResource: "vi", withExtension: "lproj") else { return nil }
    return Bundle(url: url)
}()

func L(_ value: String.LocalizationValue) -> String { String(localized: value, bundle: vietnameseBundle) }

var uiLocale: Locale { Locale(identifier: "vi") }

var uiIsChinese: Bool { false }

func dateText(_ date: Date, _ template: String) -> String {
    let f = DateFormatter()
    f.locale = uiLocale
    f.setLocalizedDateFormatFromTemplate(template)
    return f.string(from: date)
}

let appDisplayName = Bundle.main.object(forInfoDictionaryKey: "CFBundleName") as? String ?? L("知了")
