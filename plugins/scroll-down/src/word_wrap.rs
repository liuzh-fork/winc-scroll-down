//! Toggle `editor.wordWrap` in Winc's user `config.json` without losing other settings or comments.

use std::io;
use std::path::PathBuf;

/// Path of the per-user Winc `config.json` (`%APPDATA%\winc\config.json` on Windows, etc.).
pub fn config_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("WINC_CONFIG_PATH").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(path));
    }
    if cfg!(windows) {
        let appdata = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
        return Some(PathBuf::from(appdata).join("winc").join("config.json"));
    }
    let home = std::env::var_os("HOME")?;
    if cfg!(target_os = "macos") {
        return Some(
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("winc")
                .join("config.json"),
        );
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|p| !p.is_empty())
        .map_or_else(|| PathBuf::from(home).join(".config"), PathBuf::from);
    Some(base.join("winc").join("config.json"))
}

/// Current `editor.wordWrap` value in user config (defaults to `false`).
pub fn current_word_wrap() -> bool {
    current_word_wrap_in(config_path())
}

fn current_word_wrap_in(path: Option<PathBuf>) -> bool {
    path.and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| parse_config_value(&text))
        .unwrap_or(false)
}

fn parse_config_value(text: &str) -> Option<bool> {
    let stripped = strip_comments(text);
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&stripped) {
        return value
            .get("editor")
            .and_then(|e| e.get("wordWrap"))
            .and_then(serde_json::Value::as_bool);
    }
    None
}

