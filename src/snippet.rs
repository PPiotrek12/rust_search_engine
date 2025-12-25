pub fn clamp_char_boundary(s: &str, byte_idx: usize) -> usize {
    if byte_idx >= s.len() {
        return s.len();
    }
    let mut last = 0;
    for (i, _) in s.char_indices() {
        if i > byte_idx {
            break;
        }
        last = i;
    }
    last
}

pub fn make_snippet(content: &str, tokens: &[String]) -> String {
    if content.is_empty() {
        return String::from("(no snippet)");
    }

    let lower = content.to_ascii_lowercase();
    let mut hit = None;
    for token in tokens {
        if token.len() < 3 {
            continue;
        }
        if let Some(pos) = lower.find(token) {
            hit = Some(pos);
            break;
        }
    }

    let center = hit.unwrap_or(0);
    let start = clamp_char_boundary(content, center.saturating_sub(80));
    let end = clamp_char_boundary(content, (center + 160).min(content.len()));

    let snippet: String = content[start..end].chars().collect();
    snippet.trim().to_string()
}
