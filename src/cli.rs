/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! The `acta` command line.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::archive;
use crate::check;
use crate::config::{Config, Repository};
use crate::corpus::{self, CONFIDENCES, CONFIRMED, Entry, Fix, Quotation};
use crate::ids;
use crate::theme;

pub const USAGE: &str = "\
acta <command> [options]

Acta is unstable: its formats and commands change without notice. Do not rely
on it outside its author's projects yet.

  check     [--root <dir>]
            Check every book, the corpus, the identifiers and the themes against
            each other. Reads only the repository.

  find      --archive <file> [--grep <text>] [--time <timestamp>]
            [--answers] [--messages] [--full]
            List what a conversation archive holds, to find what to quote.
            --full prints each record whole, as a corpus entry.

  add       --corpus <name|file> --archive <file> --time <timestamp>
            [--question <text>] [--confidence <note>]
            --excerpt <file> [--fixes <file.kdl>] [--chose <label>]
            Copy one message or answer into the corpus and record a quotation
            of it, or, with --chose, the option it selected. Prints the key
            to cite.

  derive    --corpus <name|file> [--archive <file> --time <timestamp>]
            [--question <text>] [--chose <label>] [--confidence <note>]
            --statement <file>
            Record a statement the assistant wrote, against the answer that
            accepted it; without --time, an unconfirmed statement the author
            has not seen. Prints the key to cite.

  cut       --corpus <name|file> --key <key> --excerpt <file>
            [--fixes <file.kdl>]
            Stop showing part of a record, marking the cut [...], or show a
            word bracketed in place of another through a recorded fix. The
            record itself is never edited.

  verify    --corpus <name|file> --archive <file>
            Rebuild every entry from its archive and compare.

  import    --corpus <name|file> --from <file> --key <key> [--key <key>]...
            Copy quotations, selected options and derived statements, keys
            unchanged, from another book's corpus file, with their entries.

  books     [--root <dir>]
            List every book: its name, or - for an unnamed book, a tab, and
            the directory holding its book.toml.

  allocate  [--root <dir>]
            Replace every ?????? placeholder identifier with a fresh hex.

  theme     [--root <dir>]
            Write acta.js and acta.css into every book's theme dir.

  export    [--root <dir>]
            Write each book's requirements.json beside its book.toml, and each
            data file's JSON twin beside it where acta.kdl turns twins on.

Confidence notes are confirmed (default) or unconfirmed: an unconfirmed derived
statement is one the author has not answered, has answered in other words, or
has not seen.";

pub fn main(args: Vec<String>) -> i32 {
    let command = args.first().map(String::as_str).unwrap_or("check");
    let flags = Flags::parse(&args[args.len().min(1)..]);
    let result = match command {
        "check" => run_check(&flags),
        "find" => find(&flags),
        "add" => add(&flags),
        "derive" => derive(&flags),
        "cut" => cut(&flags),
        "verify" => verify(&flags),
        "import" => import(&flags),
        "books" => books(&flags),
        "allocate" => allocate(&flags),
        "theme" => write_theme(&flags),
        "export" => export(&flags),
        "help" | "--help" | "-h" => {
            println!("{USAGE}");
            return 0;
        }
        "--version" | "-V" => {
            println!("acta {}", env!("CARGO_PKG_VERSION"));
            return 0;
        }
        other => Err(format!("unknown command {other:?}\n\n{USAGE}")),
    };
    match result {
        Ok(()) => 0,
        Err(problem) => {
            eprintln!("acta: {problem}");
            1
        }
    }
}

fn repository(flags: &Flags) -> Result<Repository, String> {
    let start = match flags.one("root") {
        Some(root) => PathBuf::from(root),
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}"))?,
    };
    Repository::find(&start)
}

