/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! The mdBook preprocessor's work: `{{#quote}}`, `{{#derived}}`, `{{#data}}`
//! and `{{#index}}`. A key or a data file that does not exist stops the build.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use crate::book::named;
use crate::config::{Config, Repository};
use crate::corpus::{self, Derived, Quotation};
use crate::data;
use crate::ids::{self, Kind, Patterns};

type Row = (String, String, String, String);

#[derive(Default)]
struct Index {
    requirements: Vec<Row>,
    commitments: Vec<Row>,
    citations: BTreeMap<String, Vec<(String, String)>>,
    chapters: BTreeMap<String, Vec<(String, String, String)>>,
}

struct Sources<'a> {
    config: &'a Config,
    patterns: Patterns,
    quotes: BTreeMap<String, Quotation>,
    derived: BTreeMap<String, Derived>,
    index: Index,
    across: Across,
}

/// What other books in the repository define, for linking references to them.
#[derive(Default)]
struct Across {
    patterns: Patterns,
    own: BTreeSet<String>,
    elsewhere: BTreeMap<String, (String, String, String)>,
}

/// Expand every directive in an mdBook `[context, book]` pair, returning the book.
pub fn preprocess(input: &Value) -> Result<Value, String> {
    let context = input.get(0).ok_or("preprocessor input has no context")?;
    let root = context
        .get("root")
        .and_then(Value::as_str)
        .ok_or("preprocessor context has no root")?;
    let src = context
        .pointer("/config/book/src")
        .and_then(Value::as_str)
        .unwrap_or("src");
    let repository = Repository::find(Path::new(root))?;
    let config = repository.book_at(&Path::new(root).join(src))?;
    let mut book = input
        .get(1)
        .cloned()
        .ok_or("preprocessor input has no book")?;

    let mut quotes = BTreeMap::new();
    let mut derived = BTreeMap::new();
    for file in corpus::load_all(&config.corpus_dir())?.into_values() {
        for entry in file.entries {
            for quote in entry.quotes {
                quotes.insert(quote.key.clone(), quote);
            }
        }
        for statement in file.derived {
            derived.insert(statement.key.clone(), statement);
        }
    }

    let patterns = Patterns::of(config);
    let mut sources = Sources {
        config,
        patterns,
        quotes,
        derived,
        index: Index::default(),
        across: across(&repository, config)?,
    };
    let mut index = Index::default();
    gather(&book, &mut index, &sources);
    index.requirements.sort();
    index.commitments.sort();
    sources.index = index;

    walk(&mut book, &sources, "")?;
    Ok(book)
}

fn across(repository: &Repository, config: &Config) -> Result<Across, String> {
    let mut across = Across {
        patterns: Patterns::all(repository),
        ..Across::default()
    };
    for book in &repository.books {
        let Some(name) = &book.name else { continue };
        let mine = book.name == config.name;
        for found in ids::scan(book, &Patterns::of(book))?.definitions() {
            if mine {
                across.own.insert(found.hex.clone());
                continue;
            }
            let chapter = found
                .file
                .strip_prefix(&book.book.src)
                .unwrap_or(&found.file)
                .with_extension("html");
            across.elsewhere.insert(
                found.hex.clone(),
                (
                    name.clone(),
                    chapter.display().to_string(),
                    found.id.clone(),
                ),
            );
        }
    }
    Ok(across)
}

