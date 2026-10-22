/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! Claude Code session archives (`.jsonl`): the author's messages and the
//! answers they gave to questions, and nothing else.

use serde_json::Value;

use crate::corpus::Opt;

#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub time: String,
    pub question: String,
    pub chosen: Vec<String>,
    pub text: String,
    pub options: Vec<Opt>,
}

impl Record {
    pub fn is_answer(&self) -> bool {
        !self.question.is_empty()
    }

    pub fn summary(&self) -> String {
        let source = if self.is_answer() {
            format!("answer to {:?}", trim(&self.question, 60))
        } else {
            "message".to_string()
        };
        let said = if self.text.is_empty() {
            format!("picked {}", self.chosen.join(" + "))
        } else {
            trim(&self.text, 80)
        };
        format!("{}  {source}  {said}", self.time)
    }
}

fn trim(text: &str, width: usize) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c == '\n' { ' ' } else { c })
        .collect();
    if flat.chars().count() <= width {
        flat
    } else {
        let head: String = flat.chars().take(width).collect();
        format!("{head}…")
    }
}

pub fn read(path: &str) -> Result<Vec<Record>, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(parse(&raw))
}

pub fn parse(raw: &str) -> Vec<Record> {
    let mut records = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // A live archive may end in a partly written line.
        let Ok(item) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let flag = |name: &str| item.get(name).and_then(Value::as_bool) == Some(true);
        // A compaction summary is the assistant's writing, delivered as a
        // user line.
        if flag("isMeta") || flag("isCompactSummary") || flag("isVisibleInTranscriptOnly") {
            continue;
        }
        let Some(time) = item.get("timestamp").and_then(Value::as_str) else {
            continue;
        };
        match item.get("type").and_then(Value::as_str) {
            Some("user") => {}
            Some("attachment") => {
                if let Some(text) = queued(&item) {
                    records.push(Record {
                        time: time.to_string(),
                        question: String::new(),
                        chosen: Vec::new(),
                        text,
                        options: Vec::new(),
                    });
                }
                continue;
            }
            _ => continue,
        }
        if let Some(result) = item.get("toolUseResult") {
            records.extend(answers(time, result));
            continue;
        }
        if let Some(text) = message(&item) {
            records.push(Record {
                time: time.to_string(),
                question: String::new(),
                chosen: Vec::new(),
                text,
                options: Vec::new(),
            });
        }
    }
    records
}

/// A message the author typed while the assistant was working, delivered into
/// the running turn.
fn queued(item: &Value) -> Option<String> {
    let attachment = item.get("attachment")?;
    if attachment.get("type").and_then(Value::as_str) != Some("queued_command")
        || attachment.get("commandMode").and_then(Value::as_str) != Some("prompt")
        || attachment
            .get("origin")
            .and_then(|o| o.get("kind"))
            .and_then(Value::as_str)
            != Some("human")
    {
        return None;
    }
    let text = attachment.get("prompt")?.as_str()?.to_string();
    if text.trim().is_empty() || harness(text.trim()) {
        return None;
    }
    Some(text)
}

fn message(item: &Value) -> Option<String> {
    let content = item.get("message")?.get("content")?;
    let text = match content {
        Value::String(text) => text.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|block| block.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => return None,
    };
    let trimmed = text.trim();
    if trimmed.is_empty() || harness(trimmed) {
        return None;
    }
    Some(text)
}

fn harness(text: &str) -> bool {
    text.starts_with("<command-name>")
        || text.starts_with("<local-command-stdout>")
        || text.starts_with("<local-command-caveat>")
        || text.starts_with("<task-notification>")
        || text.starts_with("<system-reminder>")
        || text.starts_with("[Request interrupted by user")
        || slash_command(text)
}

/// `/compact`, `/plugin:skill args`: a command for the harness, not a message.
/// A path such as `/home/…` is not one.
fn slash_command(text: &str) -> bool {
    let first = text.split_whitespace().next().unwrap_or_default();
    first.len() > 1
        && first.starts_with('/')
        && first[1..]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_:".contains(c))
}

/// One record per question answered; a skipped question decided nothing.
fn answers(time: &str, result: &Value) -> Vec<Record> {
    let (Some(questions), Some(answers)) = (
        result.get("questions").and_then(Value::as_array),
        result.get("answers").and_then(Value::as_object),
    ) else {
        return Vec::new();
    };

    let mut records = Vec::new();
    for question in questions {
        let Some(asked) = question.get("question").and_then(Value::as_str) else {
            continue;
        };
        let Some(answer) = answers.get(asked) else {
            continue;
        };
        let offered: Vec<(String, Opt)> = question
            .get("options")
            .and_then(Value::as_array)
            .map(|options| options.iter().map(option).collect())
            .unwrap_or_default();

        let given: Vec<String> = match answer {
            Value::String(text) if text.starts_with("[User did not answer") => continue,
            Value::String(text) => split(text, &offered),
            Value::Array(items) => items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect(),
            _ => continue,
        };

        let mut chosen = Vec::new();
        let mut typed = Vec::new();
        for value in given {
            match offered.iter().find(|(label, _)| *label == value) {
                Some((_, option)) => chosen.push(option.label.clone()),
                None => typed.push(value),
            }
        }

        records.push(Record {
            time: time.to_string(),
            question: asked.to_string(),
            chosen,
            text: typed.join("\n\n"),
            options: offered.into_iter().map(|(_, option)| option).collect(),
        });
    }
    records
}

