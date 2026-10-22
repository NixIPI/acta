/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! Reading and writing the KDL 2 files Acta owns: `acta.kdl`, corpus files, data
//! files and fix files.
//!
//! Writing is by hand so text stays readable, and every string is proven to
//! parse back to itself before it is used; a form that would not is replaced
//! by a fully escaped one.

use kdl::{KdlDocument, KdlNode, KdlValue};

pub fn parse(text: &str, origin: &str) -> Result<KdlDocument, String> {
    KdlDocument::parse_v2(text).map_err(|e| {
        let details: Vec<String> = e
            .diagnostics
            .iter()
            .map(|d| {
                let (line, col) = position(text, d.span.offset());
                let what = d
                    .message
                    .clone()
                    .or_else(|| d.label.clone())
                    .unwrap_or_else(|| "invalid KDL".into());
                match &d.help {
                    Some(help) => format!("{origin}:{line}:{col}: {what} ({help})"),
                    None => format!("{origin}:{line}:{col}: {what}"),
                }
            })
            .collect();
        if details.is_empty() {
            format!("{origin}: not valid KDL 2")
        } else {
            details.join("\n  ")
        }
    })
}

fn position(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset.min(text.len())];
    let line = before.matches('\n').count() + 1;
    let col = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    (line, col)
}

pub fn name(node: &KdlNode) -> &str {
    node.name().value()
}

pub fn args(node: &KdlNode) -> impl Iterator<Item = &KdlValue> {
    node.entries()
        .iter()
        .filter(|e| e.name().is_none())
        .map(|e| e.value())
}

pub fn props(node: &KdlNode) -> impl Iterator<Item = (&str, &KdlValue)> {
    node.entries()
        .iter()
        .filter_map(|e| e.name().map(|n| (n.value(), e.value())))
}

pub fn children(node: &KdlNode) -> &[KdlNode] {
    node.children().map(KdlDocument::nodes).unwrap_or(&[])
}

/// Refuse properties and children a node is not allowed to have.
pub fn only(
    node: &KdlNode,
    allowed_props: &[&str],
    allowed_children: &[&str],
) -> Result<(), String> {
    for (key, _) in props(node) {
        if !allowed_props.contains(&key) {
            return Err(format!("{}: unknown property {key:?}", name(node)));
        }
    }
    for child in children(node) {
        if !allowed_children.contains(&name(child)) {
            return Err(format!("{}: unknown child {:?}", name(node), name(child)));
        }
    }
    Ok(())
}

pub fn string(value: &KdlValue, what: &str) -> Result<String, String> {
    value
        .as_string()
        .map(str::to_string)
        .ok_or_else(|| format!("{what}: expected a string, found {value}"))
}

/// The node's only argument, as a string.
pub fn one_string(node: &KdlNode) -> Result<String, String> {
    let values: Vec<&KdlValue> = args(node).collect();
    match values.as_slice() {
        [value] => string(value, name(node)),
        _ => Err(format!("{}: expected exactly one argument", name(node))),
    }
}

/// Every argument of the node, as strings.
pub fn strings(node: &KdlNode) -> Result<Vec<String>, String> {
    args(node).map(|v| string(v, name(node))).collect()
}

pub fn one_bool(node: &KdlNode) -> Result<bool, String> {
    let values: Vec<&KdlValue> = args(node).collect();
    match values.as_slice() {
        [value] => value
            .as_bool()
            .ok_or_else(|| format!("{}: expected #true or #false", name(node))),
        _ => Err(format!("{}: expected exactly one argument", name(node))),
    }
}

pub fn prop_string(node: &KdlNode, key: &str) -> Result<Option<String>, String> {
    match node.get(key) {
        Some(value) => string(value, &format!("{} {key}", name(node))).map(Some),
        None => Ok(None),
    }
}

/// A value as a table cell or a comparable string.
pub fn shown(value: &KdlValue) -> String {
    match value {
        KdlValue::String(s) => s.clone(),
        KdlValue::Bool(b) => b.to_string(),
        KdlValue::Null => String::new(),
        KdlValue::Integer(i) => i.to_string(),
        KdlValue::Float(f) => f.to_string(),
    }
}

