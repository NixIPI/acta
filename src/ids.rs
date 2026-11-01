/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! Requirement and commitment identifiers.
//!
//! A requirement is `<P>-<area>-<hex>`, a commitment `<P>-<hex>`, with prefixes
//! from `acta.kdl`. The six lowercase hex digits are the identity, drawn from
//! one pool shared with every corpus key. A definition is a bold identifier at
//! the start of a line; every other occurrence is a reference.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::{Path, PathBuf};

use crate::config::{Config, Repository};

pub const PLACEHOLDER: &str = "??????";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Requirement,
    Commitment,
}

#[derive(Debug, Clone)]
pub struct Found {
    pub id: String,
    pub hex: String,
    pub area: Option<String>,
    pub kind: Kind,
    pub file: PathBuf,
    pub line: usize,
    pub definition: bool,
    pub provenance: Provenance,
}

/// What stands above a definition in its section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    None,
    Pending,
    Cited,
}

#[derive(Debug, Clone)]
pub struct Placeholder {
    pub text: String,
    pub file: PathBuf,
    pub line: usize,
}

#[derive(Debug, Default)]
pub struct Scan {
    pub found: Vec<Found>,
    pub placeholders: Vec<Placeholder>,
}

impl Scan {
    pub fn definitions(&self) -> impl Iterator<Item = &Found> {
        self.found.iter().filter(|f| f.definition)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Patterns {
    pub requirements: Vec<String>,
    pub commitments: Vec<String>,
}

impl Patterns {
    /// One book's prefixes.
    pub fn of(config: &Config) -> Patterns {
        Patterns {
            requirements: config.ids.requirement.iter().cloned().collect(),
            commitments: config.ids.commitment.iter().cloned().collect(),
        }
    }

    /// Every book's prefixes, so a reference into another book is seen.
    pub fn all(repository: &Repository) -> Patterns {
        let mut patterns = Patterns::default();
        for book in &repository.books {
            for (prefix, list) in [
                (&book.ids.requirement, &mut patterns.requirements),
                (&book.ids.commitment, &mut patterns.commitments),
            ] {
                if let Some(prefix) = prefix
                    && !list.contains(prefix)
                {
                    list.push(prefix.clone());
                }
            }
        }
        patterns
    }

    pub fn is_empty(&self) -> bool {
        self.requirements.is_empty() && self.commitments.is_empty()
    }

    /// A JavaScript-compatible regular expression matching one whole identifier.
    pub fn regex(&self) -> Option<String> {
        let mut alternatives = Vec::new();
        for p in &self.requirements {
            alternatives.push(format!("{p}-[a-z0-9]+-[0-9a-f]{{6}}"));
        }
        for p in &self.commitments {
            alternatives.push(format!("{p}-[0-9a-f]{{6}}"));
        }
        if alternatives.is_empty() {
            None
        } else {
            Some(format!("^({})$", alternatives.join("|")))
        }
    }
}

/// One identifier or placeholder in a line: byte range, kind, area, hex.
#[derive(Debug, PartialEq)]
pub struct Hit {
    pub start: usize,
    pub end: usize,
    pub kind: Kind,
    pub area: Option<String>,
    pub hex: String,
}

impl Hit {
    pub fn is_placeholder(&self) -> bool {
        self.hex == PLACEHOLDER
    }
}

pub fn hits(line: &str, patterns: &Patterns) -> Vec<Hit> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let boundary = i == 0 || !word(bytes[i - 1]);
        if boundary
            && bytes[i].is_ascii_uppercase()
            && let Some(hit) = hit_at(line, i, patterns)
        {
            i = hit.end;
            out.push(hit);
            continue;
        }
        i += 1;
    }
    out
}

fn word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_'
}

fn hit_at(line: &str, at: usize, patterns: &Patterns) -> Option<Hit> {
    let rest = &line[at..];
    for prefix in &patterns.requirements {
        if let Some(after) = rest.strip_prefix(prefix.as_str())
            && let Some(after) = after.strip_prefix('-')
        {
            let area: String = after
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                .collect();
            if !area.is_empty()
                && let Some(tail) = after[area.len()..].strip_prefix('-')
                && let Some(hex) = six(tail)
            {
                let end = at + prefix.len() + 1 + area.len() + 1 + 6;
                return Some(Hit {
                    start: at,
                    end,
                    kind: Kind::Requirement,
                    area: Some(area),
                    hex,
                });
            }
        }
    }
    for prefix in &patterns.commitments {
        if let Some(after) = rest.strip_prefix(prefix.as_str())
            && let Some(tail) = after.strip_prefix('-')
            && let Some(hex) = six(tail)
        {
            return Some(Hit {
                start: at,
                end: at + prefix.len() + 1 + 6,
                kind: Kind::Commitment,
                area: None,
                hex,
            });
        }
    }
    None
}