/// A multi-select answer arrives as one comma-joined string. It is split only
/// where every part is an offered label or the leftover typed text.
fn split(text: &str, offered: &[(String, Opt)]) -> Vec<String> {
    if offered.iter().any(|(label, _)| label == text) {
        return vec![text.to_string()];
    }
    let mut labels: Vec<&str> = offered.iter().map(|(label, _)| label.as_str()).collect();
    labels.sort_by_key(|label| std::cmp::Reverse(label.len()));
    let mut found = Vec::new();
    let mut rest = text;
    'outer: loop {
        for label in &labels {
            if let Some(after) = rest.strip_suffix(label) {
                let before = after.strip_suffix(',').unwrap_or(after);
                if before.len() == after.len() && !before.is_empty() {
                    continue;
                }
                found.push(label.to_string());
                rest = before;
                if rest.is_empty() {
                    break 'outer;
                }
                continue 'outer;
            }
        }
        break;
    }
    if found.is_empty() {
        return vec![text.to_string()];
    }
    found.reverse();
    if !rest.is_empty() {
        found.insert(0, rest.to_string());
    }
    found
}

fn option(value: &Value) -> (String, Opt) {
    let field = |name: &str| {
        value
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let offered = field("label");
    let mut label = offered.clone();
    let mut description = field("description");
    let mut recommended = false;

    // Only the bare tag is lifted out. "(Recommended for v1)" is reasoning and
    // stays in the text.
    if let Some(rest) = description.strip_prefix("(Recommended) ") {
        description = rest.to_string();
        recommended = true;
    } else if let Some(rest) = label.strip_suffix(" (Recommended)") {
        label = rest.to_string();
        recommended = true;
    } else if description.starts_with("(Recommended") {
        recommended = true;
    }

    (
        offered,
        Opt {
            label,
            description,
            preview: field("preview"),
            recommended,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(value: serde_json::Value) -> String {
        format!("{value}\n")
    }

    #[test]
    fn messages_and_answers() {
        let mut raw = String::new();
        raw += &line(serde_json::json!({
            "type": "user", "timestamp": "2026-10-20T01:00:00.000Z",
            "message": {"content": "keep it small"}
        }));
        raw += &line(serde_json::json!({
            "type": "user", "timestamp": "2026-10-20T01:00:01.000Z",
            "message": {"content": "<command-name>/compact</command-name>"}
        }));
        raw += &line(serde_json::json!({
            "type": "assistant", "timestamp": "2026-10-20T01:00:02.000Z",
            "message": {"content": "not the author"}
        }));
        raw += &line(serde_json::json!({
            "type": "user", "timestamp": "2026-10-20T01:00:03.000Z",
            "toolUseResult": {
                "questions": [{
                    "question": "Which?",
                    "options": [
                        {"label": "A (Recommended)", "description": "first"},
                        {"label": "B", "description": "(Recommended for v1) second"}
                    ]
                }, {
                    "question": "Skipped?",
                    "options": [{"label": "C", "description": ""}]
                }],
                "answers": {"Which?": "A (Recommended)"}
            }
        }));
        raw += "{\"type\": \"user\", \"trunc";

        let records = parse(&raw);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].text, "keep it small");
        assert!(!records[0].is_answer());
        assert_eq!(records[1].chosen, vec!["A"]);
        assert!(records[1].options[0].recommended);
        assert!(records[1].options[1].recommended);
        assert_eq!(
            records[1].options[1].description,
            "(Recommended for v1) second"
        );
    }

    #[test]
    fn slash_commands_are_not_messages() {
        assert!(slash_command("/compact"));
        assert!(slash_command("/code-review high"));
        assert!(!slash_command("/home/jaxxen/archives/a.jsonl"));
        assert!(!slash_command("/ is a slash"));
        assert!(!slash_command("keep it small"));
    }

    #[test]
    fn harness_lines_are_not_the_author() {
        let mut raw = String::new();
        raw += &line(serde_json::json!({
            "type": "user", "timestamp": "2026-10-20T01:00:00.000Z",
            "isCompactSummary": true, "isVisibleInTranscriptOnly": true,
            "message": {"content": "This session is being continued..."}
        }));
        raw += &line(serde_json::json!({
            "type": "user", "timestamp": "2026-10-20T01:00:01.000Z",
            "toolUseResult": {
                "questions": [{"question": "Which?", "options": [{"label": "A", "description": ""}]}],
                "answers": {"Which?": "[User did not answer this question — they sent a message instead.]"}
            }
        }));
        raw += &line(serde_json::json!({
            "type": "attachment", "timestamp": "2026-10-20T01:00:02.000Z",
            "attachment": {"type": "queued_command", "commandMode": "prompt",
                           "origin": {"kind": "human"}, "prompt": "typed mid-turn"}
        }));
        raw += &line(serde_json::json!({
            "type": "queue-operation", "operation": "enqueue",
            "timestamp": "2026-10-20T01:00:02.000Z", "content": "typed mid-turn"
        }));
        let records = parse(&raw);
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].text, "typed mid-turn");
        assert!(!records[0].is_answer());
    }

    #[test]
    fn multi_select_answers_split_on_labels() {
        let offered: Vec<(String, Opt)> = ["Quote preprocessor", "Data layer"]
            .iter()
            .map(|label| {
                (
                    label.to_string(),
                    Opt {
                        label: label.to_string(),
                        description: String::new(),
                        preview: String::new(),
                        recommended: false,
                    },
                )
            })
            .collect();
        assert_eq!(
            split(
                "The whole thing, later.,Quote preprocessor,Data layer",
                &offered
            ),
            vec![
                "The whole thing, later.",
                "Quote preprocessor",
                "Data layer"
            ]
        );
        assert_eq!(split("Data layer", &offered), vec!["Data layer"]);
        assert_eq!(split("no, thanks", &offered), vec!["no, thanks"]);
    }
}
