pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn event_ready(lang: &str, pack: &str, chunk_ms: u32) -> String {
    format!(
        "{{\"type\":\"ready\",\"lang\":{},\"pack\":{},\"chunk_ms\":{chunk_ms}}}",
        esc(lang),
        esc(pack)
    )
}

pub fn event_lang(lang: &str, prob: f32) -> String {
    format!("{{\"type\":\"lang\",\"lang\":{},\"prob\":{prob:.4}}}", esc(lang))
}

pub fn event_partial(text: &str, start: f64, end: f64) -> String {
    format!(
        "{{\"type\":\"partial\",\"text\":{},\"start\":{start:.3},\"end\":{end:.3}}}",
        esc(text)
    )
}

pub fn event_final(text: &str, start: f64, end: f64, lang: &str) -> String {
    format!(
        "{{\"type\":\"final\",\"text\":{},\"start\":{start:.3},\"end\":{end:.3},\"lang\":{}}}",
        esc(text),
        esc(lang)
    )
}

pub fn event_error(message: &str) -> String {
    format!("{{\"type\":\"error\",\"message\":{}}}", esc(message))
}

pub fn event_eof() -> String {
    "{\"type\":\"eof\"}".to_string()
}

pub fn pieces_array(pieces: &[(String, f64, f64)]) -> String {
    let mut out = String::from("[");
    for (i, (text, start, end)) in pieces.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"text\":{},\"start\":{start:.3},\"end\":{end:.3}}}",
            esc(text)
        ));
    }
    out.push(']');
    out
}

#[cfg(test)]
mod tests {
    use super::esc;

    #[test]
    fn escapes_special_chars() {
        assert_eq!(esc("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
    }
}