fn corpus_path(config: &Config, flags: &Flags) -> Result<PathBuf, String> {
    let given = flags.need("corpus")?;
    let dir = config.corpus_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = if given.contains('/') || given.ends_with(".kdl") {
        std::env::current_dir()
            .map_err(|e| format!("current directory: {e}"))?
            .join(&given)
    } else {
        dir.join(format!("{given}.{}", corpus::EXTENSION))
    };
    let parent = path
        .parent()
        .and_then(|p| p.canonicalize().ok())
        .unwrap_or_default();
    if dir.canonicalize().ok() != Some(parent) {
        return Err(format!(
            "{}: corpus files live directly in {}",
            path.display(),
            dir.display()
        ));
    }
    Ok(path)
}

fn run_check(flags: &Flags) -> Result<(), String> {
    let repository = repository(flags)?;
    let report = check::run(&repository)?;
    for line in report.lines {
        println!("{line}");
    }
    if repository.books.iter().any(|b| b.theme_dir().is_some()) {
        println!("theme: ok");
    }
    Ok(())
}

fn find(flags: &Flags) -> Result<(), String> {
    let path = flags.need("archive")?;
    let wanted = flags.one("grep").map(str::to_lowercase);
    let only_answers = flags.has("answers");
    let only_messages = flags.has("messages");
    let time = flags.one("time");
    let full = flags.has("full");
    for record in archive::read(&path)? {
        if time.is_some_and(|t| !record.time.starts_with(t)) {
            continue;
        }
        if only_answers && !record.is_answer() || only_messages && record.is_answer() {
            continue;
        }
        if let Some(wanted) = &wanted {
            let haystack = format!(
                "{} {} {} {}",
                record.question,
                record.text,
                record.chosen.join(" "),
                record
                    .options
                    .iter()
                    .map(|o| format!("{} {}", o.label, o.description))
                    .collect::<Vec<_>>()
                    .join(" ")
            )
            .to_lowercase();
            if !haystack.contains(wanted) {
                continue;
            }
        }
        if full {
            let entry = Entry {
                time: record.time.clone(),
                question: record.question.clone(),
                chosen: record.chosen.clone(),
                text: record.text.clone(),
                options: record.options.clone(),
                fixes: Vec::new(),
                quotes: Vec::new(),
            };
            print!(
                "{}",
                corpus::render(&corpus::Corpus {
                    entries: vec![entry],
                    derived: Vec::new(),
                })
            );
        } else {
            println!("{}", record.summary());
        }
    }
    Ok(())
}

fn add(flags: &Flags) -> Result<(), String> {
    let repository = repository(flags)?;
    let config = repository.shared();
    let corpus_path = corpus_path(config, flags)?;
    let archive_path = flags.need("archive")?;
    let time = flags.need("time")?;
    if flags.has("class") {
        return Err("acta add takes no --class: --chose records a selected option".into());
    }
    let class = if flags.all("chose").is_empty() {
        corpus::STATED
    } else {
        corpus::SELECTED
    }
    .to_string();
    let confidence = confidence(flags)?;
    let excerpt = read_text(&flags.need("excerpt")?)?;
    let fixes = match flags.one("fixes") {
        Some(path) => read_fixes(Path::new(path))?,
        None => Vec::new(),
    };

    let fresh = built(
        &archive_path,
        &time,
        flags.one("question"),
        flags.all("chose"),
    )?;
    let mut file = corpus::load(&corpus_path)?;

    let index = match file
        .entries
        .iter()
        .position(|e| corpus::same_time(&e.time, &fresh.time) && e.question == fresh.question)
    {
        Some(index) => {
            let existing = &file.entries[index];
            let mut rebuilt = fresh.clone();
            rebuilt.fixes = existing.fixes.clone();
            rebuilt.quotes = existing.quotes.clone();
            if rebuilt.chosen.is_empty() {
                rebuilt.chosen = existing.chosen.clone();
            }
            if *existing != rebuilt {
                return Err(format!(
                    "{}: the entry at {time} no longer matches the archive",
                    corpus_path.display()
                ));
            }
            index
        }
        None => {
            let (when, asked) = (fresh.time.clone(), fresh.question.clone());
            file.entries.push(fresh);
            file.entries.sort_by(|a, b| {
                a.time
                    .cmp(&b.time)
                    .then_with(|| a.question.cmp(&b.question))
            });
            file.entries
                .iter()
                .position(|e| e.time == when && e.question == asked)
                .ok_or("the new entry went missing")?
        }
    };

    for fix in fixes {
        if !file.entries[index].fixes.contains(&fix) {
            file.entries[index].fixes.push(fix);
        }
    }

    let prefix = if class == corpus::SELECTED { "O" } else { "Q" };
    let mut taken = ids::spent(&repository)?;
    let key = format!("{prefix}-{}", ids::fresh(&mut taken)?);
    let quotation = Quotation {
        key: key.clone(),
        class,
        confidence,
        excerpt,
    };
    check::quotation(
        &file.entries[index],
        &quotation,
        config.quotes.tight_em_dash,
    )
    .map_err(|problem| format!("the excerpt was not written: {problem}"))?;
    file.entries[index].quotes.push(quotation);

    corpus::save(&corpus_path, &file, &config.corpus.header)?;
    println!("{key}");
    Ok(())
}

