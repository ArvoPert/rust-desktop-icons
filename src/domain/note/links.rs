/// Finds http(s) URL spans in plain note text (start byte index is a char index).
pub fn spans(text: &[char]) -> Vec<(usize, usize, String)> {
    let mut out = vec![];
    let mut i = 0;
    while i < text.len() {
        let rest: String = text[i..].iter().collect();
        let lower = rest.to_ascii_lowercase();
        let at = lower.find("https://").or_else(|| lower.find("http://"));
        let Some(rel) = at else { break };
        let start = i + rel;
        let mut end = start;
        while end < text.len() {
            let c = text[end];
            if c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '`' | '{' | '}' | '|' | '\\' | '^' | '[') {
                break;
            }
            end += 1;
        }
        while end > start && matches!(text[end - 1], '.' | ',' | ';' | ':' | ')' | ']' | '!' | '?' | '\u{2026}') {
            end -= 1;
        }
        if end > start + 7 {
            let url: String = text[start..end].iter().collect();
            if url_ok(&url) {
                out.push((start, end, url));
                i = end;
                continue;
            }
        }
        i = start + 1;
    }
    out
}

pub fn at(text: &[char], index: usize) -> Option<String> {
    spans(text).into_iter().find(|(a, b, _)| (*a..*b).contains(&index)).map(|(_, _, u)| u)
}

fn url_ok(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    (lower.starts_with("https://") || lower.starts_with("http://"))
        && url.bytes().all(|b| b.is_ascii() && !b.is_ascii_control())
        && !url.contains(":///")
        && url[url.find("://").map(|i| i + 3).unwrap_or(0)..].contains('.')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn finds_urls_and_trims_trailing_punctuation() {
        let t = chars("See https://example.com/path, and http://a.co/x.");
        assert_eq!(
            spans(&t).into_iter().map(|(_, _, u)| u).collect::<Vec<_>>(),
            ["https://example.com/path", "http://a.co/x"].map(String::from).to_vec()
        );
        assert_eq!(at(&t, 5).as_deref(), Some("https://example.com/path"));
        assert_eq!(at(&chars("no link here"), 0), None);
        assert!(spans(&chars("http://bad")).is_empty());
    }
}
