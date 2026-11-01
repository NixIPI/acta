/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! `acta check`: everything provable from the repository alone, so CI can run it
//! without any archive.

use std::collections::{BTreeMap, BTreeSet};

use crate::book;
use crate::config::{self, Config, Repository};
use crate::corpus::{self, CLASSES, CONFIDENCES, Entry, Quotation};
use crate::data;
use crate::ids;
use crate::matching;
use crate::theme;

pub struct Report {
    pub lines: Vec<String>,
}

pub fn run(repository: &Repository) -> Result<Report, String> {
    let config = repository.shared();
    let files = corpus::load_all(&config.corpus_dir())?;
    let patterns = ids::Patterns::all(repository);
    let mut confirmed_only = Vec::new();
    let mut scan = book::Scan::default();
    let mut id_scans = Vec::new();
    for book_config in &repository.books {
        let found = book::scan(book_config)?;
        if book_config.ids.require_confirmed {
            let cites: Vec<(String, std::path::PathBuf)> = found
                .derived
                .iter()
                .map(|c| (c.key.clone(), c.file.clone()))
                .collect();
            confirmed_only.push((book_config.label().to_string(), cites));
        }
        scan.citations.extend(found.citations);
        scan.derived.extend(found.derived);
        scan.hand_written.extend(found.hand_written);
        scan.misdirected.extend(found.misdirected);
        id_scans.push((book_config, ids::scan(book_config, &patterns)?));
    }
    let mut problems: Vec<String> = Vec::new();

    let mut quotations: BTreeMap<String, &str> = BTreeMap::new();
    let mut derivations: BTreeMap<String, &str> = BTreeMap::new();
    let mut corpus_hexes: BTreeSet<String> = BTreeSet::new();

    for (name, file) in &files {
        for entry in &file.entries {
            for option in &entry.options {
                if option.description.starts_with("(Recommended) ")
                    || option.label.ends_with(" (Recommended)")
                {
                    problems.push(format!(
                        "{name}: option {:?} still carries the recommendation tag in its text",
                        option.label
                    ));
                }
            }
            for fix in &entry.fixes {
                if !matching::fix_applies(entry, fix) {
                    problems.push(format!(
                        "{name}: fix {:?} matches nothing in its entry",
                        fix.from
                    ));
                }
            }
            for quote in &entry.quotes {
                let prefix = if quote.class == "Selected" {
                    config::OPTION
                } else {
                    config::QUOTE
                };
                if !well_formed(&quote.key, prefix) {
                    problems.push(format!(
                        "{name}: {:?} is not a {prefix}- key; a {} carries {prefix}-",
                        quote.key,
                        if prefix == config::OPTION {
                            "selected option"
                        } else {
                            "quotation"
                        }
                    ));
                }
                if !corpus_hexes.insert(ids::hex_of(&quote.key)) {
                    problems.push(format!("{name}: {} reuses a hex", quote.key));
                }
                if quotations.insert(quote.key.clone(), name).is_some() {
                    problems.push(format!("{name}: {} is defined twice", quote.key));
                }
                if let Err(problem) = quotation(entry, quote, config.quotes.tight_em_dash) {
                    problems.push(format!("{name}: {}: {problem}", quote.key));
                }
            }
        }
        for derived in &file.derived {
            if !well_formed(&derived.key, config::DERIVED) {
                problems.push(format!("{name}: {:?} is not a D- key", derived.key));
            }
            if !corpus_hexes.insert(ids::hex_of(&derived.key)) {
                problems.push(format!("{name}: {} reuses a hex", derived.key));
            }
            if !CONFIDENCES.contains(&derived.confidence.as_str()) {
                problems.push(format!(
                    "{name}: {}: unknown confidence {:?}",
                    derived.key, derived.confidence
                ));
            }
            if derived.statement.trim().is_empty() {
                problems.push(format!(
                    "{name}: {}: records no statement, so the key stands for nothing",
                    derived.key
                ));
            }
            if !derived.excerpt.is_empty()
                && let Err(problem) = derived_excerpt(&derived.excerpt, &derived.statement)
            {
                problems.push(format!("{name}: {}: {problem}", derived.key));
            }
            let shown = if derived.excerpt.is_empty() {
                &derived.statement
            } else {
                &derived.excerpt
            };
            if let Some(path) = archive_path(shown) {
                problems.push(format!(
                    "{name}: {}: the derived index would show the archive path {path:?}; cut it with `acta cut`",
                    derived.key
                ));
            }
            if derivations.insert(derived.key.clone(), name).is_some() {
                problems.push(format!("{name}: {} is defined twice", derived.key));
            }
        }
    }

    let confidence_of: BTreeMap<&str, &str> = files
        .values()
        .flat_map(|f| f.derived.iter())
        .map(|d| (d.key.as_str(), d.confidence.as_str()))
        .collect();
    for (book, cites) in &confirmed_only {
        for (key, file) in cites {
            if confidence_of.get(key.as_str()) == Some(&corpus::UNCONFIRMED) {
                problems.push(format!(
                    "{}: cites {key}, which is unconfirmed, and {book} requires confirmed statements",
                    file.display()
                ));
            }
        }
    }

    let mut cited: BTreeSet<&str> = BTreeSet::new();
    for citation in &scan.citations {
        cited.insert(&citation.key);
        if !quotations.contains_key(&citation.key) {
            problems.push(format!(
                "{}: cites {}, which no entry defines",
                citation.file.display(),
                citation.key
            ));
        }
    }
    for (key, name) in &quotations {
        if !cited.contains(key.as_str()) {
            problems.push(format!("{name}: {key} is cited by nothing"));
        }
    }
    let mut used: BTreeSet<&str> = BTreeSet::new();
    for citation in &scan.derived {
        used.insert(&citation.key);
        if !derivations.contains_key(&citation.key) {
            problems.push(format!(
                "{}: cites {}, which no derived statement defines",
                citation.file.display(),
                citation.key
            ));
        }
    }
    for (key, name) in &derivations {
        if !used.contains(key.as_str()) {
            problems.push(format!("{name}: {key} is cited by nothing"));
        }
    }

    problems.extend(scan.misdirected.iter().cloned());

    for quote in &scan.hand_written {
        let fields: Vec<&str> = quote.attribution.split('·').map(str::trim).collect();
        let source = fields.get(2).copied().unwrap_or_default();
        if source.is_empty() {
            problems.push(format!(
                "{}: a quote written by hand names no source: {:?}",
                quote.file.display(),
                quote.attribution
            ));
        } else if well_formed(source, config::QUOTE) || well_formed(source, config::OPTION) {
            let directive = if well_formed(source, config::OPTION) {
                "option"
            } else {
                "quote"
            };
            problems.push(format!(
                "{}: {source} belongs in the corpus; cite it with {{{{#{directive} {source}}}}}",
                quote.file.display()
            ));
        }
        if config.quotes.tight_em_dash && quote.attribution.contains("Stated") {
            for line in &quote.lines {
                if let Some(at) = matching::spaced_em_dash(line) {
                    problems.push(format!(
                        "{}: spaced em dash in a Stated quote: {at:?}",
                        quote.file.display()
                    ));
                }
            }
        }
    }

    problems.extend(ids::check(&id_scans, &corpus_hexes)?);
    for book_config in &repository.books {
        problems.extend(theme::check(book_config)?);
        problems.extend(twins(book_config)?);
        problems.extend(crate::requirements::check(book_config)?);
    }

    if !problems.is_empty() {
        return Err(problems.join("\n  "));
    }

    let definitions = || id_scans.iter().flat_map(|(_, s)| s.definitions());
    let requirements = definitions()
        .filter(|f| f.kind == ids::Kind::Requirement)
        .count();
    let commitments = definitions()
        .filter(|f| f.kind == ids::Kind::Commitment)
        .count();
    let pending = id_scans
        .iter()
        .filter(|(book, _)| book.ids.require_provenance)
        .flat_map(|(_, s)| s.definitions())
        .filter(|f| f.provenance == ids::Provenance::Pending)
        .count();
    let mut lines = Vec::new();
    if repository.named() {
        let names: Vec<&str> = repository.books.iter().map(Config::label).collect();
        lines.push(format!("books: ok ({})", names.join(", ")));
    }
    lines.push(format!(
        "corpus: ok ({} quotations, {} selected options, {} derived, across {} file(s), all cited)",
        quotations.keys().filter(|k| k.starts_with("Q-")).count(),
        quotations.keys().filter(|k| k.starts_with("O-")).count(),
        derivations.len(),
        files.len()
    ));
    lines.push(format!(
        "ids: ok ({requirements} requirement(s), {commitments} commitment(s))"
    ));
    if repository.books.iter().any(|b| b.ids.require_provenance) {
        lines.push(format!("provenance: ok ({pending} definition(s) pending)"));
    }
    Ok(Report { lines })
}