fn built(
    archive_path: &str,
    time: &str,
    question: Option<&str>,
    chose: Vec<&str>,
) -> Result<Entry, String> {
    let mut matching: Vec<_> = archive::read(archive_path)?
        .into_iter()
        .filter(|record| record.time.starts_with(time))
        .filter(|record| question.is_none_or(|q| record.question == q))
        .collect();
    if matching.is_empty() {
        return Err(format!("{archive_path} holds nothing at {time}"));
    }
    if matching.len() > 1 {
        let listed: Vec<String> = matching.iter().map(|r| r.summary()).collect();
        return Err(format!(
            "{time} names several records; add --question to say which:\n  {}",
            listed.join("\n  ")
        ));
    }
    let record = matching.remove(0);
    let mut chosen = record.chosen;
    for label in chose {
        if !record.options.iter().any(|o| o.label == label) {
            return Err(format!(
                "--chose {label:?} is not among the options offered"
            ));
        }
        if !chosen.iter().any(|c| c == label) {
            chosen.push(label.to_string());
        }
    }
    Ok(Entry {
        time: record.time,
        question: record.question,
        chosen,
        text: record.text,
        options: record.options,
        fixes: Vec::new(),
        quotes: Vec::new(),
    })
}

fn derive(flags: &Flags) -> Result<(), String> {
    let repository = repository(flags)?;
    let config = repository.shared();
    let corpus_path = corpus_path(config, flags)?;
    let confidence = confidence(flags)?;
    let statement = read_text(&flags.need("statement")?)?;
    let chose = flags.one("chose").unwrap_or_default().to_string();
    if !flags.has("time") {
        if confidence == CONFIRMED {
            return Err(
                "a statement with no --time was never answered: record it --confidence unconfirmed"
                    .into(),
            );
        }
        if !chose.is_empty() || flags.has("question") {
            return Err("--chose and --question name an answer, which needs --time".into());
        }
        return record_derived(
            &repository,
            &corpus_path,
            corpus::Derived {
                key: String::new(),
                confidence,
                statement,
                time: String::new(),
                question: String::new(),
                chose,
                excerpt: String::new(),
            },
        );
    }
    let archive_path = flags.need("archive")?;
    let time = flags.need("time")?;

    let record = built(&archive_path, &time, flags.one("question"), Vec::new())?;
    if !chose.is_empty() && !record.chosen.contains(&chose) && !record.text.contains(&chose) {
        return Err(format!(
            "{time} records no choice of {chose:?}; it answered with {:?}",
            if record.chosen.is_empty() {
                record.text.clone()
            } else {
                record.chosen.join(" + ")
            }
        ));
    }
    if confidence == CONFIRMED
        && let Some(problem) = unread(&statement, &record.question, &chose, &record.options)
    {
        return Err(problem);
    }

    record_derived(
        &repository,
        &corpus_path,
        corpus::Derived {
            key: String::new(),
            confidence,
            statement,
            time: record.time,
            question: record.question,
            chose,
            excerpt: String::new(),
        },
    )
}