fn gather(node: &Value, index: &mut Index, sources: &Sources) {
    match node {
        Value::Object(map) => {
            let content = map.get("content").and_then(Value::as_str);
            let path = map.get("path").and_then(Value::as_str);
            let name = map.get("name").and_then(Value::as_str);
            if let (Some(content), Some(path), Some(name)) = (content, path, name) {
                for (id, statement) in
                    ids::definitions(content, &sources.patterns, Kind::Requirement)
                {
                    index
                        .requirements
                        .push((id, statement, name.to_string(), path.to_string()));
                }
                for (id, statement) in
                    ids::definitions(content, &sources.patterns, Kind::Commitment)
                {
                    index
                        .commitments
                        .push((id, statement, name.to_string(), path.to_string()));
                }
                let mut keys = named(content, "{{#quote ");
                keys.extend(named(content, "{{#option "));
                keys.extend(named(content, "{{#derived "));
                for table in named(content, "{{#data ") {
                    let file = sources
                        .config
                        .data_dir()
                        .join(format!("{table}.{}", data::EXTENSION));
                    if let Some(key) = data::load(&file).ok().and_then(|d| d.provenance) {
                        keys.push(key);
                    }
                }
                for key in keys {
                    index
                        .citations
                        .entry(key)
                        .or_default()
                        .push((name.to_string(), path.to_string()));
                }
                let under: Vec<(String, String, String)> = map
                    .get("sub_items")
                    .and_then(Value::as_array)
                    .map(|items| items.iter().filter_map(chapter_entry).collect())
                    .unwrap_or_default();
                if !under.is_empty() {
                    index.chapters.insert(path.to_string(), under);
                }
            }
            for (_, v) in map.iter() {
                gather(v, index, sources);
            }
        }
        Value::Array(items) => {
            for item in items {
                gather(item, index, sources);
            }
        }
        _ => {}
    }
}

fn chapter_entry(item: &Value) -> Option<(String, String, String)> {
    let chapter = item.get("Chapter")?;
    let name = chapter.get("name").and_then(Value::as_str)?;
    let path = chapter.get("path").and_then(Value::as_str)?;
    let content = chapter.get("content").and_then(Value::as_str).unwrap_or("");
    Some((name.to_string(), path.to_string(), opening(content)))
}

/// A chapter's first sentence, skipping comments and headings.
fn opening(content: &str) -> String {
    let mut paragraph = String::new();
    let mut in_comment = false;
    for line in content.lines() {
        let line = line.trim();
        if in_comment {
            in_comment = !line.ends_with("-->");
            continue;
        }
        if line.starts_with("<!--") {
            in_comment = !line.ends_with("-->");
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            if paragraph.is_empty() {
                continue;
            }
            break;
        }
        if !paragraph.is_empty() {
            paragraph.push(' ');
        }
        paragraph.push_str(line);
    }
    match paragraph.find(". ") {
        Some(at) => paragraph[..=at].to_string(),
        None => paragraph,
    }
}

