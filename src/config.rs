/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! `acta.kdl`, at the root of a repository holding one or more books. Every
//! path in it is relative to the file itself.

use std::path::{Path, PathBuf};

use kdl::KdlNode;

use crate::kdl_io;

pub const FILE: &str = "acta.kdl";

/// One book, with the repository's settings every book shares.
#[derive(Debug, Clone)]
pub struct Config {
    pub name: Option<String>,
    pub book: Book,
    pub ids: Ids,
    pub quotes: Quotes,
    pub corpus: Corpus,
    pub theme: Theme,
    pub data: Data,
    pub root: PathBuf,
}

/// Every book `acta.kdl` declares.
#[derive(Debug, Clone)]
pub struct Repository {
    pub books: Vec<Config>,
    pub root: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Data {
    pub json: bool,
}

#[derive(Debug, Clone)]
pub struct Book {
    pub src: PathBuf,
    pub data: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Ids {
    pub requirement: Option<String>,
    pub areas: Vec<String>,
    pub commitment: Option<String>,
    pub retired: Option<PathBuf>,
    pub require_provenance: bool,
    pub require_confirmed: bool,
}

#[derive(Debug, Clone)]
pub struct Quotes {
    pub tight_em_dash: bool,
}

#[derive(Debug, Clone)]
pub struct Corpus {
    pub dir: PathBuf,
    pub header: String,
    /// Names the project has since replaced, as `(old, new)`.
    pub renames: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct Theme {
    pub dir: Option<PathBuf>,
    pub header: String,
    pub footer: Option<String>,
}

/// The corpus key prefixes. Fixed: they say whose words a key names.
pub const QUOTE: &str = "Q";
pub const OPTION: &str = "O";
pub const DERIVED: &str = "D";

impl Default for Config {
    fn default() -> Self {
        Config {
            name: None,
            book: Book {
                src: PathBuf::from("docs/src"),
                data: PathBuf::from("docs/data"),
            },
            ids: Ids::default(),
            quotes: Quotes {
                tight_em_dash: true,
            },
            corpus: Corpus {
                dir: PathBuf::from("docs/corpus"),
                header: String::new(),
                renames: Vec::new(),
            },
            theme: Theme::default(),
            data: Data::default(),
            root: PathBuf::from("."),
        }
    }
}

impl Repository {
    /// Find `acta.kdl` in `start` or the nearest directory above it.
    pub fn find(start: &Path) -> Result<Repository, String> {
        let start = start
            .canonicalize()
            .map_err(|e| format!("{}: {e}", start.display()))?;
        let mut dir = Some(start.as_path());
        while let Some(here) = dir {
            let candidate = here.join(FILE);
            if candidate.is_file() {
                return Repository::load(&candidate);
            }
            dir = here.parent();
        }
        Err(format!(
            "no {FILE} in {} or any directory above it",
            start.display()
        ))
    }

    pub fn load(path: &Path) -> Result<Repository, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut repository = Repository::parse(&raw, &path.display().to_string())?;
        let root = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        for book in &mut repository.books {
            book.root = root.clone();
        }
        repository.root = root;
        Ok(repository)
    }

    pub fn parse(raw: &str, origin: &str) -> Result<Repository, String> {
        let doc = kdl_io::parse(raw, origin)?;
        read(doc.nodes()).map_err(|e| format!("{origin}: {e}"))
    }

    /// The repository's own settings, which every book carries alike.
    pub fn shared(&self) -> &Config {
        &self.books[0]
    }

    pub fn named(&self) -> bool {
        self.books.iter().any(|b| b.name.is_some())
    }

