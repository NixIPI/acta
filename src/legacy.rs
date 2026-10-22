/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! The TOML corpus and data files Nihil's tools wrote, read only so
//! `acta migrate` can convert them to KDL.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::corpus::{self, Corpus};
use crate::data::{self, Cell, DataFile, Value};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TomlCorpus {
    #[serde(default, rename = "entry")]
    entries: Vec<TomlEntry>,
    #[serde(default, rename = "derived")]
    derived: Vec<TomlDerived>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TomlEntry {
    time: toml::value::Datetime,
    #[serde(default)]
    question: String,
    #[serde(default)]
    chosen: Vec<String>,
    #[serde(default)]
    text: String,
    #[serde(default, rename = "option")]
    options: Vec<TomlOption>,
    #[serde(default, rename = "fix")]
    fixes: Vec<TomlFix>,
    #[serde(default, rename = "quote")]
    quotes: Vec<TomlQuote>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TomlOption {
    label: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    preview: String,
    #[serde(default)]
    recommended: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TomlFix {
    from: String,
    to: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TomlQuote {
    key: String,
    class: String,
    confidence: String,
    excerpt: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TomlDerived {
    key: String,
    confidence: String,
    statement: String,
    time: toml::value::Datetime,
    #[serde(default)]
    question: String,
    #[serde(default)]
    chose: String,
    #[serde(default)]
    excerpt: String,
}

pub enum Converted {
    Corpus(Corpus),
    Data(DataFile),
}

pub fn read(path: &Path) -> Result<Converted, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let value: toml::Value =
        toml::from_str(&raw).map_err(|e| format!("{}: cannot parse: {e}", path.display()))?;
    if value.get("columns").is_some() {
        return data_file(&value)
            .map(Converted::Data)
            .map_err(|e| format!("{}: {e}", path.display()));
    }
    let old: TomlCorpus = toml::from_str(&raw)
        .map_err(|e| format!("{}: not a corpus or data file: {e}", path.display()))?;
    Ok(Converted::Corpus(Corpus {
        entries: old
            .entries
            .into_iter()
            .map(|e| corpus::Entry {
                time: e.time.to_string(),
                question: e.question,
                chosen: e.chosen,
                text: e.text,
                options: e
                    .options
                    .into_iter()
                    .map(|o| corpus::Opt {
                        label: o.label,
                        description: o.description,
                        preview: o.preview,
                        recommended: o.recommended,
                    })
                    .collect(),
                fixes: e
                    .fixes
                    .into_iter()
                    .map(|f| corpus::Fix {
                        from: f.from,
                        to: f.to,
                    })
                    .collect(),
                quotes: e
                    .quotes
                    .into_iter()
                    .map(|q| corpus::Quotation {
                        key: q.key,
                        class: q.class,
                        confidence: q.confidence,
                        excerpt: q.excerpt,
                    })
                    .collect(),
            })
            .collect(),
        derived: old
            .derived
            .into_iter()
            .map(|d| corpus::Derived {
                key: d.key,
                confidence: d.confidence,
                statement: d.statement,
                time: d.time.to_string(),
                question: d.question,
                chose: d.chose,
                excerpt: d.excerpt,
            })
            .collect(),
    }))
}

fn data_file(value: &toml::Value) -> Result<DataFile, String> {
    let known = [
        "title",
        "description",
        "provenance",
        "columns",
        "headers",
        "entry",
    ];
    if let Some(table) = value.as_table()
        && let Some(extra) = table.keys().find(|k| !known.contains(&k.as_str()))
    {
        return Err(format!("{extra:?} has no place in a data file"));
    }
    let text = |key: &str| {
        value
            .get(key)
            .and_then(toml::Value::as_str)
            .map(str::to_string)
    };
    let list = |key: &str| -> Result<Option<Vec<String>>, String> {
        match value.get(key) {
            None => Ok(None),
            Some(toml::Value::Array(items)) => items
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_string)
                        .ok_or(format!("{key}: not strings"))
                })
                .collect::<Result<Vec<_>, _>>()
                .map(Some),
            Some(_) => Err(format!("{key}: not a list")),
        }
    };
    let provenance = match value.get("provenance") {
        None => None,
        Some(p) => {
            let known = ["key"];
            if let Some(table) = p.as_table()
                && let Some(extra) = table.keys().find(|k| !known.contains(&k.as_str()))
            {
                return Err(format!(
                    "[provenance] carries {extra:?}; only a key converts"
                ));
            }
            Some(
                p.get("key")
                    .and_then(toml::Value::as_str)
                    .ok_or("[provenance] has no key")?
                    .to_string(),
            )
        }
    };
    let mut rows = Vec::new();
    for entry in value
        .get("entry")
        .and_then(toml::Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let Some(table) = entry.as_table() else {
            return Err("an entry is not a table".into());
        };
        let mut row = BTreeMap::new();
        for (key, cell) in table {
            let cell = match cell {
                toml::Value::Array(items) => {
                    Cell::List(items.iter().map(typed).collect::<Result<_, _>>()?)
                }
                other => Cell::One(typed(other)?),
            };
            row.insert(key.clone(), cell);
        }
        rows.push(row);
    }
    Ok(DataFile {
        title: text("title"),
        description: text("description"),
        provenance,
        columns: list("columns")?.ok_or("no columns")?,
        headers: list("headers")?,
        rows,
    })
}

fn typed(value: &toml::Value) -> Result<Value, String> {
    Ok(match value {
        toml::Value::String(s) => Value::String(s.clone()),
        toml::Value::Integer(i) => Value::Integer(i128::from(*i)),
        toml::Value::Float(f) => Value::Float(*f),
        toml::Value::Boolean(b) => Value::Bool(*b),
        toml::Value::Datetime(d) => Value::String(d.to_string()),
        toml::Value::Array(_) | toml::Value::Table(_) => {
            return Err("a cell nests a list or a table, which a data file cannot hold".into());
        }
    })
}

/// Convert the leading `#` comment block to KDL: an SPDX header becomes a
/// block comment, other lines line comments.
pub fn header(raw: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    for line in raw.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            lines.push(line);
        } else {
            break;
        }
    }
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim_start_matches('#').trim_start();
        if line.starts_with("SPDX-License-Identifier") {
            out.push_str(&format!("/* {line}\n"));
            i += 1;
            while i < lines.len()
                && lines[i]
                    .trim_start_matches('#')
                    .trim_start()
                    .starts_with("Copyright")
            {
                out.push_str(&format!(
                    " * {}\n",
                    lines[i].trim_start_matches('#').trim_start()
                ));
                i += 1;
            }
            out.push_str(" */\n");
            continue;
        }
        if lines[i].trim().is_empty() {
            out.push('\n');
        } else {
            out.push_str(&format!("// {line}\n"));
        }
        i += 1;
    }
    out
}