fn record_derived(
    repository: &Repository,
    corpus_path: &Path,
    mut derived: corpus::Derived,
) -> Result<(), String> {
    let mut file = corpus::load(corpus_path)?;
    let mut taken = ids::spent(repository)?;
    let key = format!("D-{}", ids::fresh(&mut taken)?);
    derived.key = key.clone();
    file.derived.push(derived);
    file.derived
        .sort_by(|a, b| a.time.cmp(&b.time).then_with(|| a.key.cmp(&b.key)));
    corpus::save(corpus_path, &file, &repository.shared().corpus.header)?;
    println!("{key}");
    Ok(())
}

/// Where the accepting answer chose an option, the statement must be that
/// option's text word for word, or the text of the question: what the author
/// read is then provable from the archive.
fn unread(statement: &str, question: &str, chose: &str, options: &[corpus::Opt]) -> Option<String> {
    let option = options.iter().find(|o| o.label == chose)?;
    let read = [option.description.as_str(), option.label.as_str(), question];
    if read.contains(&statement)
        || statement == format!("{}\n\n{}", option.label, option.description)
    {
        return None;
    }
    Some(format!(
        "the statement is not the text of option {chose:?} or of its question, so nothing shows the author read it"
    ))
}

fn cut(flags: &Flags) -> Result<(), String> {
    let repository = repository(flags)?;
    let config = repository.shared();
    let corpus_path = corpus_path(config, flags)?;
    let key = flags.need("key")?;
    let excerpt = read_text(&flags.need("excerpt")?)?;
    let mut file = corpus::load(&corpus_path)?;
    if key.starts_with("D-") {
        let derived = file
            .derived
            .iter_mut()
            .find(|d| d.key == key)
            .ok_or_else(|| format!("{}: no derived statement {key}", corpus_path.display()))?;
        check::derived_excerpt(&excerpt, &derived.statement)
            .map_err(|problem| format!("the excerpt was not written: {problem}"))?;
        derived.excerpt = excerpt;
    } else {
        let (entry, at) = file
            .entries
            .iter_mut()
            .find_map(|entry| {
                let at = entry.quotes.iter().position(|q| q.key == key)?;
                Some((entry, at))
            })
            .ok_or_else(|| {
                format!(
                    "{}: no quotation or selected option {key}",
                    corpus_path.display()
                )
            })?;
        if let Some(path) = flags.one("fixes") {
            for fix in read_fixes(Path::new(path))? {
                if !entry.fixes.contains(&fix) {
                    entry.fixes.push(fix);
                }
            }
        }
        let mut quote = entry.quotes[at].clone();
        quote.excerpt = excerpt;
        check::quotation(entry, &quote, config.quotes.tight_em_dash)
            .map_err(|problem| format!("the excerpt was not written: {problem}"))?;
        entry.quotes[at] = quote;
    }
    corpus::save(&corpus_path, &file, &config.corpus.header)?;
    println!("{key}");
    Ok(())
}

