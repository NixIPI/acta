/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! Corpus files: one KDL file per conversation, holding the entries and
//! derived statements a book cites. Every write is read back and compared.

use std::collections::BTreeMap;
use std::path::Path;

use kdl::KdlNode;

use crate::kdl_io::{self, literal, word};

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub time: String,
    pub question: String,
    pub chosen: Vec<String>,
    pub text: String,
    pub options: Vec<Opt>,
    pub fixes: Vec<Fix>,
    pub quotes: Vec<Quotation>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Opt {
    pub label: String,
    pub description: String,
    pub preview: String,
    pub recommended: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fix {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quotation {
    pub key: String,
    pub class: String,
    pub confidence: String,
    pub excerpt: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Derived {
    pub key: String,
    pub confidence: String,
    pub statement: String,
    pub time: String,
    pub question: String,
    pub chose: String,
    pub excerpt: String,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Corpus {
    pub entries: Vec<Entry>,
    pub derived: Vec<Derived>,
}

pub const STATED: &str = "Stated";
pub const SELECTED: &str = "Selected";
pub const CLASSES: [&str; 2] = [STATED, SELECTED];
pub const CONFIRMED: &str = "confirmed";
pub const UNCONFIRMED: &str = "unconfirmed";
pub const CONFIDENCES: [&str; 2] = [CONFIRMED, UNCONFIRMED];
pub const EXTENSION: &str = "kdl";

/// Two archive timestamps name the same moment, whatever trailing zeros
/// their fractional seconds carry.
pub fn same_time(a: &str, b: &str) -> bool {
    normalize(a) == normalize(b)
}

fn normalize(time: &str) -> String {
    let Some((head, tail)) = time.split_once('.') else {
        return time.to_string();
    };
    let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
    let rest = &tail[digits.len()..];
    let digits = digits.trim_end_matches('0');
    if digits.is_empty() {
        format!("{head}{rest}")
    } else {
        format!("{head}.{digits}{rest}")
    }
}

/// Every corpus file in `dir`, keyed by file name.
pub fn load_all(dir: &Path) -> Result<BTreeMap<String, Corpus>, String> {
    let mut out = BTreeMap::new();
    let Ok(listing) = std::fs::read_dir(dir) else {
        return Ok(out);
    };
    for item in listing {
        let path = item.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.extension().and_then(|e| e.to_str()) != Some(EXTENSION) {
            continue;
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        out.insert(name, load(&path)?);
    }
    Ok(out)
}

pub fn load(path: &Path) -> Result<Corpus, String> {
    if !path.exists() {
        return Ok(Corpus::default());
    }
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&raw, &path.display().to_string())
}

pub fn parse(raw: &str, origin: &str) -> Result<Corpus, String> {
    let doc = kdl_io::parse(raw, origin)?;
    let mut corpus = Corpus::default();
    for node in doc.nodes() {
        let result = match kdl_io::name(node) {
            "entry" => entry(node).map(|e| corpus.entries.push(e)),
            "derived" => derived(node).map(|d| corpus.derived.push(d)),
            other => Err(format!("unknown node {other:?}")),
        };
        result.map_err(|e| format!("{origin}: {e}"))?;
    }
    Ok(corpus)
}

fn entry(node: &KdlNode) -> Result<Entry, String> {
    kdl_io::only(
        node,
        &[],
        &[
            "question", "chosen", "text", "option", "fix", "quote", "selected",
        ],
    )?;
    let mut entry = Entry {
        time: kdl_io::one_string(node)?,
        question: String::new(),
        chosen: Vec::new(),
        text: String::new(),
        options: Vec::new(),
        fixes: Vec::new(),
        quotes: Vec::new(),
    };
    for child in kdl_io::children(node) {
        match kdl_io::name(child) {
            "question" => entry.question = kdl_io::one_string(child)?,
            "chosen" => entry.chosen = kdl_io::strings(child)?,
            "text" => entry.text = kdl_io::one_string(child)?,
            "option" => {
                kdl_io::only(child, &["recommended"], &["description", "preview"])?;
                let mut option = Opt {
                    label: kdl_io::one_string(child)?,
                    description: String::new(),
                    preview: String::new(),
                    recommended: child
                        .get("recommended")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false),
                };
                for part in kdl_io::children(child) {
                    match kdl_io::name(part) {
                        "description" => option.description = kdl_io::one_string(part)?,
                        _ => option.preview = kdl_io::one_string(part)?,
                    }
                }
                entry.options.push(option);
            }
            "fix" => entry.fixes.push(fix(child)?),
            node => {
                kdl_io::only(child, &["confidence"], &["excerpt"])?;
                let excerpt = kdl_io::children(child)
                    .first()
                    .map(kdl_io::one_string)
                    .transpose()?
                    .unwrap_or_default();
                entry.quotes.push(Quotation {
                    key: kdl_io::one_string(child)?,
                    class: if node == "selected" { SELECTED } else { STATED }.into(),
                    confidence: kdl_io::prop_string(child, "confidence")?.unwrap_or_default(),
                    excerpt,
                });
            }
        }
    }
    Ok(entry)
}

/// A fix, as `fix from=… to=…` or with `from` and `to` children.
pub fn fix(node: &KdlNode) -> Result<Fix, String> {
    kdl_io::only(node, &["from", "to"], &["from", "to"])?;
    let mut from = kdl_io::prop_string(node, "from")?;
    let mut to = kdl_io::prop_string(node, "to")?;
    for part in kdl_io::children(node) {
        match kdl_io::name(part) {
            "from" => from = Some(kdl_io::one_string(part)?),
            _ => to = Some(kdl_io::one_string(part)?),
        }
    }
    match (from, to) {
        (Some(from), Some(to)) => Ok(Fix { from, to }),
        _ => Err("fix: needs both from and to".into()),
    }
}

fn derived(node: &KdlNode) -> Result<Derived, String> {
    kdl_io::only(
        node,
        &["confidence"],
        &["statement", "time", "question", "chose", "excerpt"],
    )?;
    let mut derived = Derived {
        key: kdl_io::one_string(node)?,
        confidence: kdl_io::prop_string(node, "confidence")?.unwrap_or_default(),
        statement: String::new(),
        time: String::new(),
        question: String::new(),
        chose: String::new(),
        excerpt: String::new(),
    };
    for child in kdl_io::children(node) {
        let value = kdl_io::one_string(child)?;
        match kdl_io::name(child) {
            "statement" => derived.statement = value,
            "time" => derived.time = value,
            "question" => derived.question = value,
            "chose" => derived.chose = value,
            _ => derived.excerpt = value,
        }
    }
    Ok(derived)
}

/// Write a corpus file and prove it reads back unchanged. An existing file
/// keeps its leading comment block; a new one opens with `header`.
pub fn save(path: &Path, corpus: &Corpus, header: &str) -> Result<(), String> {
    let lead = match std::fs::read_to_string(path) {
        Ok(existing) => leading_comments(&existing),
        Err(_) => header_block(header),
    };
    let rendered = format!("{lead}{}", render(corpus));
    let parsed = parse(&rendered, &path.display().to_string())
        .map_err(|e| format!("rendered corpus does not parse: {e}"))?;
    if &parsed != corpus {
        return Err(format!(
            "{}: an entry does not read back as it was written",
            path.display()
        ));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, rendered).map_err(|e| format!("{}: {e}", path.display()))
}

/// The comments and blank lines a file opens with, block comments included.
pub fn leading_comments(text: &str) -> String {
    let mut out = String::new();
    let mut in_block = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if in_block || trimmed.starts_with("/*") {
            in_block = !line.contains("*/");
        } else if !(trimmed.starts_with("//") || trimmed.is_empty()) {
            break;
        }
        out.push_str(line);
        out.push('\n');
    }
    header_block(&out)
}

pub fn header_block(header: &str) -> String {
    let header = header.trim_end_matches('\n');
    if header.is_empty() {
        String::new()
    } else {
        format!("{header}\n")
    }
}

pub fn render(corpus: &Corpus) -> String {
    let mut out = String::new();
    for entry in &corpus.entries {
        out.push_str(&format!("\nentry {} {{\n", literal(&entry.time, "")));
        let i = "    ";
        if !entry.question.is_empty() {
            out.push_str(&format!("{i}question {}\n", literal(&entry.question, i)));
        }
        if !entry.chosen.is_empty() {
            let chosen: Vec<String> = entry.chosen.iter().map(|c| literal(c, i)).collect();
            out.push_str(&format!("{i}chosen {}\n", chosen.join(" ")));
        }
        if !entry.text.is_empty() {
            out.push_str(&format!("{i}text {}\n", literal(&entry.text, i)));
        }
        for option in &entry.options {
            out.push_str(&format!("{i}option {}", literal(&option.label, i)));
            if option.recommended {
                out.push_str(" recommended=#true");
            }
            if option.description.is_empty() && option.preview.is_empty() {
                out.push('\n');
                continue;
            }
            let ii = "        ";
            out.push_str(" {\n");
            if !option.description.is_empty() {
                out.push_str(&format!(
                    "{ii}description {}\n",
                    literal(&option.description, ii)
                ));
            }
            if !option.preview.is_empty() {
                out.push_str(&format!("{ii}preview {}\n", literal(&option.preview, ii)));
            }
            out.push_str(&format!("{i}}}\n"));
        }
        for fix in &entry.fixes {
            let ii = "        ";
            out.push_str(&format!(
                "{i}fix {{\n{ii}from {}\n{ii}to {}\n{i}}}\n",
                literal(&fix.from, ii),
                literal(&fix.to, ii)
            ));
        }
        for quote in &entry.quotes {
            let ii = "        ";
            let node = if quote.class == SELECTED {
                "selected"
            } else {
                "quote"
            };
            out.push_str(&format!(
                "{i}{node} {} confidence={} {{\n{ii}excerpt {}\n{i}}}\n",
                word(&quote.key),
                word(&quote.confidence),
                literal(&quote.excerpt, ii)
            ));
        }
        out.push_str("}\n");
    }
    for derived in &corpus.derived {
        let i = "    ";
        out.push_str(&format!(
            "\nderived {} confidence={} {{\n",
            word(&derived.key),
            word(&derived.confidence)
        ));
        out.push_str(&format!(
            "{i}statement {}\n",
            literal(&derived.statement, i)
        ));
        if !derived.time.is_empty() {
            out.push_str(&format!("{i}time {}\n", literal(&derived.time, i)));
        }
        if !derived.question.is_empty() {
            out.push_str(&format!("{i}question {}\n", literal(&derived.question, i)));
        }
        if !derived.chose.is_empty() {
            out.push_str(&format!("{i}chose {}\n", literal(&derived.chose, i)));
        }
        if !derived.excerpt.is_empty() {
            out.push_str(&format!("{i}excerpt {}\n", literal(&derived.excerpt, i)));
        }
        out.push_str("}\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(text: &str) -> Entry {
        Entry {
            time: "2026-10-20T01:02:03.456Z".into(),
            question: "Which?".into(),
            chosen: vec!["A, with a comma".into()],
            text: text.to_string(),
            options: vec![
                Opt {
                    label: "A, with a comma".into(),
                    description: "first \"one\"\nover two lines".into(),
                    preview: String::new(),
                    recommended: true,
                },
                Opt {
                    label: "B".into(),
                    description: String::new(),
                    preview: String::new(),
                    recommended: false,
                },
            ],
            fixes: vec![Fix {
                from: "teh".into(),
                to: "the".into(),
            }],
            quotes: vec![Quotation {
                key: "Q-0a1b2c".into(),
                class: "Stated".into(),
                confidence: "confirmed".into(),
                excerpt: "[...] text".into(),
            }],
        }
    }

    #[test]
    fn awkward_text_round_trips() {
        let texts = [
            "plain",
            "it's \"quoted\"",
            "two\nlines",
            "ends in a quote'",
            "has \"\"\"# inside\nand more",
            "tab\tand back\\slash",
            "control \u{7} char",
            "em dash—tight",
            "   \nwhitespace-only line above\n",
        ];
        let corpus = Corpus {
            entries: texts.iter().map(|t| entry(t)).collect(),
            derived: vec![Derived {
                key: "D-0a1b2d".into(),
                confidence: UNCONFIRMED.into(),
                statement: "A thing\nholds.".into(),
                time: "2026-10-20T01:02:03.456Z".into(),
                question: "Confirm?".into(),
                chose: String::new(),
                excerpt: String::new(),
            }],
        };
        let rendered = render(&corpus);
        assert_eq!(parse(&rendered, "test").unwrap(), corpus, "{rendered}");
    }

    #[test]
    fn unknown_nodes_are_refused() {
        assert!(parse("entry \"t\" { mood \"x\" }", "t").is_err());
        assert!(parse("other \"t\"", "t").is_err());
    }

    #[test]
    fn times_compare_without_trailing_zeros() {
        assert!(same_time(
            "2026-10-20T01:02:03.400Z",
            "2026-10-20T01:02:03.4Z"
        ));
        assert!(same_time(
            "2026-10-20T01:02:03.000Z",
            "2026-10-20T01:02:03Z"
        ));
        assert!(!same_time(
            "2026-10-20T01:02:03.4Z",
            "2026-10-20T01:02:03.41Z"
        ));
    }

    #[test]
    fn headers() {
        let dir = std::env::temp_dir().join(format!("acta-corpus-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("root.kdl");
        let corpus = Corpus {
            entries: vec![entry("hello")],
            derived: Vec::new(),
        };
        save(&path, &corpus, "/* new\n */").unwrap();
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .starts_with("/* new\n */\n\nentry")
        );
        std::fs::write(&path, "/* kept\n * lines\n */\n\n// note\n\nentry \"x\"\n").unwrap();
        save(&path, &corpus, "/* new\n */").unwrap();
        let written = std::fs::read_to_string(&path).unwrap();
        assert!(
            written.starts_with("/* kept\n * lines\n */\n\n// note\n\nentry"),
            "{written}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_selected_option_is_its_own_node() {
        let text = "entry \"2026-01-01T00:00:00Z\" {\n    question \"Which?\"\n    chosen \"A\"\n    option \"A\" {\n        description \"Pick A.\"\n    }\n    selected O-0a1b2c confidence=confirmed {\n        excerpt \"Pick A.\"\n    }\n}\n";
        let corpus = parse(text, "x.kdl").unwrap();
        assert_eq!(corpus.entries[0].quotes[0].class, SELECTED);
        assert_eq!(parse(&render(&corpus), "x.kdl").unwrap(), corpus);
        assert!(render(&corpus).contains("selected O-0a1b2c confidence=confirmed"));
        let old = text.replace("selected O-0a1b2c", "quote O-0a1b2c class=Selected");
        assert!(parse(&old, "x.kdl").is_err());
    }
}
