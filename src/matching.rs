/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! Checking an excerpt against the entry it was taken from: every cut marked
//! `[...]`, every replaced word recorded as a fix, nothing else changed.

use crate::corpus::{Entry, Fix, Quotation};

/// The texts a quotation may be drawn from: the author's words for Stated; an
/// option they picked for Selected, as label and description together or
/// either alone.
pub fn sources(entry: &Entry, quote: &Quotation) -> Result<Vec<String>, String> {
    match quote.class.as_str() {
        "Stated" => {
            if entry.text.is_empty() {
                return Err("Stated, but the entry holds no words of the author's".into());
            }
            Ok(vec![entry.text.clone()])
        }
        "Selected" => {
            if entry.chosen.is_empty() {
                return Err("Selected, but the entry records no chosen option".into());
            }
            let mut out = Vec::new();
            for label in &entry.chosen {
                let Some(option) = entry.options.iter().find(|o| &o.label == label) else {
                    return Err(format!("chosen option {label:?} is not among the options"));
                };
                if option.description.is_empty() {
                    out.push(option.label.clone());
                } else {
                    out.push(format!("{}\n\n{}", option.label, option.description));
                    out.push(option.description.clone());
                    out.push(option.label.clone());
                }
            }
            Ok(out)
        }
        other => Err(format!("unknown provenance class {other:?}")),
    }
}

/// Apply the fixes found in `text`. A fix found twice names no single place.
pub fn apply(text: &str, fixes: &[Fix]) -> Result<String, String> {
    let mut out = text.to_string();
    for fix in fixes {
        match out.matches(&fix.from).count() {
            0 => continue,
            1 => out = out.replace(&fix.from, &fix.to),
            n => {
                return Err(format!(
                    "fix {:?} appears {n} times; it must name one place",
                    fix.from
                ));
            }
        }
    }
    Ok(out)
}

pub fn fix_applies(entry: &Entry, fix: &Fix) -> bool {
    let mut texts = vec![entry.text.clone()];
    for option in &entry.options {
        texts.push(option.label.clone());
        texts.push(option.description.clone());
    }
    texts.iter().any(|text| text.contains(&fix.from))
}

pub fn check(excerpt: &str, source: &str) -> Result<(), String> {
    let tokens = tokenize(excerpt);
    let mut furthest = 0usize;
    if walk(&tokens, 0, source, 0, false, false, &mut furthest) {
        return Ok(());
    }
    Err(format!(
        "excerpt does not match its entry; it parts company around {:?}",
        context(source, furthest)
    ))
}

#[derive(Debug)]
enum Token {
    Literal(String),
    /// `[...]`: any amount of removed text.
    Elision,
    /// Any other bracket: the entry's own text, or inserted words.
    Bracket(String),
}

fn tokenize(excerpt: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut literal = String::new();
    let chars: Vec<char> = excerpt.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '['
            && let Some(end) = (i + 1..chars.len()).find(|&j| chars[j] == ']')
        {
            let inner: String = chars[i..=end].iter().collect();
            if !literal.is_empty() {
                tokens.push(Token::Literal(std::mem::take(&mut literal)));
            }
            tokens.push(if inner == "[...]" {
                Token::Elision
            } else {
                Token::Bracket(inner)
            });
            i = end + 1;
            continue;
        }
        literal.push(chars[i]);
        i += 1;
    }
    if !literal.is_empty() {
        tokens.push(Token::Literal(literal));
    }
    tokens
}

/// `skip`: an elision lets the next literal start further on.
/// `slack`: an insertion may have brought a space the entry never had.
fn walk(
    tokens: &[Token],
    index: usize,
    source: &str,
    pos: usize,
    skip: bool,
    slack: bool,
    furthest: &mut usize,
) -> bool {
    *furthest = (*furthest).max(pos);
    let Some(token) = tokens.get(index) else {
        return pos == source.len() || skip;
    };

    match token {
        Token::Elision => walk(tokens, index + 1, source, pos, true, slack, furthest),

        Token::Bracket(text) => {
            let literal = if skip {
                source[pos..]
                    .find(text.as_str())
                    .map(|at| pos + at + text.len())
            } else if source[pos..].starts_with(text.as_str()) {
                Some(pos + text.len())
            } else {
                None
            };
            if let Some(next) = literal
                && walk(tokens, index + 1, source, next, false, false, furthest)
            {
                return true;
            }
            walk(tokens, index + 1, source, pos, skip, true, furthest)
        }

        Token::Literal(text) => {
            let beside_mark = matches!(
                tokens.get(index + 1),
                Some(Token::Bracket(_)) | Some(Token::Elision)
            );
            let after_mark = index > 0
                && matches!(
                    tokens.get(index - 1),
                    Some(Token::Bracket(_)) | Some(Token::Elision)
                );
            if text.trim().is_empty() && (beside_mark || after_mark) {
                return walk(tokens, index + 1, source, pos, skip, slack, furthest);
            }
            let mut wanted = vec![text.clone()];
            if slack || skip {
                wanted.push(text.trim_start().to_string());
            }
            if beside_mark {
                wanted.push(text.trim_end().to_string());
                if slack || skip {
                    wanted.push(text.trim().to_string());
                }
            }

            for want in wanted {
                if want.is_empty() {
                    continue;
                }
                let starts: Vec<usize> = if skip {
                    source[pos..]
                        .match_indices(&want)
                        .map(|(at, _)| pos + at)
                        .collect()
                } else {
                    let mut at = Vec::new();
                    if source[pos..].starts_with(&want) {
                        at.push(pos);
                    } else if slack {
                        let gap = source[pos..].len() - source[pos..].trim_start().len();
                        if gap > 0 && source[pos + gap..].starts_with(&want) {
                            at.push(pos + gap);
                        }
                    }
                    at
                };
                for start in starts {
                    if walk(
                        tokens,
                        index + 1,
                        source,
                        start + want.len(),
                        false,
                        false,
                        furthest,
                    ) {
                        return true;
                    }
                }
            }
            false
        }
    }
}