/// Where a book keeps JSON twins of its data files, each matches its KDL source
/// and none is left without one.
pub fn twins(config: &Config) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let dir = config.data_dir();
    if !config.data.json {
        return Ok(problems);
    }
    for file in data::files(&dir) {
        let twin = file.with_extension("json");
        let shown = twin
            .strip_prefix(&config.root)
            .unwrap_or(&twin)
            .display()
            .to_string();
        let expected = data::json(&data::load(&file)?);
        match std::fs::read_to_string(&twin) {
            Ok(existing) if existing == expected => {}
            Ok(_) => problems.push(format!(
                "{shown} differs from its KDL source (run `acta export`)"
            )),
            Err(_) => problems.push(format!("{shown} is missing (run `acta export`)")),
        }
    }
    if let Ok(listing) = std::fs::read_dir(&dir) {
        for item in listing.flatten() {
            let path = item.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json")
                && !path.with_extension(data::EXTENSION).exists()
            {
                problems.push(format!(
                    "{} has no KDL source; remove it",
                    path.strip_prefix(&config.root).unwrap_or(&path).display()
                ));
            }
        }
    }
    Ok(problems)
}

pub fn quotation(entry: &Entry, quote: &Quotation, tight_em_dash: bool) -> Result<(), String> {
    if !CLASSES.contains(&quote.class.as_str()) {
        return Err(format!("unknown provenance class {:?}", quote.class));
    }
    if !CONFIDENCES.contains(&quote.confidence.as_str()) {
        return Err(format!("unknown confidence {:?}", quote.confidence));
    }
    if tight_em_dash
        && quote.class == "Stated"
        && let Some(at) = matching::spaced_em_dash(&quote.excerpt)
    {
        return Err(format!("spaced em dash in a Stated quote: {at:?}"));
    }
    if let Some(path) = archive_path(&quote.excerpt) {
        return Err(format!(
            "the excerpt shows the archive path {path:?}; cut it"
        ));
    }
    let mut refusals = Vec::new();
    for source in matching::sources(entry, quote)? {
        let fixed = matching::apply(&source, &entry.fixes)?;
        match matching::check(&quote.excerpt, &fixed) {
            Ok(()) => return Ok(()),
            Err(problem) => refusals.push(problem),
        }
    }
    Err(refusals
        .into_iter()
        .next()
        .unwrap_or_else(|| "the entry offers nothing to quote".into()))
}