/// Write the KDL form beside the TOML file and prove it holds the same records.
pub fn migrate(path: &Path) -> Result<std::path::PathBuf, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let target = path.with_extension("kdl");
    if target.exists() {
        return Err(format!("{} already exists", target.display()));
    }
    let lead = corpus::header_block(&header(&raw));
    let rendered = match read(path)? {
        Converted::Corpus(old) => {
            let text = format!("{lead}{}", corpus::render(&old));
            if corpus::parse(&text, &target.display().to_string())? != old {
                return Err(format!(
                    "{}: the KDL form does not hold the same records",
                    path.display()
                ));
            }
            text
        }
        Converted::Data(old) => {
            let text = format!("{lead}\n{}", data::render(&old));
            if data::parse(&text, &target.display().to_string())? != old {
                return Err(format!(
                    "{}: the KDL form does not hold the same table",
                    path.display()
                ));
            }
            text
        }
    };
    std::fs::write(&target, rendered).map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spdx_headers_become_block_comments() {
        let raw = "# SPDX-License-Identifier: MIT\n# Copyright (C) 2026 Jaxxen\n\n# A note.\n\n[[entry]]\n";
        assert_eq!(
            header(raw),
            "/* SPDX-License-Identifier: MIT\n * Copyright (C) 2026 Jaxxen\n */\n\n// A note.\n\n"
        );
    }
}