/// Six lowercase hex digits or the placeholder, not followed by a word character.
fn six(text: &str) -> Option<String> {
    let head = text.get(..6)?;
    let ok = head == PLACEHOLDER
        || head
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let next = text.as_bytes().get(6).copied();
    if ok && !next.is_some_and(word) {
        Some(head.to_string())
    } else {
        None
    }
}

pub fn markdown(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let listing = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for item in listing {
        let path = item.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.is_dir() {
            files.extend(markdown(&path)?);
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// One book's identifiers, seen through `patterns`: every book's prefixes, so
/// that references into other books are found too.
pub fn scan(config: &Config, patterns: &Patterns) -> Result<Scan, String> {
    let mut scan = Scan::default();
    let src = config.src();
    if patterns.is_empty() {
        return Ok(scan);
    }
    for file in markdown(&src)? {
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let shown = file
            .strip_prefix(&config.root)
            .unwrap_or(&file)
            .to_path_buf();
        scan_text(&text, &shown, patterns, &mut scan);
    }
    Ok(scan)
}

pub fn scan_text(text: &str, file: &Path, patterns: &Patterns, scan: &mut Scan) {
    let mut fence: Option<String> = None;
    let mut provenance = Provenance::None;
    for (n, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        let offset = line.len() - trimmed.len();
        if let Some(open) = &fence {
            if trimmed.starts_with(open.as_str()) {
                fence = None;
            }
        } else if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let marker: String = trimmed
                .chars()
                .take_while(|c| *c == '`' || *c == '~')
                .collect();
            fence = Some(marker);
        } else if line.starts_with('#') {
            provenance = Provenance::None;
        } else if cites(line) {
            provenance = Provenance::Cited;
        } else if line.contains("<!--") && line.contains("provenance pending") {
            provenance = Provenance::Pending;
        }
        for hit in hits(line, patterns) {
            let id = line[hit.start..hit.end].to_string();
            if hit.is_placeholder() {
                scan.placeholders.push(Placeholder {
                    text: id,
                    file: file.to_path_buf(),
                    line: n + 1,
                });
                continue;
            }
            let definition = fence.is_none()
                && hit.start == offset + 2
                && trimmed.starts_with("**")
                && line[hit.end..].starts_with("**");
            scan.found.push(Found {
                id,
                hex: hit.hex,
                area: hit.area,
                kind: hit.kind,
                file: file.to_path_buf(),
                line: n + 1,
                definition,
                provenance,
            });
        }
    }
}

/// An unescaped `{{#quote}}`, `{{#derived}}` or `{{#data}}` directive.
fn cites(line: &str) -> bool {
    ["{{#quote ", "{{#option ", "{{#derived ", "{{#data "]
        .iter()
        .any(|open| {
            line.match_indices(open)
                .any(|(at, _)| !line[..at].ends_with('\\'))
        })
}

/// Every definition with the statement that follows it, for the indexes.
pub fn definitions(content: &str, patterns: &Patterns, kind: Kind) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let lines: Vec<&str> = content.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let Some(rest) = trimmed.strip_prefix("**") else {
            continue;
        };
        let Some(hit) = hits(rest, patterns).into_iter().next() else {
            continue;
        };
        if hit.start != 0 || hit.kind != kind || hit.is_placeholder() {
            continue;
        }
        let Some(after) = rest[hit.end..].strip_prefix("**") else {
            continue;
        };
        let mut statement = after
            .trim_start()
            .trim_start_matches(['—', '-', ':'])
            .trim()
            .to_string();
        for continued in lines.iter().skip(at + 1) {
            if continued.trim().is_empty() {
                break;
            }
            statement.push(' ');
            statement.push_str(continued.trim());
        }
        out.push((rest[..hit.end].to_string(), statement));
    }
    out
}

/// Retired identifiers, as `(identifier, hex)`.
pub fn retired(config: &Config) -> Result<Vec<(String, String)>, String> {
    let Some(path) = config.retired() else {
        return Ok(Vec::new());
    };
    if !path.exists() {
        return Ok(Vec::new());
    }
    let table = crate::data::load(&path)?;
    let mut out = Vec::new();
    for row in table.rows {
        let Some(identifier) = row.get("identifier").and_then(|c| c.first_string()) else {
            return Err(format!("{}: an entry has no identifier", path.display()));
        };
        let id = identifier.trim_matches('`');
        let hex = id.rsplit('-').next().unwrap_or_default();
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!(
                "{}: {identifier:?} is not an identifier",
                path.display()
            ));
        }
        out.push((id.to_string(), hex.to_string()));
    }
    Ok(out)
}