fn strip_comments(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                out.push(bytes[i]);
                i += 1;
                while i < bytes.len() {
                    out.push(bytes[i]);
                    if bytes[i] == b'\\' && i + 1 < bytes.len() {
                        i += 1;
                        out.push(bytes[i]);
                    } else if bytes[i] == b'"' {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
            }
            b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'/' => {
                i += 2;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'*' => {
                i += 2;
                while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(bytes.len());
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    // Remove trailing commas outside strings (JSONC allows them, serde_json does not).
    let mut cleaned = Vec::with_capacity(out.len());
    let mut j = 0;
    while j < out.len() {
        if out[j] == b'"' {
            cleaned.push(out[j]);
            j += 1;
            while j < out.len() {
                cleaned.push(out[j]);
                if out[j] == b'\\' && j + 1 < out.len() {
                    j += 1;
                    cleaned.push(out[j]);
                } else if out[j] == b'"' {
                    j += 1;
                    break;
                }
                j += 1;
            }
            continue;
        }
        if out[j] == b',' {
            let mut k = j + 1;
            while k < out.len() && (out[k] as char).is_ascii_whitespace() {
                k += 1;
            }
            if k < out.len() && (out[k] == b'}' || out[k] == b']') {
                j += 1;
                continue;
            }
        }
        cleaned.push(out[j]);
        j += 1;
    }
    String::from_utf8(cleaned).unwrap_or_default()
}

/// Cursor that skips whitespace and JSONC comments and reads tokens.
struct Cursor<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(text: &'a str, pos: usize) -> Self {
        Self { text, pos }
    }

    fn bytes(&self) -> &'a [u8] {
        self.text.as_bytes()
    }

    fn skip_trivia(&mut self) {
        let bytes = self.bytes();
        while self.pos < bytes.len() {
            let b = bytes[self.pos];
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else if b == b'/' && self.pos + 1 < bytes.len() && bytes[self.pos + 1] == b'/' {
                self.pos += 2;
                while self.pos < bytes.len() && bytes[self.pos] != b'\n' {
                    self.pos += 1;
                }
            } else if b == b'/' && self.pos + 1 < bytes.len() && bytes[self.pos + 1] == b'*' {
                self.pos += 2;
                while self.pos + 1 < bytes.len()
                    && !(bytes[self.pos] == b'*' && bytes[self.pos + 1] == b'/')
                {
                    self.pos += 1;
                }
                self.pos = (self.pos + 2).min(bytes.len());
            } else {
                break;
            }
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_trivia();
        self.bytes().get(self.pos).copied()
    }

    /// Consume a double-quoted string starting at the next non-trivia position and return its byte span.
    fn string_span(&mut self) -> Option<(usize, usize)> {
        self.skip_trivia();
        if self.bytes().get(self.pos) != Some(&b'"') {
            return None;
        }
        let start = self.pos;
        self.pos += 1;
        let bytes = self.bytes();
        while self.pos < bytes.len() {
            if bytes[self.pos] == b'\\' {
                self.pos += 2;
                continue;
            }
            self.pos += 1;
            if bytes[self.pos - 1] == b'"' {
                return Some((start, self.pos));
            }
        }
        None
    }

    /// Skip a scalar value (string, number, true/false/null) and return its byte span.
    fn value_span(&mut self) -> Option<(usize, usize)> {
        self.skip_trivia();
        if self.bytes().get(self.pos) == Some(&b'"') {
            return self.string_span();
        }
        let start = self.pos;
        let bytes = self.bytes();
        while self.pos < bytes.len()
            && !bytes[self.pos].is_ascii_whitespace()
            && !matches!(bytes[self.pos], b',' | b'}' | b']')
        {
            self.pos += 1;
        }
        (self.pos > start).then_some((start, self.pos))
    }

    /// Given the next non-trivia byte at `{` or `[`, advance past the matching closing delimiter.
    fn skip_container(&mut self) -> Option<usize> {
        self.skip_trivia();
        let open = *self.bytes().get(self.pos)?;
        let close = match open {
            b'{' => b'}',
            b'[' => b']',
            _ => return None,
        };
        self.pos += 1;
        loop {
            match self.peek()? {
                b'"' => {
                    self.string_span()?;
                }
                b'{' | b'[' => {
                    self.skip_container()?;
                }
                b if b == close => {
                    self.pos += 1;
                    return Some(self.pos - 1);
                }
                b'}' | b']' => return None,
                _ => {
                    self.value_span()?;
                }
            }
        }
    }
}

/// Advance past one object member (value plus optional trailing comma) starting at `self.pos`.
fn skip_member(cursor: &mut Cursor<'_>) {
    let _ = cursor.peek();
    match cursor.bytes().get(cursor.pos).copied() {
        Some(b'{') => {
            let _ = cursor.skip_container();
        }
        Some(b'[') => {
            let _ = cursor.skip_container();
        }
        Some(_) => {
            let _ = cursor.value_span();
        }
        None => {}
    }
}

/// Find `key` in the object whose `{` is at `open_pos`, returning `(value_start, value_end, obj_end)`.
fn find_in_object(text: &str, open_pos: usize, key: &str) -> Option<(usize, usize, usize)> {
    let mut cursor = Cursor::new(text, open_pos + 1);
    let target = format!("\"{key}\"");
    loop {
        match cursor.peek()? {
            b'}' => return Some((0, 0, cursor.pos)),
            b'"' => {
                let (ks, ke) = cursor.string_span()?;
                let found = text[ks..ke] == target;
                if cursor.peek() != Some(b':') {
                    return None;
                }
                cursor.pos += 1;
                cursor.skip_trivia();
                if found {
                    let (vs, ve) = cursor.value_span()?;
                    // Find this object's closing brace.
                    let mut scan = Cursor::new(text, cursor.pos);
                    loop {
                        match scan.peek()? {
                            b'}' => return Some((vs, ve, scan.pos)),
                            b',' => scan.pos += 1,
                            b'"' => {
                                scan.string_span()?;
                            }
                            b'{' | b'[' => {
                                scan.skip_container()?;
                            }
                            _ => {
                                scan.value_span()?;
                            }
                        }
                    }
                }
                skip_member(&mut cursor);
            }
            b',' => cursor.pos += 1,
            _ => return None,
        }
    }
}

fn find_top_level_member(text: &str, key: &str) -> Option<(usize, usize, usize)> {
    let mut cursor = Cursor::new(text, 0);
    if cursor.peek() != Some(b'{') {
        return None;
    }
    let root_open = cursor.pos;
    cursor.pos += 1;
    loop {
        match cursor.peek() {
            None | Some(b'}') => return None,
            Some(b'"') => {
                let (ks, ke) = cursor.string_span()?;
                let found = &text[ks..ke] == key;
                if cursor.peek() != Some(b':') {
                    return None;
                }
                cursor.pos += 1;
                cursor.skip_trivia();
                if found {
                    let value_start = cursor.pos;
                    skip_member(&mut cursor);
                    return Some((value_start, cursor.pos, root_open));
                }
                skip_member(&mut cursor);
            }
            Some(b',') => cursor.pos += 1,
            _ => return None,
        }
    }
}

fn find_root_end(text: &str) -> Option<usize> {
    let mut cursor = Cursor::new(text, 0);
    if cursor.peek() != Some(b'{') {
        return None;
    }
    cursor.skip_container()
}

/// Render `text` with `editor.wordWrap` set to `on`, preserving formatting and comments.
pub fn render_toggle(text: &str, on: bool) -> String {
    let value = if on { "true" } else { "false" };
    let mut root = Cursor::new(text, 0);
    if root.peek() != Some(b'{') {
        return format!("{{\n  \"editor\": {{ \"wordWrap\": {value} }}\n}}\n");
    }
    let root_open = root.pos;
    if let Some((value_start, _, _)) = find_top_level_member(text, "\"editor\"") {
        let mut cursor = Cursor::new(text, value_start);
        if cursor.peek() == Some(b'{') {
            let editor_open = cursor.pos;
            if let Some((vs, ve, obj_end)) = find_in_object(text, editor_open, "wordWrap") {
                if vs < ve {
                    return format!("{}{}{}", &text[..vs], value, &text[ve..]);
                }
                return insert_in_object(
                    text,
                    editor_open,
                    obj_end,
                    &format!("\"wordWrap\": {value}"),
                );
            }
        }
    }
    let root_end = find_root_end(text).unwrap_or(root_open + 1);
    insert_in_object(
        text,
        root_open,
        root_end,
        &format!("\"editor\": {{ \"wordWrap\": {value} }}"),
    )
}

fn insert_in_object(text: &str, open: usize, obj_end: usize, entry: &str) -> String {
    // Find last non-whitespace, non-comment byte inside (open, obj_end).
    let mut cursor = Cursor::new(text, open + 1);
    let mut last_sig = None;
    loop {
        cursor.skip_trivia();
        if cursor.pos >= obj_end {
            break;
        }
        match cursor.bytes().get(cursor.pos).copied() {
            Some(b'"') => {
                if let Some((_, ke)) = cursor.string_span() {
                    last_sig = Some(ke - 1);
                } else {
                    break;
                }
            }
            Some(_) => {
                last_sig = Some(cursor.pos);
                cursor.pos += 1;
            }
            None => break,
        }
    }
    match last_sig {
        None => {
            let inner = &text[open + 1..obj_end];
            if inner.trim().is_empty() {
                format!("{}\n  {entry}\n{}", &text[..open + 1], &text[obj_end..])
            } else {
                // Comment-only body: keep comments and allow JSONC trailing comma.
                format!(
                    "{}\n  {entry},\n{}\n{}",
                    &text[..open + 1],
                    inner.trim(),
                    &text[obj_end..]
                )
            }
        }
        Some(b) if text.as_bytes()[b] == b'{' || text.as_bytes()[b] == b',' => {
            format!("{} {}{}", &text[..b + 1], entry, &text[obj_end..])
        }
        Some(b) => format!("{}, {}{}", &text[..b + 1], entry, &text[obj_end..]),
    }
}

/// Toggle `editor.wordWrap` in user `config.json` and return the new state.
pub fn toggle() -> io::Result<bool> {
    toggle_in(config_path())
}

fn toggle_in(path: Option<PathBuf>) -> io::Result<bool> {
    let path = path.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "could not determine Winc config directory",
        )
    })?;
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let next = !parse_config_value(&text).unwrap_or(false);
    let updated = render_toggle(&text, next);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, updated)?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::{current_word_wrap_in, render_toggle, strip_comments, toggle_in};

    #[test]
    fn toggles_existing_word_wrap_value_and_preserves_comments_and_other_keys() {
        let text = "{\n  // user settings\n  \"editor\": {\n    \"size\": 14, // font\n    \"wordWrap\": false,\n  },\n  \"theme\": \"dark\"\n}\n";
        let out = render_toggle(text, true);
        assert!(out.contains("\"size\": 14"), "{out}");
        assert!(out.contains("// font"), "{out}");
        assert!(out.contains("\"wordWrap\": true"), "{out}");
        assert!(!out.contains("\"wordWrap\": false"), "{out}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&strip_comments(&out))
                .unwrap()
                .pointer("/editor/wordWrap")
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );
    }

    #[test]
    fn inserts_word_wrap_into_existing_editor_without_trailing_comma() {
        let text = "{\n  \"editor\": {\n    \"size\": 16\n  },\n  \"ui\": {\"size\": 16}\n}";
        let out = render_toggle(text, true);
        assert!(out.contains("\"size\": 16, \"wordWrap\": true"), "{out}");
        assert!(out.contains("\"ui\": {\"size\": 16}"), "{out}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&out)
                .unwrap()
                .pointer("/editor/wordWrap")
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );
    }

    #[test]
    fn inserts_into_empty_editor_object_and_missing_editor_section() {
        let out = render_toggle("{\"editor\": {}}", true);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&out)
                .unwrap()
                .pointer("/editor/wordWrap")
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );
        let out = render_toggle("{\"editor\": {\n  // empty\n}}", true);
        assert!(out.contains("// empty"), "{out}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&strip_comments(&out))
                .unwrap()
                .pointer("/editor/wordWrap")
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );
        let out = render_toggle("{\"theme\": \"dark\"}", false);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&out)
                .unwrap()
                .pointer("/editor/wordWrap")
                .and_then(serde_json::Value::as_bool),
            Some(false)
        );
        assert!(out.contains("\"theme\": \"dark\""));
        let out = render_toggle("", true);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&out)
                .unwrap()
                .pointer("/editor/wordWrap")
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );
    }

    #[test]
    fn ignores_editor_keys_nested_deeper_or_in_comments() {
        let text = "{\n  /* \"editor\": { \"wordWrap\": true } */\n  \"lsp\": { \"editor\": { \"wordWrap\": true } },\n  \"editor\": {}\n}";
        let out = render_toggle(text, false);
        assert!(
            out.contains("\"lsp\": { \"editor\": { \"wordWrap\": true } }"),
            "{out}"
        );
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&strip_comments(&out))
                .unwrap()
                .pointer("/editor/wordWrap")
                .and_then(serde_json::Value::as_bool),
            Some(false)
        );
    }

    #[test]
    fn toggle_persists_to_explicit_config_path() {
        let dir = std::env::temp_dir().join(format!("winc-wrap-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        std::fs::write(&path, "{\"editor\":{\"size\":14}}").unwrap();
        assert!(!current_word_wrap_in(Some(path.clone())));
        assert!(toggle_in(Some(path.clone())).unwrap());
        assert!(current_word_wrap_in(Some(path.clone())));
        assert!(!toggle_in(Some(path.clone())).unwrap());
        assert!(!current_word_wrap_in(Some(path.clone())));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
