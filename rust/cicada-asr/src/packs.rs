use std::path::Path;

pub const VAD_FILE: &str = "silero_vad.onnx";
pub const LID_FILE: &str = "tinylid.bin";
pub const PACK_EN_RU_UK: &str = "en-ru-uk.tzf";
pub const PACK_FR_DE: &str = "fr-de.tzf";

pub fn normalize_lang(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase().replace('_', "-");
    trimmed.split('-').next().unwrap_or("").to_string()
}

pub fn pack_for_lang(lang: &str) -> Option<(&'static str, &'static str)> {
    match normalize_lang(lang).as_str() {
        "en" => Some(("en", PACK_EN_RU_UK)),
        "ru" => Some(("ru", PACK_EN_RU_UK)),
        "uk" => Some(("uk", PACK_EN_RU_UK)),
        "fr" => Some(("fr", PACK_FR_DE)),
        "de" => Some(("de", PACK_FR_DE)),
        _ => None,
    }
}

pub fn installed_candidates(models_dir: &Path, requested_csv: &str) -> Vec<&'static str> {
    let has_en = models_dir.join(PACK_EN_RU_UK).is_file();
    let has_fd = models_dir.join(PACK_FR_DE).is_file();
    let mut out = Vec::new();
    let source: Vec<String> = if requested_csv.trim().is_empty() {
        vec!["en", "ru", "uk", "de", "fr"]
            .into_iter()
            .map(String::from)
            .collect()
    } else {
        requested_csv.split(',').map(normalize_lang).collect()
    };
    for code in source {
        if let Some((canon, pack)) = pack_for_lang(&code) {
            let ok = (pack == PACK_EN_RU_UK && has_en) || (pack == PACK_FR_DE && has_fd);
            if ok && !out.contains(&canon) {
                out.push(canon);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{normalize_lang, pack_for_lang, PACK_EN_RU_UK, PACK_FR_DE};

    #[test]
    fn maps_locales_to_packs() {
        assert_eq!(normalize_lang("en-US"), "en");
        assert_eq!(normalize_lang("uk_UA"), "uk");
        assert_eq!(pack_for_lang("en-US"), Some(("en", PACK_EN_RU_UK)));
        assert_eq!(pack_for_lang("ru-RU"), Some(("ru", PACK_EN_RU_UK)));
        assert_eq!(pack_for_lang("uk-UA"), Some(("uk", PACK_EN_RU_UK)));
        assert_eq!(pack_for_lang("de-DE"), Some(("de", PACK_FR_DE)));
        assert_eq!(pack_for_lang("fr-FR"), Some(("fr", PACK_FR_DE)));
        assert_eq!(pack_for_lang("ja-JP"), None);
    }
}
