/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! Where the book cites the corpus: `{{#quote}}` and `{{#derived}}` in
//! chapters, and `[provenance] key` in data files.

use std::path::PathBuf;

use crate::config::Config;
use crate::ids::markdown;

pub struct Citation {
    pub key: String,
    pub file: PathBuf,
}

/// A blockquote typed into a chapter rather than cited from the corpus.
pub struct HandWritten {
    pub file: PathBuf,
    pub lines: Vec<String>,
    pub attribution: String,
}

#[derive(Default)]
pub struct Scan {
    pub citations: Vec<Citation>,
    pub derived: Vec<Citation>,
    pub hand_written: Vec<HandWritten>,
    /// A key cited with the other kind's directive: `{{#quote O-…}}`, `{{#option Q-…}}`.
    pub misdirected: Vec<String>,
}

pub fn scan(config: &Config) -> Result<Scan, String> {
    let mut scan = Scan::default();

    for file in markdown(&config.src())? {
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let shown = file
            .strip_prefix(&config.root)
            .unwrap_or(&file)
            .to_path_buf();
        for (open, prefix, article) in [("{{#quote ", "Q-", "a"), ("{{#option ", "O-", "an")] {
            for key in named(&text, open) {
                if !key.starts_with(prefix) {
                    scan.misdirected.push(format!(
                        "{}: {key} is cited with {open}…}}}}, which takes {article} {prefix} key",
                        shown.display()
                    ));
                }
                scan.citations.push(Citation {
                    key,
                    file: shown.clone(),
                });
            }
        }
        for key in named(&text, "{{#derived ") {
            scan.derived.push(Citation {
                key,
                file: shown.clone(),
            });
        }
        let mut block: Vec<String> = Vec::new();
        for line in text.lines().chain(std::iter::once("")) {
            if line.starts_with('>') {
                block.push(line.to_string());
                continue;
            }
            if let Some(last) = block.last()
                && last.starts_with("> —")
            {
                scan.hand_written.push(HandWritten {
                    file: shown.clone(),
                    attribution: last.trim_start_matches("> ").to_string(),
                    lines: block[..block.len() - 1].to_vec(),
                });
            }
            block.clear();
        }
    }

    let data = config.data_dir();
    if let Ok(listing) = std::fs::read_dir(&data) {
        let mut files: Vec<PathBuf> = listing.flatten().map(|item| item.path()).collect();
        files.sort();
        for file in files {
            if file.extension().and_then(|e| e.to_str()) != Some(crate::data::EXTENSION) {
                continue;
            }
            let table = crate::data::load(&file)?;
            let shown = file
                .strip_prefix(&config.root)
                .unwrap_or(&file)
                .to_path_buf();
            let Some(key) = table.provenance else {
                if config.retired().as_deref() == Some(file.as_path()) {
                    continue;
                }
                return Err(format!(
                    "{}: no provenance; name the corpus key the table rests on",
                    shown.display()
                ));
            };
            let citation = Citation {
                key: key.clone(),
                file: shown,
            };
            if key.starts_with("D-") {
                scan.derived.push(citation);
            } else {
                scan.citations.push(citation);
            }
        }
    }

    Ok(scan)
}

/// Whatever one directive names, wherever it appears.
pub fn named(text: &str, open: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(open) {
        let after = &rest[at + open.len()..];
        let Some(end) = after.find("}}") else { break };
        if !rest[..at].ends_with('\\') {
            found.push(after[..end].trim().to_string());
        }
        rest = &after[end + 2..];
    }
    found
}
