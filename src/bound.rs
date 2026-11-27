//! Keeps every tool result small enough for a chat: at most 16 KiB of JSON. Long text
//! keeps its end (the newest log lines, the last test output), long lists their start.

use serde_json::Value;

pub const MAX_RESULT_BYTES: usize = 16 * 1024;

/// Text longer than this is cut by the tool itself before the general limit applies.
pub const TEXT_TAIL: usize = 8 * 1024;

/// The end of `text`, at most `max` bytes, cut at a character boundary.
pub fn tail(text: &str, max: usize) -> (String, bool) {
    if text.len() <= max {
        return (text.to_owned(), false);
    }
    let mut start = text.len() - max;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    (format!("…{}", &text[start..]), true)
}

/// Removes terminal colour codes and other control characters that would garble chat.
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\u{1b}' => {
                // CSI sequences: ESC [ … final byte in @..~
                if chars.peek() == Some(&'[') {
                    chars.next();
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                }
            }
            '\n' | '\t' => out.push(ch),
            '\r' => {}
            _ if ch.is_control() => {}
            _ => out.push(ch),
        }
    }
    out
}

/// Shrinks the longest strings and lists until the value fits, and marks it `truncated`.
pub fn fit(mut value: Value) -> Value {
    if size(&value) <= MAX_RESULT_BYTES {
        return value;
    }
    let mut text_limit = TEXT_TAIL;
    let mut list_limit = 256;
    while size(&value) > MAX_RESULT_BYTES - 64 && (text_limit > 64 || list_limit > 4) {
        shrink(&mut value, text_limit, list_limit);
        text_limit = (text_limit / 2).max(64);
        list_limit = (list_limit / 2).max(4);
        if let Value::Object(map) = &mut value {
            map.insert("truncated".into(), Value::Bool(true));
        }
    }
    if size(&value) > MAX_RESULT_BYTES {
        // Only reachable with very many keys; keep the words, drop the data.
        if let Value::Object(map) = &mut value {
            map.insert(
                "data".into(),
                Value::String("Too large to show; ask for less.".into()),
            );
        }
    }
    value
}

fn size(value: &Value) -> usize {
    value.to_string().len()
}

fn shrink(value: &mut Value, text_limit: usize, list_limit: usize) {
    match value {
        Value::String(text) if text.len() > text_limit => {
            *text = tail(text, text_limit).0;
        }
        Value::Array(items) => {
            items.truncate(list_limit);
            for item in items {
                shrink(item, text_limit, list_limit);
            }
        }
        Value::Object(map) => {
            for item in map.values_mut() {
                shrink(item, text_limit, list_limit);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tails_keep_the_end_at_a_character_boundary() {
        assert_eq!(tail("short", 10), ("short".to_owned(), false));
        let (cut, was_cut) = tail("ééééé", 3);
        assert!(was_cut);
        assert_eq!(cut, "…é");
    }

    #[test]
    fn control_characters_and_colours_are_removed() {
        assert_eq!(
            clean("\u{1b}[31mred\u{1b}[0m\r\nnext\tcol\u{7}"),
            "red\nnext\tcol"
        );
    }

    #[test]
    fn large_values_fit_and_say_so() {
        let value = json!({
            "summary": "ok",
            "data": {"lines": vec!["a line of log text"; 5000], "output": "y".repeat(50_000)}
        });
        let fitted = fit(value);
        assert!(fitted.to_string().len() <= MAX_RESULT_BYTES);
        assert_eq!(fitted["truncated"], true);
        assert_eq!(fitted["summary"], "ok");
        let small = json!({"summary": "ok"});
        assert_eq!(fit(small.clone()), small);
    }
}