fn walk(node: &mut Value, sources: &Sources, here: &str) -> Result<(), String> {
    match node {
        Value::Object(map) => {
            let here = map
                .get("path")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| here.to_string());
            if let Some(Value::String(content)) = map.get_mut("content") {
                *content = expand(content, sources, &here)
                    .map_err(|problem| format!("{here}: {problem}"))?;
            }
            for (_, v) in map.iter_mut() {
                walk(v, sources, &here)?;
            }
        }
        Value::Array(items) => {
            for item in items.iter_mut() {
                walk(item, sources, here)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn expand(content: &str, sources: &Sources, here: &str) -> Result<String, String> {
    const DATA: &str = "{{#data ";
    const QUOTE: &str = "{{#quote ";
    const OPTION: &str = "{{#option ";
    const DERIVED: &str = "{{#derived ";
    const INDEX: &str = "{{#index ";
    const CLOSE: &str = "}}";

    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    loop {
        let next = [DATA, QUOTE, OPTION, DERIVED, INDEX]
            .iter()
            .filter_map(|open| rest.find(open).map(|at| (at, *open)))
            .min_by_key(|(at, _)| *at);
        let Some((start, open)) = next else { break };
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(CLOSE) else { break };
        let name = after[..end].trim();
        if rest[..start].ends_with('\\') {
            out.push_str(&rest[..start - 1]);
            out.push_str(&rest[start..start + open.len() + end + CLOSE.len()]);
            rest = &after[end + CLOSE.len()..];
            continue;
        }
        out.push_str(&rest[..start]);
        out.push_str(&match open {
            DATA => table(name, sources)?,
            QUOTE => quotation(name, "Q-", sources)?,
            OPTION => quotation(name, "O-", sources)?,
            DERIVED => derivation(name, sources)?,
            _ => index(name, sources, here)?,
        });
        rest = &after[end + CLOSE.len()..];
    }
    out.push_str(rest);
    Ok(link_across(&out, sources, here))
}

fn table(name: &str, sources: &Sources) -> Result<String, String> {
    let path = sources
        .config
        .data_dir()
        .join(format!("{name}.{}", data::EXTENSION));
    let data = data::load(&path)?;
    let headers = data.headers.clone().unwrap_or_else(|| data.columns.clone());

    let mut out = String::new();
    if let Some(title) = &data.title {
        out.push_str(&format!("**{title}**\n\n"));
    }
    if let Some(description) = &data.description {
        out.push_str(&format!("{description}\n\n"));
    }
    if let Some(key) = &data.provenance {
        out.push_str(&if key.starts_with("D-") {
            derivation(key, sources)?
        } else if key.starts_with("O-") {
            quotation(key, "O-", sources)?
        } else {
            quotation(key, "Q-", sources)?
        });
    }
    out.push_str(&format!("| {} |\n", headers.join(" | ")));
    out.push_str(&format!(
        "|{}|\n",
        headers.iter().map(|_| "---").collect::<Vec<_>>().join("|")
    ));
    for row in &data.rows {
        let cells: Vec<String> = data
            .columns
            .iter()
            .map(|key| {
                row.get(key)
                    .map(|cell| {
                        cell.values()
                            .iter()
                            .map(|v| escape(&v.shown()))
                            .collect::<Vec<_>>()
                            .join(" · ")
                    })
                    .unwrap_or_default()
            })
            .collect();
        out.push_str(&format!("| {} |\n", cells.join(" | ")));
    }
    Ok(out)
}

/// A quotation (`Q-`, from `{{#quote}}`) or a selected option (`O-`, from
/// `{{#option}}`): each directive refuses the other's key.
fn quotation(key: &str, prefix: &str, sources: &Sources) -> Result<String, String> {
    if !key.starts_with(prefix) {
        let (wanted, article) = if prefix == "O-" {
            ("option", "an")
        } else {
            ("quote", "a")
        };
        return Err(format!(
            "{key} is cited with {{{{#{wanted}}}}}, which takes {article} {prefix} key"
        ));
    }
    let quote = sources
        .quotes
        .get(key)
        .ok_or_else(|| format!("{key} is cited, but no corpus entry defines it"))?;
    let shown = escape_html(&renamed(&quote.excerpt, &sources.config.corpus.renames));
    if prefix == "O-" {
        return Ok(format!(
            "<div class=\"acta-option\">\n\n<p class=\"acta-option-label\">Selected option</p>\n\n{}\n\n<p class=\"acta-attribution\">{}</p>\n\n</div>\n\n",
            shown.trim_end(),
            attribution_text(&quote.class, &quote.confidence, key)
        ));
    }
    let mut out = String::new();
    for line in shown.lines() {
        if line.is_empty() {
            out.push_str(">\n");
        } else {
            out.push_str(&format!("> {line}\n"));
        }
    }
    out.push_str(">\n");
    out.push_str(&attribution(&quote.class, &quote.confidence, key));
    Ok(out)
}

fn derivation(key: &str, sources: &Sources) -> Result<String, String> {
    let statement = sources
        .derived
        .get(key)
        .ok_or_else(|| format!("{key} is cited, but no derived statement defines it"))?;
    Ok(format!(
        "<p class=\"acta-derived\">{}</p>\n\n",
        attribution_text("Derived", &statement.confidence, key)
    ))
}

fn index(which: &str, sources: &Sources, here: &str) -> Result<String, String> {
    Ok(match which {
        "requirements" => listing(&sources.index.requirements, here, "Requirement"),
        "commitments" => listing(&sources.index.commitments, here, "Commitment"),
        "quotes" => listing_of(sources, here, "Q-", "*No decision is quoted yet.*"),
        "options" => listing_of(sources, here, "O-", "*No option is cited yet.*"),
        "derived" => derived_listing(sources, here),
        "chapters" => chapter_listing(sources, here)?,
        other => return Err(format!("{other:?} is not an index Acta keeps")),
    })
}

fn chapter_listing(sources: &Sources, here: &str) -> Result<String, String> {
    let rows = sources
        .index
        .chapters
        .get(here)
        .ok_or_else(|| format!("{here:?} has no chapters under it to list"))?;
    let mut out = String::new();
    for (name, path, opening) in rows {
        let link = format!("[{name}]({})", relative(here, path));
        if opening.is_empty() {
            out.push_str(&format!("- {link}\n"));
        } else {
            out.push_str(&format!("- {link} — {opening}\n"));
        }
    }
    out.push('\n');
    Ok(out)
}

fn listing(rows: &[Row], here: &str, heading: &str) -> String {
    if rows.is_empty() {
        return format!("*No {} is defined yet.*\n\n", heading.to_lowercase());
    }
    let mut out = format!("| {heading} | Statement | Chapter |\n|---|---|---|\n");
    for (id, statement, chapter, path) in rows {
        out.push_str(&format!(
            "| [`{id}`]({}#{id}) | {} | [{chapter}]({}) |\n",
            relative(here, path),
            escape(&unlinked(statement)),
            relative(here, path)
        ));
    }
    out.push('\n');
    out
}

/// A statement's links reduced to their text: a chapter's relative links do
/// not resolve from the index.
pub fn unlinked(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let Some(close) = after.find("](") else { break };
        let Some(end) = after[close + 2..].find(')') else {
            break;
        };
        if after[..close].contains('[') {
            out.push_str(&rest[..=open]);
            rest = after;
            continue;
        }
        out.push_str(&rest[..open]);
        out.push_str(&after[..close]);
        rest = &after[close + 2 + end + 1..];
    }
    out.push_str(rest);
    out
}

fn derived_listing(sources: &Sources, here: &str) -> String {
    let rows: Vec<&Derived> = sources
        .derived
        .values()
        .filter(|d| sources.index.citations.contains_key(&d.key))
        .collect();
    if rows.is_empty() {
        return "*No derived statement is recorded yet.*\n\n".to_string();
    }
    let mut out = String::from("| Key | Confidence | Statement | Cited by |\n|---|---|---|---|\n");
    for statement in rows {
        out.push_str(&format!(
            "| `{}` | {} | {} | {} |\n",
            statement.key,
            statement.confidence,
            shown(statement, &sources.config.corpus.renames),
            cited_by(sources, &statement.key, here)
        ));
    }
    out.push('\n');
    out
}

fn shown(statement: &Derived, renames: &[(String, String)]) -> String {
    if statement.excerpt.is_empty() {
        return escape(&escape_html(&renamed(&statement.statement, renames)));
    }
    format!(
        "{} *Cut where later shown false; the statement as accepted is kept whole in the corpus.*",
        escape(&escape_html(&renamed(&statement.excerpt, renames)))
    )
}

/// Show every superseded name as its replacement, in brackets, where it stands
/// as a word of its own.
pub fn renamed(text: &str, renames: &[(String, String)]) -> String {
    let mut out = text.to_string();
    for (old, new) in renames {
        let mut result = String::with_capacity(out.len());
        let mut last = 0;
        for (at, _) in out.match_indices(old.as_str()) {
            if at < last {
                continue;
            }
            let before = out[..at].chars().next_back();
            let after = out[at + old.len()..].chars().next();
            if before.is_some_and(char::is_alphanumeric) || after.is_some_and(char::is_alphanumeric)
            {
                continue;
            }
            result.push_str(&out[last..at]);
            result.push('[');
            result.push_str(new);
            result.push(']');
            last = at + old.len();
        }
        result.push_str(&out[last..]);
        out = result;
    }
    out
}

fn listing_of(sources: &Sources, here: &str, prefix: &str, empty: &str) -> String {
    let rows: Vec<&Quotation> = sources
        .quotes
        .values()
        .filter(|q| q.key.starts_with(prefix) && sources.index.citations.contains_key(&q.key))
        .collect();
    if rows.is_empty() {
        return format!("{empty}\n\n");
    }
    let mut out = String::from("| Key | Confidence | Cited by |\n|---|---|---|\n");
    for quote in rows {
        out.push_str(&format!(
            "| `{}` | {} | {} |\n",
            quote.key,
            quote.confidence,
            cited_by(sources, &quote.key, here)
        ));
    }
    out.push('\n');
    out
}

fn cited_by(sources: &Sources, key: &str, here: &str) -> String {
    let Some(places) = sources.index.citations.get(key) else {
        return String::new();
    };
    let mut seen: Vec<String> = Vec::new();
    for (chapter, path) in places {
        let link = format!("[{chapter}]({})", relative(here, path));
        if !seen.contains(&link) {
            seen.push(link);
        }
    }
    seen.join(", ")
}

/// Every reference to another book's definition becomes a link to it, except
/// inside code and inside quotations, which show what was recorded.
fn link_across(content: &str, sources: &Sources, here: &str) -> String {
    let across = &sources.across;
    if across.elsewhere.is_empty() {
        return content.to_string();
    }
    let up = relative(here, "");
    let mut out = String::with_capacity(content.len());
    let mut fence: Option<String> = None;
    for line in content.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if let Some(open) = &fence {
            if trimmed.starts_with(open.as_str()) {
                fence = None;
            }
            out.push_str(line);
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = Some(
                trimmed
                    .chars()
                    .take_while(|c| *c == '`' || *c == '~')
                    .collect(),
            );
            out.push_str(line);
            continue;
        }
        if trimmed.starts_with('>') {
            out.push_str(line);
            continue;
        }
        let mut last = 0;
        for hit in ids::hits(line, &across.patterns) {
            if hit.is_placeholder() || across.own.contains(&hit.hex) {
                continue;
            }
            let Some((book, chapter, id)) = across.elsewhere.get(&hit.hex) else {
                continue;
            };
            let before = &line[..hit.start];
            let in_code = before.matches('`').count() % 2 == 1;
            let in_link = before.ends_with('[') || line[hit.end..].starts_with("](");
            if in_code || in_link {
                continue;
            }
            out.push_str(&line[last..hit.start]);
            out.push_str(&format!(
                "[{}]({up}../{book}/{chapter}#{id})",
                &line[hit.start..hit.end]
            ));
            last = hit.end;
        }
        out.push_str(&line[last..]);
    }
    out
}

fn relative(here: &str, there: &str) -> String {
    let depth = here.split('/').count().saturating_sub(1);
    format!("{}{there}", "../".repeat(depth))
}

fn attribution(class: &str, confidence: &str, key: &str) -> String {
    format!("> {}\n\n", attribution_text(class, confidence, key))
}

fn attribution_text(class: &str, confidence: &str, key: &str) -> String {
    format!("— {class} · {confidence} · {key}")
}

/// Escape angle brackets and ampersands outside code spans, so verbatim text
/// renders as written.
pub fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '`' {
            let fence = chars[i..].iter().take_while(|c| **c == '`').count();
            let mut j = i + fence;
            let close = loop {
                if j >= chars.len() {
                    break None;
                }
                if chars[j] == '`' {
                    let run = chars[j..].iter().take_while(|c| **c == '`').count();
                    if run == fence {
                        break Some(j);
                    }
                    j += run;
                    continue;
                }
                j += 1;
            };
            if let Some(close) = close {
                out.extend(&chars[i..close + fence]);
                i = close + fence;
                continue;
            }
        }
        match chars[i] {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
        i += 1;
    }
    out
}

