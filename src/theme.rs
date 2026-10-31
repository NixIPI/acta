/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! `acta.js` and `acta.css`, rendered from `acta.kdl` into the book's theme
//! directory. A book carries the rendered files so plain `mdbook serve` works;
//! `acta check` fails when they drift.

use crate::config::Config;
use crate::ids::Patterns;

const JS: &str = include_str!("theme/acta.js");
const CSS: &str = include_str!("theme/acta.css");

pub const FILES: [&str; 2] = ["acta.js", "acta.css"];

fn literal(value: Option<String>) -> String {
    match value {
        Some(value) => serde_json::Value::String(value).to_string(),
        None => "null".to_string(),
    }
}

/// The two theme files for one book: its prefixes and footer filled in, opened
/// with the book's own `theme` → `header` in place of the sources' notice.
pub fn render(config: &Config) -> [(&'static str, String); 2] {
    let js = body(JS)
        .replace("\"@ID_PATTERN@\"", &literal(Patterns::of(config).regex()))
        .replace("\"@FOOTER@\"", &literal(config.theme.footer.clone()));
    let header = &config.theme.header;
    [
        (FILES[0], opened(header, &js)),
        (FILES[1], opened(header, body(CSS))),
    ]
}

/// A source with its leading notice and the blank line after it removed.
fn body(source: &str) -> &str {
    let Some(end) = source.find("*/\n") else {
        return source;
    };
    let rest = &source[end + 3..];
    rest.strip_prefix('\n').unwrap_or(rest)
}

fn opened(header: &str, body: &str) -> String {
    let header = header.trim_end();
    if header.is_empty() {
        body.to_string()
    } else {
        format!("{header}\n\n{body}")
    }
}

pub fn write(config: &Config) -> Result<Vec<String>, String> {
    let Some(dir) = config.theme_dir() else {
        return Err("acta.kdl sets no theme dir to write into".into());
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut written = Vec::new();
    for (name, content) in render(config) {
        let path = dir.join(name);
        if std::fs::read_to_string(&path).ok().as_deref() != Some(content.as_str()) {
            std::fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display()))?;
            written.push(path.display().to_string());
        }
    }
    Ok(written)
}

pub fn check(config: &Config) -> Result<Vec<String>, String> {
    let Some(dir) = config.theme_dir() else {
        return Ok(Vec::new());
    };
    let mut problems = Vec::new();
    for (name, content) in render(config) {
        let path = dir.join(name);
        let shown = path
            .strip_prefix(&config.root)
            .unwrap_or(&path)
            .display()
            .to_string();
        match std::fs::read_to_string(&path) {
            Ok(existing) if existing == content => {}
            Ok(_) => problems.push(format!(
                "{shown} differs from what acta.kdl renders (run `acta theme`)"
            )),
            Err(_) => problems.push(format!("{shown} is missing (run `acta theme`)")),
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_filled() {
        let config = Config::parse(
            "ids { requirement C4; }\ntheme { footer \"AI—\\\"checked\\\"\"; }",
            "acta.kdl",
        )
        .unwrap();
        let [(_, js), _] = render(&config);
        assert!(!js.contains("@ID_PATTERN@"));
        assert!(js.contains(r#"var ID_SOURCE = "^(C4-[a-z0-9]+-[0-9a-f]{6})$";"#));
        assert!(js.contains(r#"var FOOTER = "AI—\"checked\"";"#));
    }

    #[test]
    fn absent_settings_render_null() {
        let config = Config::parse("", "acta.kdl").unwrap();
        let [(_, js), _] = render(&config);
        assert!(js.contains("var ID_SOURCE = null;"));
        assert!(js.contains("var FOOTER = null;"));
    }

    #[test]
    fn the_book_chooses_the_header() {
        let config = Config::parse("", "acta.kdl").unwrap();
        let [(_, js), (_, css)] = render(&config);
        assert!(!js.contains("SPDX"));
        assert!(!css.contains("SPDX"));
        assert!(js.starts_with("/* Rendered into a book"));
        let config = Config::parse("theme { header \"/* H */\"; }", "acta.kdl").unwrap();
        let [(_, js), (_, css)] = render(&config);
        assert!(js.starts_with("/* H */\n\n/* Rendered into a book"));
        assert!(css.starts_with("/* H */\n\n/* Rendered into a book"));
    }
}
