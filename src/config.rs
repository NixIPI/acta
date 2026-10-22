/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! `acta.kdl`, at the root of the repository a book lives in. Every path in it
//! is relative to the file itself.

use std::path::{Path, PathBuf};

use kdl::KdlNode;

use crate::kdl_io;

pub const FILE: &str = "acta.kdl";

#[derive(Debug, Clone)]
pub struct Config {
    pub book: Book,
    pub ids: Ids,
    pub quotes: Quotes,
    pub corpus: Corpus,
    pub theme: Theme,
    pub data: Data,
    pub root: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Data {
    pub json: bool,
}

#[derive(Debug, Clone)]
pub struct Book {
    pub src: PathBuf,
    pub corpus: PathBuf,
    pub data: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Ids {
    pub requirement: Option<String>,
    pub areas: Vec<String>,
    pub commitment: Option<String>,
    pub retired: Option<PathBuf>,
    pub require_provenance: bool,
}

#[derive(Debug, Clone)]
pub struct Quotes {
    pub tight_em_dash: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Corpus {
    pub header: String,
    /// Names the project has since replaced, as `(old, new)`.
    pub renames: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct Theme {
    pub dir: Option<PathBuf>,
    pub footer: Option<String>,
}

/// The corpus key prefixes. Fixed: they say whose words a key names.
pub const QUOTE: &str = "Q";
pub const OPTION: &str = "O";
pub const DERIVED: &str = "D";

impl Default for Config {
    fn default() -> Self {
        Config {
            book: Book {
                src: PathBuf::from("docs/src"),
                corpus: PathBuf::from("docs/corpus"),
                data: PathBuf::from("docs/data"),
            },
            ids: Ids::default(),
            quotes: Quotes {
                tight_em_dash: true,
            },
            corpus: Corpus::default(),
            theme: Theme::default(),
            data: Data::default(),
            root: PathBuf::from("."),
        }
    }
}

impl Config {
    /// Find `acta.kdl` in `start` or the nearest directory above it.
    pub fn find(start: &Path) -> Result<Config, String> {
        let start = start
            .canonicalize()
            .map_err(|e| format!("{}: {e}", start.display()))?;
        let mut dir = Some(start.as_path());
        while let Some(here) = dir {
            let candidate = here.join(FILE);
            if candidate.is_file() {
                return Config::load(&candidate);
            }
            dir = here.parent();
        }
        Err(format!(
            "no {FILE} in {} or any directory above it",
            start.display()
        ))
    }

    pub fn load(path: &Path) -> Result<Config, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut config = Config::parse(&raw, &path.display().to_string())?;
        config.root = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        Ok(config)
    }

    pub fn parse(raw: &str, origin: &str) -> Result<Config, String> {
        let doc = kdl_io::parse(raw, origin)?;
        let mut config = Config::default();
        for node in doc.nodes() {
            config.section(node).map_err(|e| format!("{origin}: {e}"))?;
        }
        config.validate().map_err(|e| format!("{origin}: {e}"))?;
        Ok(config)
    }

    fn section(&mut self, node: &KdlNode) -> Result<(), String> {
        let path = |n: &KdlNode| kdl_io::one_string(n).map(PathBuf::from);
        match kdl_io::name(node) {
            "book" => {
                kdl_io::only(node, &[], &["src", "corpus", "data"])?;
                for child in kdl_io::children(node) {
                    match kdl_io::name(child) {
                        "src" => self.book.src = path(child)?,
                        "corpus" => self.book.corpus = path(child)?,
                        _ => self.book.data = path(child)?,
                    }
                }
            }
            "ids" => {
                kdl_io::only(
                    node,
                    &[],
                    &[
                        "requirement",
                        "areas",
                        "commitment",
                        "retired",
                        "require-provenance",
                    ],
                )?;
                for child in kdl_io::children(node) {
                    match kdl_io::name(child) {
                        "requirement" => self.ids.requirement = Some(kdl_io::one_string(child)?),
                        "areas" => self.ids.areas = kdl_io::strings(child)?,
                        "commitment" => self.ids.commitment = Some(kdl_io::one_string(child)?),
                        "retired" => self.ids.retired = Some(path(child)?),
                        _ => self.ids.require_provenance = kdl_io::one_bool(child)?,
                    }
                }
            }
            "quotes" => {
                kdl_io::only(node, &[], &["tight-em-dash"])?;
                for child in kdl_io::children(node) {
                    self.quotes.tight_em_dash = kdl_io::one_bool(child)?;
                }
            }
            "corpus" => {
                kdl_io::only(node, &[], &["header", "rename"])?;
                for child in kdl_io::children(node) {
                    if kdl_io::name(child) == "header" {
                        self.corpus.header = kdl_io::one_string(child)?;
                        continue;
                    }
                    match kdl_io::strings(child)?.as_slice() {
                        [old, new] if !old.is_empty() => {
                            self.corpus.renames.push((old.clone(), new.clone()))
                        }
                        _ => return Err("rename: takes the old name and the new one".into()),
                    }
                }
            }
            "data" => {
                kdl_io::only(node, &[], &["json"])?;
                for child in kdl_io::children(node) {
                    self.data.json = kdl_io::one_bool(child)?;
                }
            }
            "theme" => {
                kdl_io::only(node, &[], &["dir", "footer"])?;
                for child in kdl_io::children(node) {
                    match kdl_io::name(child) {
                        "dir" => self.theme.dir = Some(path(child)?),
                        _ => self.theme.footer = Some(kdl_io::one_string(child)?),
                    }
                }
            }
            other => return Err(format!("unknown section {other:?}")),
        }
        if kdl_io::args(node).next().is_some() || kdl_io::props(node).next().is_some() {
            return Err(format!("{}: takes children only", kdl_io::name(node)));
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), String> {
        let mut prefixes = vec![QUOTE, OPTION, DERIVED];
        for (what, prefix) in [
            ("requirement", &self.ids.requirement),
            ("commitment", &self.ids.commitment),
        ] {
            let Some(prefix) = prefix else { continue };
            if prefix.is_empty()
                || !prefix
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                || !prefix.starts_with(|c: char| c.is_ascii_uppercase())
            {
                return Err(format!(
                    "ids {what} {prefix:?}: a prefix is uppercase letters and digits, starting with a letter"
                ));
            }
            if prefixes.contains(&prefix.as_str()) {
                return Err(format!(
                    "ids {what} {prefix:?} is already taken by another kind of identifier"
                ));
            }
            prefixes.push(prefix);
        }
        for area in &self.ids.areas {
            if area.is_empty()
                || !area
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            {
                return Err(format!(
                    "ids areas: {area:?} is not lowercase letters and digits"
                ));
            }
        }
        Ok(())
    }

    pub fn src(&self) -> PathBuf {
        self.root.join(&self.book.src)
    }
    pub fn corpus_dir(&self) -> PathBuf {
        self.root.join(&self.book.corpus)
    }
    pub fn data_dir(&self) -> PathBuf {
        self.root.join(&self.book.data)
    }
    pub fn retired(&self) -> Option<PathBuf> {
        self.ids.retired.as_ref().map(|p| self.root.join(p))
    }
    pub fn theme_dir(&self) -> Option<PathBuf> {
        self.theme.dir.as_ref().map(|p| self.root.join(p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(raw: &str) -> Result<Config, String> {
        Config::parse(raw, "acta.kdl")
    }

    #[test]
    fn defaults() {
        let config = parse("").unwrap();
        assert_eq!(config.book.src, PathBuf::from("docs/src"));
        assert!(config.quotes.tight_em_dash);
        assert!(!config.ids.require_provenance);
        assert!(config.ids.requirement.is_none());
    }

    #[test]
    fn a_full_file() {
        let config = parse(
            "ids {\n requirement C4\n areas corpus ids\n commitment CM\n require-provenance #true\n}\n\
             quotes { tight-em-dash #false; }\ntheme { footer \"AI—checked\"; }",
        )
        .unwrap();
        assert_eq!(config.ids.requirement.as_deref(), Some("C4"));
        assert_eq!(config.ids.areas, vec!["corpus", "ids"]);
        assert!(config.ids.require_provenance);
        assert!(!config.quotes.tight_em_dash);
        assert_eq!(config.theme.footer.as_deref(), Some("AI—checked"));
    }

    #[test]
    fn prefixes_are_checked() {
        assert!(parse("ids { requirement C4; commitment CM; }").is_ok());
        assert!(parse("ids { requirement Q; }").is_err());
        assert!(parse("ids { requirement rk; }").is_err());
        assert!(parse("ids { requirement \"4C\"; }").is_err());
        assert!(parse("ids { requirement RK; commitment RK; }").is_err());
    }

    #[test]
    fn unknown_settings_are_refused() {
        assert!(parse("ids { prefix RK; }").is_err());
        assert!(parse("colors { }").is_err());
        assert!(parse("ids requirement=RK").is_err());
    }
}
