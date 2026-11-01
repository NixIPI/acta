/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! `requirements.json`: a book's requirements, for an implementation's CI to
//! gate on.

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::config::Config;
use crate::ids::{self, Kind, Patterns};
use crate::render::unlinked;

pub const FILE: &str = "requirements.json";

pub fn path(config: &Config) -> PathBuf {
    config.book_dir().join(FILE)
}

/// The list as it stands, or nothing for a book without requirements.
pub fn render(config: &Config) -> Result<Option<String>, String> {
    if config.ids.requirement.is_none() {
        return Ok(None);
    }
    let patterns = Patterns::of(config);
    let src = config.src();
    let mut rows = Vec::new();
    for file in ids::markdown(&src)? {
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let chapter = file
            .strip_prefix(&src)
            .unwrap_or(&file)
            .display()
            .to_string();
        for (id, statement) in ids::definitions(&text, &patterns, Kind::Requirement) {
            rows.push(json!({
                "id": id,
                "statement": unlinked(&statement),
                "chapter": chapter,
                "check": Value::Null,
            }));
        }
    }
    let list = json!({ "book": config.name, "requirements": rows });
    let text = serde_json::to_string_pretty(&list).map_err(|e| format!("{FILE}: {e}"))?;
    Ok(Some(format!("{text}\n")))
}

/// Write the list where it differs, returning the path written.
pub fn write(config: &Config) -> Result<Option<PathBuf>, String> {
    let Some(text) = render(config)? else {
        return Ok(None);
    };
    let path = path(config);
    if std::fs::read_to_string(&path).ok().as_deref() == Some(text.as_str()) {
        return Ok(None);
    }
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Some(path))
}

pub fn check(config: &Config) -> Result<Vec<String>, String> {
    let Some(expected) = render(config)? else {
        return Ok(Vec::new());
    };
    let path = path(config);
    let shown = path
        .strip_prefix(&config.root)
        .unwrap_or(&path)
        .display()
        .to_string();
    Ok(match std::fs::read_to_string(&path) {
        Ok(existing) if existing == expected => Vec::new(),
        Ok(_) => vec![format!(
            "{shown} differs from the book's requirements (run `acta export`)"
        )],
        Err(_) => vec![format!("{shown} is missing (run `acta export`)")],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_book_without_requirements_has_no_list() {
        let config = Config::parse("", "acta.kdl").unwrap();
        assert!(render(&config).unwrap().is_none());
    }
}