    /// The book whose chapters are in `src`.
    pub fn book_at(&self, src: &Path) -> Result<&Config, String> {
        let wanted = src.canonicalize().ok();
        self.books
            .iter()
            .find(|book| book.src().canonicalize().ok() == wanted && wanted.is_some())
            .ok_or_else(|| format!("{}: no book in {FILE} has these chapters", src.display()))
    }
}

fn read(nodes: &[KdlNode]) -> Result<Repository, String> {
    let mut shared = Config::default();
    let mut corpus_dir: Option<PathBuf> = None;
    let mut top_ids: Vec<&KdlNode> = Vec::new();
    let mut top_theme: Vec<&KdlNode> = Vec::new();
    let mut books: Vec<&KdlNode> = Vec::new();
    for node in nodes {
        match kdl_io::name(node) {
            "book" => {
                books.push(node);
                continue;
            }
            "ids" => top_ids.push(node),
            "theme" => top_theme.push(node),
            "quotes" => quotes(&mut shared.quotes, node)?,
            "corpus" => corpus(&mut shared.corpus, &mut corpus_dir, node)?,
            "data" => data(&mut shared.data, node)?,
            other => return Err(format!("unknown section {other:?}")),
        }
        children_only(node)?;
    }

    let named = books.iter().any(|b| kdl_io::args(b).next().is_some());
    let mut out = Vec::new();
    if !named {
        if books.len() > 1 {
            return Err(
                "a repository with several books names every one: book <name> { … }".into(),
            );
        }
        let mut book = shared.clone();
        if let Some(node) = books.first() {
            children_only(node)?;
            kdl_io::only(node, &[], &["src", "corpus", "data"])?;
            for child in kdl_io::children(node) {
                match kdl_io::name(child) {
                    "src" => book.book.src = path(child)?,
                    "data" => book.book.data = path(child)?,
                    _ => {
                        if corpus_dir.is_some() {
                            return Err(
                                "the corpus directory is set twice: in corpus and in book".into()
                            );
                        }
                        corpus_dir = Some(path(child)?);
                    }
                }
            }
        }
        for node in top_ids {
            ids(&mut book.ids, node)?;
        }
        for node in top_theme {
            theme(&mut book.theme, node)?;
        }
        out.push(book);
    } else {
        if !top_ids.is_empty() || !top_theme.is_empty() {
            return Err(
                "with named books, each book's ids and theme sit inside its book node".into(),
            );
        }
        for node in books {
            out.push(named_book(&shared, node)?);
        }
    }

    if let Some(dir) = corpus_dir {
        for book in &mut out {
            book.corpus.dir = dir.clone();
        }
    }
    for (at, book) in out.iter().enumerate() {
        book.validate()?;
        if let Some(name) = &book.name
            && out[..at].iter().any(|b| b.name.as_ref() == Some(name))
        {
            return Err(format!("book {name:?} is declared twice"));
        }
    }
    Ok(Repository {
        books: out,
        root: PathBuf::from("."),
    })
}

fn named_book(shared: &Config, node: &KdlNode) -> Result<Config, String> {
    let name = match kdl_io::args(node).collect::<Vec<_>>().as_slice() {
        [value] => kdl_io::string(value, "book")?,
        _ => return Err("book: a named book takes its name as its only argument".into()),
    };
    if kdl_io::props(node).next().is_some() {
        return Err(format!("book {name:?}: takes no properties"));
    }
    if !valid_name(&name) {
        return Err(format!(
            "book {name:?}: a book's name is lowercase letters, digits and hyphens, starting with a letter"
        ));
    }
    kdl_io::only(node, &[], &["src", "data", "ids", "theme"])?;
    let mut book = shared.clone();
    book.name = Some(name.clone());
    let (mut src, mut data_dir) = (None, None);
    for child in kdl_io::children(node) {
        match kdl_io::name(child) {
            "src" => src = Some(path(child)?),
            "data" => data_dir = Some(path(child)?),
            "ids" => {
                ids(&mut book.ids, child)?;
                children_only(child)?;
            }
            _ => {
                theme(&mut book.theme, child)?;
                children_only(child)?;
            }
        }
    }
    let (Some(src), Some(data_dir)) = (src, data_dir) else {
        return Err(format!("book {name:?}: a named book sets its src and data"));
    };
    book.book = Book {
        src,
        data: data_dir,
    };
    Ok(book)
}

fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn path(node: &KdlNode) -> Result<PathBuf, String> {
    kdl_io::one_string(node).map(PathBuf::from)
}

fn children_only(node: &KdlNode) -> Result<(), String> {
    if kdl_io::args(node).next().is_some() || kdl_io::props(node).next().is_some() {
        return Err(format!("{}: takes children only", kdl_io::name(node)));
    }
    Ok(())
}

fn ids(ids: &mut Ids, node: &KdlNode) -> Result<(), String> {
    kdl_io::only(
        node,
        &[],
        &[
            "requirement",
            "areas",
            "commitment",
            "retired",
            "require-provenance",
            "require-confirmed",
        ],
    )?;
    for child in kdl_io::children(node) {
        match kdl_io::name(child) {
            "requirement" => ids.requirement = Some(kdl_io::one_string(child)?),
            "areas" => ids.areas = kdl_io::strings(child)?,
            "commitment" => ids.commitment = Some(kdl_io::one_string(child)?),
            "retired" => ids.retired = Some(path(child)?),
            "require-provenance" => ids.require_provenance = kdl_io::one_bool(child)?,
            _ => ids.require_confirmed = kdl_io::one_bool(child)?,
        }
    }
    Ok(())
}

fn theme(theme: &mut Theme, node: &KdlNode) -> Result<(), String> {
    kdl_io::only(node, &[], &["dir", "header", "footer"])?;
    for child in kdl_io::children(node) {
        match kdl_io::name(child) {
            "dir" => theme.dir = Some(path(child)?),
            "header" => theme.header = kdl_io::one_string(child)?,
            _ => theme.footer = Some(kdl_io::one_string(child)?),
        }
    }
    Ok(())
}

fn quotes(quotes: &mut Quotes, node: &KdlNode) -> Result<(), String> {
    kdl_io::only(node, &[], &["tight-em-dash"])?;
    for child in kdl_io::children(node) {
        quotes.tight_em_dash = kdl_io::one_bool(child)?;
    }
    Ok(())
}

fn corpus(corpus: &mut Corpus, dir: &mut Option<PathBuf>, node: &KdlNode) -> Result<(), String> {
    kdl_io::only(node, &[], &["dir", "header", "rename"])?;
    for child in kdl_io::children(node) {
        match kdl_io::name(child) {
            "dir" => *dir = Some(path(child)?),
            "header" => corpus.header = kdl_io::one_string(child)?,
            _ => match kdl_io::strings(child)?.as_slice() {
                [old, new] if !old.is_empty() => corpus.renames.push((old.clone(), new.clone())),
                _ => return Err("rename: takes the old name and the new one".into()),
            },
        }
    }
    Ok(())
}

fn data(data: &mut Data, node: &KdlNode) -> Result<(), String> {
    kdl_io::only(node, &[], &["json"])?;
    for child in kdl_io::children(node) {
        data.json = kdl_io::one_bool(child)?;
    }
    Ok(())
}

impl Config {
    /// A repository holding exactly one book, given as that book.
    pub fn parse(raw: &str, origin: &str) -> Result<Config, String> {
        let mut repository = Repository::parse(raw, origin)?;
        if repository.books.len() != 1 {
            return Err(format!(
                "{origin}: holds {} books, not one",
                repository.books.len()
            ));
        }
        Ok(repository.books.remove(0))
    }