fn verify(flags: &Flags) -> Result<(), String> {
    let repository = repository(flags)?;
    let config = repository.shared();
    let corpus_path = corpus_path(config, flags)?;
    let archive_path = flags.need("archive")?;
    let file = corpus::load(&corpus_path)?;
    let records = archive::read(&archive_path)?;
    let same = |record: &archive::Record, stamp: &str, question: &str| {
        corpus::same_time(&record.time, stamp) && record.question == question
    };

    let mut problems = Vec::new();
    for entry in &file.entries {
        let stamp = entry.time.clone();
        let Some(record) = records.iter().find(|r| same(r, &stamp, &entry.question)) else {
            problems.push(format!("{stamp}: the archive holds no such record"));
            continue;
        };
        if record.text != entry.text || record.options != entry.options {
            problems.push(format!("{stamp}: the entry differs from the archive"));
        }
        for label in &record.chosen {
            if !entry.chosen.contains(label) {
                problems.push(format!(
                    "{stamp}: the archive records a choice of {label:?}"
                ));
            }
        }
        for quote in &entry.quotes {
            if let Err(problem) = check::quotation(entry, quote, config.quotes.tight_em_dash) {
                problems.push(format!("{}: {problem}", quote.key));
            }
        }
    }
    for derived in &file.derived {
        if derived.time.is_empty() {
            if derived.confidence == CONFIRMED {
                problems.push(format!(
                    "{}: confirmed, but names no answer that confirmed it",
                    derived.key
                ));
            }
            continue;
        }
        let stamp = derived.time.clone();
        let Some(record) = records.iter().find(|r| same(r, &stamp, &derived.question)) else {
            problems.push(format!(
                "{}: the archive holds no answer at {stamp} accepting it",
                derived.key
            ));
            continue;
        };
        if !derived.chose.is_empty()
            && !record.chosen.contains(&derived.chose)
            && !record.text.contains(&derived.chose)
        {
            problems.push(format!(
                "{}: the archive records no choice of {:?}",
                derived.key, derived.chose
            ));
        }
        if derived.confidence == CONFIRMED
            && let Some(problem) = unread(
                &derived.statement,
                &record.question,
                &derived.chose,
                &record.options,
            )
        {
            problems.push(format!("{}: {problem}", derived.key));
        }
    }

    if problems.is_empty() {
        println!(
            "corpus: {} entries and {} derived statements reproduce {archive_path}",
            file.entries.len(),
            file.derived.len()
        );
        return Ok(());
    }
    Err(problems.join("\n  "))
}

fn import(flags: &Flags) -> Result<(), String> {
    let repository = repository(flags)?;
    let config = repository.shared();
    let corpus_path = corpus_path(config, flags)?;
    let source_path = PathBuf::from(flags.need("from")?);
    let keys = flags.all("key");
    if keys.is_empty() {
        return Err("--key is required".into());
    }
    let source = corpus::load(&source_path)?;
    let mut file = corpus::load(&corpus_path)?;
    let taken = ids::spent(&repository)?;

    for key in &keys {
        if taken.contains(&ids::hex_of(key)) {
            return Err(format!("{key}: this book already spends its hex"));
        }
        if let Some(derived) = source.derived.iter().find(|d| d.key == *key) {
            file.derived.push(derived.clone());
            continue;
        }
        let Some(entry) = source
            .entries
            .iter()
            .find(|e| e.quotes.iter().any(|q| q.key == *key))
        else {
            return Err(format!(
                "{}: no quotation, selected option or derived statement {key}",
                source_path.display()
            ));
        };
        let quote = entry
            .quotes
            .iter()
            .find(|q| q.key == *key)
            .cloned()
            .ok_or("the quotation went missing")?;
        check::quotation(entry, &quote, config.quotes.tight_em_dash)
            .map_err(|problem| format!("{key}: {problem}"))?;
        match file
            .entries
            .iter_mut()
            .find(|e| corpus::same_time(&e.time, &entry.time) && e.question == entry.question)
        {
            Some(existing) => {
                let mut bare = entry.clone();
                bare.quotes = existing.quotes.clone();
                if *existing != bare {
                    return Err(format!(
                        "{key}: the entry at {} differs from the one already in {}",
                        entry.time,
                        corpus_path.display()
                    ));
                }
                existing.quotes.push(quote);
            }
            None => {
                let mut copied = entry.clone();
                copied.quotes = vec![quote];
                file.entries.push(copied);
            }
        }
    }

    file.entries.sort_by(|a, b| {
        a.time
            .cmp(&b.time)
            .then_with(|| a.question.cmp(&b.question))
    });
    file.derived
        .sort_by(|a, b| a.time.cmp(&b.time).then_with(|| a.key.cmp(&b.key)));
    corpus::save(&corpus_path, &file, &config.corpus.header)?;
    println!(
        "import: {} key(s) into {}",
        keys.len(),
        corpus_path.display()
    );
    Ok(())
}