pub fn hex_of(key: &str) -> String {
    key.rsplit('-').next().unwrap_or_default().to_string()
}

/// Every hex already spoken for: identifiers in every book, corpus keys, and
/// every book's retired identifiers.
pub fn spent(repository: &Repository) -> Result<BTreeSet<String>, String> {
    let patterns = Patterns::all(repository);
    let mut taken: BTreeSet<String> = BTreeSet::new();
    for book in &repository.books {
        taken.extend(scan(book, &patterns)?.found.into_iter().map(|f| f.hex));
        for (_, hex) in retired(book)? {
            taken.insert(hex);
        }
    }
    for file in crate::corpus::load_all(&repository.shared().corpus_dir())?.values() {
        for entry in &file.entries {
            for quote in &entry.quotes {
                taken.insert(hex_of(&quote.key));
            }
        }
        for derived in &file.derived {
            taken.insert(hex_of(&derived.key));
        }
    }
    Ok(taken)
}

pub fn fresh(taken: &mut BTreeSet<String>) -> Result<String, String> {
    let mut random =
        std::fs::File::open("/dev/urandom").map_err(|e| format!("/dev/urandom: {e}"))?;
    for _ in 0..10_000 {
        let mut bytes = [0u8; 3];
        random
            .read_exact(&mut bytes)
            .map_err(|e| format!("/dev/urandom: {e}"))?;
        let hex = format!("{:02x}{:02x}{:02x}", bytes[0], bytes[1], bytes[2]);
        if taken.insert(hex.clone()) {
            return Ok(hex);
        }
    }
    Err("could not find an unused hex".into())
}

/// Replace every placeholder in every book with a fresh hex.
pub fn allocate(repository: &Repository) -> Result<usize, String> {
    let mut taken = spent(repository)?;
    let mut count = 0;
    for book in &repository.books {
        count += allocate_in(book, &mut taken)?;
    }
    Ok(count)
}

fn allocate_in(config: &Config, taken: &mut BTreeSet<String>) -> Result<usize, String> {
    let patterns = Patterns::of(config);
    let mut count = 0;
    for file in markdown(&config.src())? {
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let mut out = String::with_capacity(text.len());
        let mut changed = false;
        for line in text.split_inclusive('\n') {
            let mut rebuilt = String::new();
            let mut last = 0;
            for hit in hits(line, &patterns) {
                if !hit.is_placeholder() {
                    continue;
                }
                let hex = fresh(taken)?;
                rebuilt.push_str(&line[last..hit.end - 6]);
                rebuilt.push_str(&hex);
                last = hit.end;
                count += 1;
                changed = true;
            }
            rebuilt.push_str(&line[last..]);
            out.push_str(&rebuilt);
        }
        if changed {
            std::fs::write(&file, out).map_err(|e| format!("{}: {e}", file.display()))?;
        }
    }
    Ok(count)
}