/// A cut of a derived statement must cut something and change nothing.
pub fn derived_excerpt(excerpt: &str, statement: &str) -> Result<(), String> {
    if !excerpt.contains("[...]") {
        return Err("its excerpt cuts nothing, so it says nothing the statement does not".into());
    }
    matching::check(excerpt, statement)
}

/// A conversation archive's path, which a book never shows.
pub fn archive_path(text: &str) -> Option<&str> {
    text.split(|c: char| c.is_whitespace() || "`'\"()<>[]".contains(c))
        .find(|word| {
            word.trim_end_matches(['.', ',', ';', ':'])
                .ends_with(".jsonl")
                && word.len() > ".jsonl".len()
        })
}

pub fn well_formed(key: &str, prefix: &str) -> bool {
    let Some(rest) = key.strip_prefix(prefix) else {
        return false;
    };
    let Some(hex) = rest.strip_prefix('-') else {
        return false;
    };
    hex.len() == 6
        && hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::Opt;

    fn entry() -> Entry {
        Entry {
            time: "2026-10-20T01:02:03.456Z".parse().unwrap(),
            question: "Which?".into(),
            chosen: vec!["Keep it".into()],
            text: "Because it works—mostly.".into(),
            options: vec![Opt {
                label: "Keep it".into(),
                description: "Leave the thing — as is.".into(),
                preview: String::new(),
                recommended: true,
            }],
            fixes: Vec::new(),
            quotes: Vec::new(),
        }
    }

    fn quote(class: &str, excerpt: &str) -> Quotation {
        Quotation {
            key: "Q-000000".into(),
            class: class.into(),
            confidence: "confirmed".into(),
            excerpt: excerpt.into(),
        }
    }

    #[test]
    fn stated_comes_from_the_authors_words() {
        assert!(quotation(&entry(), &quote("Stated", "Because it works—mostly."), true).is_ok());
        assert!(quotation(&entry(), &quote("Stated", "Keep it"), true).is_err());
    }

    #[test]
    fn selected_comes_from_the_option() {
        let e = entry();
        assert!(
            quotation(
                &e,
                &quote("Selected", "Keep it\n\nLeave the thing — as is."),
                true
            )
            .is_ok()
        );
        assert!(quotation(&e, &quote("Selected", "Keep it"), true).is_ok());
        assert!(quotation(&e, &quote("Selected", "Because it works—mostly."), true).is_err());
    }

    #[test]
    fn spaced_dashes_only_matter_in_stated_quotes() {
        let mut e = entry();
        e.text = "it works — mostly".into();
        assert!(quotation(&e, &quote("Stated", "it works — mostly"), true).is_err());
        assert!(quotation(&e, &quote("Stated", "it works — mostly"), false).is_ok());
    }

    #[test]
    fn archive_paths_are_never_shown() {
        let mut e = entry();
        e.text = "see /home/me/archives/a.jsonl for it".into();
        assert!(
            quotation(
                &e,
                &quote("Stated", "see /home/me/archives/a.jsonl for it"),
                true
            )
            .is_err()
        );
        assert!(quotation(&e, &quote("Stated", "see [...] for it"), true).is_ok());
        assert_eq!(archive_path("in `x/y.jsonl`."), Some("x/y.jsonl"));
        assert_eq!(archive_path("the `.jsonl` format"), None);
    }

    #[test]
    fn keys() {
        assert!(well_formed("Q-0a1b2c", "Q"));
        assert!(!well_formed("Q-0A1B2C", "Q"));
        assert!(!well_formed("O-0a1b2c", "Q"));
        assert!(!well_formed("Q-0a1b2", "Q"));
    }

    #[test]
    fn derived_cuts() {
        assert!(derived_excerpt("A [...] C.", "A B C.").is_ok());
        assert!(derived_excerpt("A B C.", "A B C.").is_err());
        assert!(derived_excerpt("A [...] D.", "A B C.").is_err());
    }
}