fn escape(cell: &str) -> String {
    cell.replace('|', "\\|").replace('\n', " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_spans_stay_literal() {
        assert_eq!(
            escape_html("a <b> `policy.<subject>` c & d"),
            "a &lt;b&gt; `policy.<subject>` c &amp; d"
        );
        assert_eq!(escape_html("unclosed `<x>"), "unclosed `&lt;x&gt;");
    }

    #[test]
    fn openings() {
        let content = "<!-- SPDX\n  -->\n\n# Title\n\nFirst sentence. Second.\n";
        assert_eq!(opening(content), "First sentence.");
    }

    #[test]
    fn escaped_directives_stay_literal() {
        let config = Config::parse("", "acta.kdl").unwrap();
        let sources = Sources {
            config: &config,
            patterns: Patterns::default(),
            quotes: BTreeMap::new(),
            derived: BTreeMap::new(),
            index: Index::default(),
            across: Across::default(),
        };
        assert_eq!(
            expand("a `\\{{#quote Q-000000}}` b", &sources, "x.md").unwrap(),
            "a `{{#quote Q-000000}}` b"
        );
        assert!(expand("{{#quote Q-000000}}", &sources, "x.md").is_err());
        let wrong = expand("{{#option Q-000000}}", &sources, "x.md").unwrap_err();
        assert!(wrong.contains("takes an O- key"));
        let wrong = expand("{{#quote O-000000}}", &sources, "x.md").unwrap_err();
        assert!(wrong.contains("takes a Q- key"));
        assert_eq!(
            crate::book::named("\\{{#quote Q-1}} {{#quote Q-2}}", "{{#quote "),
            vec!["Q-2"]
        );
    }

    #[test]
    fn superseded_names_show_in_brackets() {
        let renames = vec![
            ("C4".to_string(), "Acta".to_string()),
            ("c4".to_string(), "acta".to_string()),
        ];
        assert_eq!(
            renamed(
                "make C4 now; `c4 check`, mdbook-c4 and c4.kdl, not C42 or abc4",
                &renames
            ),
            "make [Acta] now; `[acta] check`, mdbook-[acta] and [acta].kdl, not C42 or abc4"
        );
    }

    #[test]
    fn index_statements_drop_links() {
        assert_eq!(
            unlinked("see [Device selection](device-selection.md) and [x](a.md#b), [not a link]"),
            "see Device selection and x, [not a link]"
        );
    }

    #[test]
    fn relative_links() {
        assert_eq!(
            relative("reference/index.md", "method/a.md"),
            "../method/a.md"
        );
        assert_eq!(relative("index.md", "method/a.md"), "method/a.md");
    }

    #[test]
    fn references_into_other_books_link_there() {
        let config = Config::parse("", "acta.kdl").unwrap();
        let mut across = Across {
            patterns: Patterns {
                requirements: vec!["RK".into(), "N".into()],
                commitments: vec!["C".into()],
            },
            ..Across::default()
        };
        across.own.insert("000001".into());
        across.elsewhere.insert(
            "abcdef".into(),
            (
                "age".into(),
                "format/a.html".into(),
                "RK-format-abcdef".into(),
            ),
        );
        let sources = Sources {
            config: &config,
            patterns: Patterns::default(),
            quotes: BTreeMap::new(),
            derived: BTreeMap::new(),
            index: Index::default(),
            across,
        };
        let text = "See RK-format-abcdef and N-model-000001.\n\
                    `RK-format-abcdef` stays.\n> RK-format-abcdef is quoted.\n\
                    ```\nRK-format-abcdef\n```\n";
        assert_eq!(
            link_across(text, &sources, "model/x.md"),
            "See [RK-format-abcdef](../../age/format/a.html#RK-format-abcdef) and N-model-000001.\n\
             `RK-format-abcdef` stays.\n> RK-format-abcdef is quoted.\n\
             ```\nRK-format-abcdef\n```\n"
        );
    }
}