// --------------------------------------------------------------- writing

/// A string literal that parses back to exactly `value`. Multi-line text is
/// written as an indented raw block where that round-trips, single-line text
/// plainly or raw, and anything else fully escaped.
pub fn literal(value: &str, indent: &str) -> String {
    let candidates = if value.contains('\n') {
        vec![raw_block(value, indent), quoted(value)]
    } else if value.contains('"') || value.contains('\\') {
        vec![raw_line(value), quoted(value)]
    } else {
        vec![quoted(value)]
    };
    for candidate in candidates {
        if reads_back(&candidate, value) {
            return candidate;
        }
    }
    quoted(value)
}

/// A bare identifier where KDL allows one and it reads as a word, otherwise a
/// string literal.
pub fn word(value: &str) -> String {
    let bare = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        && !value.starts_with(|c: char| c.is_ascii_digit())
        && !(value.starts_with(['-', '.']) && value[1..].starts_with(|c: char| c.is_ascii_digit()))
        && !matches!(value, "true" | "false" | "null" | "inf" | "-inf" | "nan");
    if bare && reads_back(value, value) {
        value.to_string()
    } else {
        literal(value, "")
    }
}

fn hashes(value: &str) -> String {
    let mut n = 1;
    while value.contains(&format!("\"{}", "#".repeat(n))) {
        n += 1;
    }
    "#".repeat(n)
}

fn raw_line(value: &str) -> String {
    let h = hashes(value);
    format!("{h}\"{value}\"{h}")
}

fn raw_block(value: &str, indent: &str) -> String {
    let h = hashes(value);
    let inner = format!("{indent}    ");
    let mut out = format!("{h}\"\"\"\n");
    for line in value.split('\n') {
        if !line.is_empty() {
            out.push_str(&inner);
        }
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(&inner);
    out.push_str(&format!("\"\"\"{h}"));
    out
}

fn quoted(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() || disallowed(c) => {
                out.push_str(&format!("\\u{{{:x}}}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Code points KDL 2 forbids appearing literally.
fn disallowed(c: char) -> bool {
    matches!(c as u32,
        0x200E | 0x200F | 0x202A..=0x202E | 0x2066..=0x2069 | 0xFEFF | 0x2028 | 0x2029 | 0x85)
}

fn reads_back(literal: &str, value: &str) -> bool {
    let Ok(doc) = KdlDocument::parse_v2(&format!("n {literal}\n")) else {
        return false;
    };
    doc.nodes()
        .first()
        .and_then(|n| n.entries().first())
        .and_then(|e| e.value().as_string())
        == Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trips(value: &str) {
        for indent in ["", "    ", "        "] {
            let lit = literal(value, indent);
            assert!(reads_back(&lit, value), "{value:?} became {lit}");
        }
    }

    #[test]
    fn awkward_strings_round_trip() {
        for value in [
            "",
            "plain",
            "it's \"quoted\"",
            "back\\slash",
            "two\nlines",
            "trailing newline\n",
            "\nleading newline",
            "  indented\n    more\n",
            "whitespace-only line\n   \nafter",
            "trailing spaces   \nnext",
            "tab\there",
            "has \"\"\"# inside\nand \"## too",
            "crlf\r\nline",
            "bell \u{7} and bom \u{feff}",
            "em dash—tight and — spaced",
            "#1, \"Recommended\" (Recommended)",
        ] {
            round_trips(value);
        }
    }

    #[test]
    fn words() {
        assert_eq!(word("Q-0a1b2c"), "Q-0a1b2c");
        assert_eq!(word("Selected"), "Selected");
        assert_eq!(
            word("2026-10-20T01:02:03.456Z"),
            "\"2026-10-20T01:02:03.456Z\""
        );
        assert_eq!(word("true"), "\"true\"");
        assert_eq!(word("-1x"), "\"-1x\"");
        assert_eq!(word("two words"), "\"two words\"");
    }

    #[test]
    fn multi_line_text_is_a_raw_block() {
        let lit = literal("first\nsecond", "    ");
        assert!(lit.starts_with("#\"\"\"\n"), "{lit}");
    }
}
