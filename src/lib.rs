//! Parsing of the constitution's Markdown that both the reading checker and
//! the `rule` reader use.

use std::ops::Range;

/// Each line that starts with `#`, as its byte offset and its text without
/// the line ending.
#[must_use]
pub fn headings(text: &str) -> Vec<(usize, &str)> {
    let mut headings = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with('#') {
            headings.push((offset, line.trim_end()));
        }
        offset += line.len();
    }
    headings
}

/// Whether `id` has the shape of a rule identifier, `NAMESPACE-NUMBER`.
#[must_use]
pub fn rule_id(id: &str) -> bool {
    let Some((namespace, number)) = id.split_once('-') else {
        return false;
    };
    !namespace.is_empty()
        && namespace.bytes().all(|b| b.is_ascii_uppercase())
        && !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit())
}

/// Each rule in `text`, in order, as its identifier and its byte range: from
/// its `### ID — Title` heading to the next heading of any level, or the end.
///
/// # Errors
///
/// A heading whose first word is a rule identifier but that is not written
/// `### ID — `.
pub fn rules(text: &str) -> Result<Vec<(&str, Range<usize>)>, String> {
    let headings = headings(text);
    let mut rules = Vec::new();
    for (index, (start, line)) in headings.iter().enumerate() {
        let id = line
            .trim_start_matches('#')
            .split_whitespace()
            .next()
            .unwrap_or("");
        if !rule_id(id) {
            continue;
        }
        if !line.starts_with(&format!("### {id} — ")) {
            return Err(format!("malformed rule heading: {line}"));
        }
        let end = headings.get(index + 1).map_or(text.len(), |h| h.0);
        rules.push((id, *start..end));
    }
    Ok(rules)
}