fn context(source: &str, pos: usize) -> String {
    let pos = pos.min(source.len());
    let start = source[..pos]
        .char_indices()
        .rev()
        .nth(30)
        .map(|(at, _)| at)
        .unwrap_or(0);
    let end = source[pos..]
        .char_indices()
        .nth(40)
        .map(|(at, _)| pos + at)
        .unwrap_or(source.len());
    source[start..end].replace('\n', " ")
}

/// A spaced em dash. A dash at a line boundary is wrapping, not spacing.
pub fn spaced_em_dash(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let spaced = |c: Option<&char>| matches!(c, Some(c) if *c == '\t' || (c.is_whitespace() && *c != '\n' && *c != '\r'));
    for (i, c) in chars.iter().enumerate() {
        if *c != '\u{2014}' {
            continue;
        }
        let before = if i > 0 { chars.get(i - 1) } else { None };
        if spaced(before) || spaced(chars.get(i + 1)) {
            let from = i.saturating_sub(30);
            let to = (i + 30).min(chars.len());
            return Some(
                chars[from..to]
                    .iter()
                    .collect::<String>()
                    .replace('\n', " "),
            );
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "Option 1. If I want to see btop, I ssh then btop. I can never tell if GameMode does anything anyway.";

    #[test]
    fn whole_text_matches() {
        assert!(check(SOURCE, SOURCE).is_ok());
    }

    #[test]
    fn every_cut_is_marked() {
        assert!(
            check(
                "[...] If I want to see btop, I ssh then btop. [...]",
                SOURCE
            )
            .is_ok()
        );
        assert!(check("If I want to see btop, I ssh then btop.", SOURCE).is_err());
        assert!(check("Option 1. If I want to see btop, I ssh then btop.", SOURCE).is_err());
        assert!(check("Option 1. [...] anyway.", SOURCE).is_ok());
    }

    #[test]
    fn words_cannot_change() {
        assert!(check("Option 1. If I want to view btop, [...]", SOURCE).is_err());
    }

    #[test]
    fn insertions_cover_nothing() {
        let source = "should be allow by default but can be set to deny";
        assert!(check("should be [set to] allow by default [...]", source).is_ok());
        assert!(check("[It] should be allow by default [...]", source).is_ok());
    }

    #[test]
    fn a_bracket_may_be_the_entrys_own_text() {
        let source = "pick [X] here";
        assert!(check("pick [X] here", source).is_ok());
    }

    #[test]
    fn space_between_marks_covers_nothing() {
        let source = "Q#9: C\n\nYes to the 3.";
        assert!(check("Q#9: C [, the counter prefix] [...]", source).is_ok());
        let source = "> quoted\n\nyes";
        assert!(check("[...] yes [, add discovery]", source).is_ok());
        assert!(check("[...] [Add discovery:] yes", source).is_ok());
    }

    #[test]
    fn fixes_name_one_place() {
        let fix = Fix {
            from: "teh".into(),
            to: "the".into(),
        };
        assert_eq!(
            apply("teh cat", std::slice::from_ref(&fix)).unwrap(),
            "the cat"
        );
        assert!(apply("teh cat and teh dog", &[fix]).is_err());
    }

    #[test]
    fn replaced_words_need_a_fix() {
        let fix = Fix {
            from: "programs".into(),
            to: "[services.desktopManager]".into(),
        };
        let source = "set programs here";
        let fixed = apply(source, &[fix]).unwrap();
        assert!(check("set [services.desktopManager] here", &fixed).is_ok());
        assert!(check("set [services.desktopManager] here", source).is_err());
    }

    #[test]
    fn spaced_dashes_are_found() {
        assert!(spaced_em_dash("tight—dash").is_none());
        assert!(spaced_em_dash("spaced — dash").is_some());
        assert!(spaced_em_dash("half —dash").is_some());
        assert!(spaced_em_dash("wrapped\n—dash").is_none());
        assert!(spaced_em_dash("— leading").is_some());
    }
}