    /// The book's name, or a stand-in for the only, unnamed book.
    pub fn label(&self) -> &str {
        self.name.as_deref().unwrap_or("the book")
    }

    fn validate(&self) -> Result<(), String> {
        let shown = match &self.name {
            Some(name) => format!("book {name:?}: "),
            None => String::new(),
        };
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
                    "{shown}ids {what} {prefix:?}: a prefix is uppercase letters and digits, starting with a letter"
                ));
            }
            if prefixes.contains(&prefix.as_str()) {
                return Err(format!(
                    "{shown}ids {what} {prefix:?} is already taken by another kind of identifier"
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
                    "{shown}ids areas: {area:?} is not lowercase letters and digits"
                ));
            }
        }
        Ok(())
    }

    pub fn src(&self) -> PathBuf {
        self.root.join(&self.book.src)
    }
    /// The directory holding the book's `book.toml`.
    pub fn book_dir(&self) -> PathBuf {
        self.src()
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.root.clone())
    }
    pub fn corpus_dir(&self) -> PathBuf {
        self.root.join(&self.corpus.dir)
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

    fn repository(raw: &str) -> Result<Repository, String> {
        Repository::parse(raw, "acta.kdl")
    }

    #[test]
    fn defaults() {
        let config = parse("").unwrap();
        assert_eq!(config.book.src, PathBuf::from("docs/src"));
        assert_eq!(config.corpus.dir, PathBuf::from("docs/corpus"));
        assert!(config.quotes.tight_em_dash);
        assert!(!config.ids.require_provenance);
        assert!(config.ids.requirement.is_none());
        assert!(config.name.is_none());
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

    #[test]
    fn an_unnamed_book_keeps_its_old_form() {
        let config =
            parse("book { src \"s\"; corpus \"c\"; data \"d\"; }\nids { requirement A; }").unwrap();
        assert_eq!(config.book.src, PathBuf::from("s"));
        assert_eq!(config.corpus.dir, PathBuf::from("c"));
        assert_eq!(config.ids.requirement.as_deref(), Some("A"));
        assert!(parse("corpus { dir x; }\nbook { corpus c; }").is_err());
    }

    #[test]
    fn named_books() {
        let repo = repository(
            "corpus { dir corpus; header \"// h\"; }\n\
             book nihil { src \"nihil/src\"; data \"nihil/data\"; ids { requirement N; commitment C; }\n\
               theme { dir \"nihil/theme\"; header \"/* x */\"; footer f; } }\n\
             book age { src \"age/src\"; data \"age/data\"; ids { requirement RK; commitment C; } }",
        )
        .unwrap();
        assert_eq!(repo.books.len(), 2);
        let nihil = &repo.books[0];
        assert_eq!(nihil.name.as_deref(), Some("nihil"));
        assert_eq!(nihil.corpus.dir, PathBuf::from("corpus"));
        assert_eq!(nihil.corpus.header, "// h");
        assert_eq!(nihil.theme.header, "/* x */");
        assert_eq!(repo.books[1].ids.commitment.as_deref(), Some("C"));
        assert_eq!(repo.books[1].theme.dir, None);
    }

    #[test]
    fn named_books_are_refused_when_malformed() {
        let ok = "src s; data d;";
        assert!(repository(&format!("book a {{ {ok} }}\nbook {{ {ok} }}")).is_err());
        assert!(repository(&format!("book {{ {ok} }}\nbook {{ {ok} }}")).is_err());
        assert!(repository(&format!("book a {{ {ok} }}\nbook a {{ {ok} }}")).is_err());
        assert!(repository(&format!("book Nihil {{ {ok} }}")).is_err());
        assert!(repository(&format!("book 2b {{ {ok} }}")).is_err());
        assert!(repository("book a { src s; }").is_err());
        assert!(repository(&format!("book a {{ {ok} corpus c; }}")).is_err());
        assert!(repository(&format!("ids {{ requirement A; }}\nbook a {{ {ok} }}")).is_err());
        assert!(repository(&format!("book a {{ {ok} }}\nbook b {{ {ok} }}")).is_ok());
    }
}