fn books(flags: &Flags) -> Result<(), String> {
    let repository = repository(flags)?;
    for book in &repository.books {
        let dir = book.book_dir();
        let shown = dir.strip_prefix(&repository.root).unwrap_or(&dir);
        let shown = match shown.display().to_string() {
            empty if empty.is_empty() => ".".to_string(),
            other => other,
        };
        println!("{}\t{shown}", book.name.as_deref().unwrap_or("-"));
    }
    Ok(())
}

fn allocate(flags: &Flags) -> Result<(), String> {
    let repository = repository(flags)?;
    let count = ids::allocate(&repository)?;
    println!("allocate: {count} identifier(s) allocated");
    Ok(())
}

fn write_theme(flags: &Flags) -> Result<(), String> {
    let repository = repository(flags)?;
    let themed: Vec<&Config> = repository
        .books
        .iter()
        .filter(|book| book.theme_dir().is_some())
        .collect();
    if themed.is_empty() {
        return Err("acta.kdl sets no theme dir to write into".into());
    }
    let mut written = Vec::new();
    for book in themed {
        written.extend(theme::write(book)?);
    }
    if written.is_empty() {
        println!("theme: up to date");
    }
    for path in written {
        println!("theme: wrote {path}");
    }
    Ok(())
}

fn export(flags: &Flags) -> Result<(), String> {
    let repository = repository(flags)?;
    let twins = repository.shared().data.json;
    let mut written = 0;
    for book in &repository.books {
        if let Some(path) = crate::requirements::write(book)? {
            println!("export: wrote {}", path.display());
            written += 1;
        }
        if !twins {
            continue;
        }
        for file in crate::data::files(&book.data_dir()) {
            let twin = file.with_extension("json");
            let text = crate::data::json(&crate::data::load(&file)?);
            if std::fs::read_to_string(&twin).ok().as_deref() != Some(text.as_str()) {
                std::fs::write(&twin, text).map_err(|e| format!("{}: {e}", twin.display()))?;
                println!("export: wrote {}", twin.display());
                written += 1;
            }
        }
    }
    if written == 0 {
        println!("export: up to date");
    }
    Ok(())
}

fn confidence(flags: &Flags) -> Result<String, String> {
    let value = flags.one("confidence").unwrap_or("confirmed").to_string();
    if !CONFIDENCES.contains(&value.as_str()) {
        return Err(format!("--confidence is one of {}", CONFIDENCES.join(", ")));
    }
    Ok(value)
}

fn read_text(path: &str) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(text.strip_suffix('\n').unwrap_or(&text).to_string())
}

fn read_fixes(path: &Path) -> Result<Vec<Fix>, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let origin = path.display().to_string();
    let doc = crate::kdl_io::parse(&raw, &origin)?;
    doc.nodes()
        .iter()
        .map(|node| match crate::kdl_io::name(node) {
            "fix" => corpus::fix(node),
            other => Err(format!(
                "{origin}: unknown node {other:?}; a fix file holds fix nodes"
            )),
        })
        .collect()
}

struct Flags(BTreeMap<String, Vec<String>>);

impl Flags {
    fn parse(args: &[String]) -> Flags {
        let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut i = 0;
        while i < args.len() {
            if let Some(name) = args[i].strip_prefix("--") {
                match args.get(i + 1).filter(|v| !v.starts_with("--")) {
                    Some(value) => {
                        map.entry(name.to_string()).or_default().push(value.clone());
                        i += 2;
                    }
                    None => {
                        map.entry(name.to_string()).or_default();
                        i += 1;
                    }
                }
                continue;
            }
            i += 1;
        }
        Flags(map)
    }

    fn one(&self, name: &str) -> Option<&str> {
        self.0.get(name)?.first().map(String::as_str)
    }

    fn all(&self, name: &str) -> Vec<&str> {
        self.0
            .get(name)
            .map(|values| values.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    fn need(&self, name: &str) -> Result<String, String> {
        self.one(name)
            .map(str::to_string)
            .ok_or_else(|| format!("--{name} is required\n\n{USAGE}"))
    }
}