/// Problems with identifiers across every book, given each book's scan and the
/// hexes the corpus holds.
pub fn check(
    scans: &[(&Config, Scan)],
    corpus_hexes: &BTreeSet<String>,
) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();

    let mut defined: BTreeMap<String, Vec<&Found>> = BTreeMap::new();
    for (config, scan) in scans {
        for p in &scan.placeholders {
            problems.push(format!(
                "{}:{}: unallocated placeholder {} (run `acta allocate`)",
                p.file.display(),
                p.line,
                p.text
            ));
        }
        let own = Patterns::of(config);
        for def in scan.definitions() {
            defined.entry(def.hex.clone()).or_default().push(def);
            if !hits(&def.id, &own)
                .iter()
                .any(|h| h.start == 0 && h.end == def.id.len())
            {
                problems.push(format!(
                    "{}:{}: {} is defined in {}, whose prefixes it does not carry",
                    def.file.display(),
                    def.line,
                    def.id,
                    config.label()
                ));
            }
            if let Some(area) = &def.area
                && !config.ids.areas.is_empty()
                && !config.ids.areas.contains(area)
            {
                problems.push(format!(
                    "{}:{}: unknown area {area:?} in {} (known: {})",
                    def.file.display(),
                    def.line,
                    def.id,
                    config.ids.areas.join(", ")
                ));
            }
        }
    }
    for (hex, defs) in &defined {
        if defs.len() > 1 {
            let places: Vec<String> = defs
                .iter()
                .map(|d| format!("{} ({}:{})", d.id, d.file.display(), d.line))
                .collect();
            problems.push(format!(
                "{hex} is defined more than once: {}",
                places.join(", ")
            ));
        }
        if corpus_hexes.contains(hex) {
            problems.push(format!("{} reuses a hex a corpus key holds", defs[0].id));
        }
    }

    for (_, scan) in scans {
        for found in scan.found.iter().filter(|f| !f.definition) {
            match defined.get(&found.hex) {
                None => problems.push(format!(
                    "{}:{}: {} names nothing any book defines",
                    found.file.display(),
                    found.line,
                    found.id
                )),
                Some(defs) => {
                    let canonical = &defs[0];
                    if canonical.kind != found.kind {
                        problems.push(format!(
                            "{}:{}: {} shares its hex with {}, a different kind of identifier",
                            found.file.display(),
                            found.line,
                            found.id,
                            canonical.id
                        ));
                    } else if canonical.id != found.id {
                        problems.push(format!(
                            "{}:{}: stale label: {} should read {}",
                            found.file.display(),
                            found.line,
                            found.id,
                            canonical.id
                        ));
                    }
                }
            }
        }
    }

    for (config, scan) in scans {
        for (id, hex) in retired(config)? {
            if let Some(defs) = defined.get(&hex) {
                problems.push(format!("{} wears {hex}, retired as {id}", defs[0].id));
            }
            if corpus_hexes.contains(&hex) {
                problems.push(format!("a corpus key wears {hex}, retired as {id}"));
            }
        }
        if config.ids.require_provenance {
            for def in scan.definitions() {
                if def.provenance == Provenance::None {
                    problems.push(format!(
                        "{}:{}: {} has no provenance in its section (cite a quote, a derived statement or a table above it, or mark it provenance pending)",
                        def.file.display(),
                        def.line,
                        def.id
                    ));
                }
            }
        }
    }

    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patterns() -> Patterns {
        Patterns {
            requirements: vec!["C4".into()],
            commitments: vec!["CM".into()],
        }
    }

    #[test]
    fn identifiers_are_found_on_word_boundaries() {
        let p = patterns();
        let found = hits("see C4-ids-0a1b2c and CM-abcdef, not XC4-ids-0a1b2c", &p);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].kind, Kind::Requirement);
        assert_eq!(found[0].area.as_deref(), Some("ids"));
        assert_eq!(found[1].kind, Kind::Commitment);
        assert!(hits("C4-ids-0a1b2c3", &p).is_empty());
        assert!(hits("C4-ids-0A1B2C", &p).is_empty());
        assert!(hits("C4-<area>-<hex>", &p).is_empty());
        assert!(hits("C4-ids-??????", &p)[0].is_placeholder());
    }

    #[test]
    fn similar_prefixes_stay_apart() {
        let p = Patterns {
            requirements: vec!["C4".into()],
            commitments: vec!["C".into()],
        };
        let found = hits("C4-ids-0a1b2c C-abcdef", &p);
        assert_eq!(found[0].kind, Kind::Requirement);
        assert_eq!(found[1].kind, Kind::Commitment);
    }

    #[test]
    fn definitions_and_references() {
        let mut scan = Scan::default();
        let text = "**C4-ids-0a1b2c** — A thing.\n\nSee C4-ids-0a1b2c.\n  **CM-abcdef** — We do.\n";
        scan_text(text, Path::new("x.md"), &patterns(), &mut scan);
        let defs: Vec<&str> = scan.definitions().map(|f| f.id.as_str()).collect();
        assert_eq!(defs, vec!["C4-ids-0a1b2c", "CM-abcdef"]);
        assert_eq!(scan.found.len(), 3);
    }

    #[test]
    fn statements_run_to_the_blank_line() {
        let text = "**C4-ids-0a1b2c** — One\ntwo.\n\nthree";
        let defs = definitions(text, &patterns(), Kind::Requirement);
        assert_eq!(defs, vec![("C4-ids-0a1b2c".into(), "One two.".into())]);
    }

    #[test]
    fn provenance_is_tracked_per_section() {
        let mut scan = Scan::default();
        let text = "\
## One

{{#quote Q-0a1b2c}}

**C4-ids-000001** — Cited.

## Two

<!-- provenance pending: later -->

**C4-ids-000002** — Pending.

## Three

`\\{{#quote Q-0a1b2c}}` is only shown.

**C4-ids-000003** — Bare.

```md
# not a heading
```

**C4-ids-000004** — Still bare.
";
        scan_text(text, Path::new("x.md"), &patterns(), &mut scan);
        let marks: Vec<Provenance> = scan.definitions().map(|f| f.provenance).collect();
        assert_eq!(
            marks,
            vec![
                Provenance::Cited,
                Provenance::Pending,
                Provenance::None,
                Provenance::None
            ]
        );
    }

    #[test]
    fn javascript_pattern() {
        assert_eq!(
            patterns().regex().unwrap(),
            "^(C4-[a-z0-9]+-[0-9a-f]{6}|CM-[0-9a-f]{6})$"
        );
    }
}
