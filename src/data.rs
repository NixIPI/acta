/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

//! Data files: one enumeration per KDL file, rendered as a table and, where a
//! book asks for it, mirrored as JSON for Nix to read.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kdl::{KdlNode, KdlValue};

use crate::kdl_io::{self, literal};

pub const EXTENSION: &str = "kdl";

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Integer(i128),
    Float(f64),
    Bool(bool),
    Null,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    One(Value),
    List(Vec<Value>),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DataFile {
    pub title: Option<String>,
    pub description: Option<String>,
    pub provenance: Option<String>,
    pub columns: Vec<String>,
    pub headers: Option<Vec<String>>,
    pub rows: Vec<BTreeMap<String, Cell>>,
}

impl Value {
    fn from_kdl(value: &KdlValue) -> Value {
        match value {
            KdlValue::String(s) => Value::String(s.clone()),
            KdlValue::Integer(i) => Value::Integer(*i),
            KdlValue::Float(f) => Value::Float(*f),
            KdlValue::Bool(b) => Value::Bool(*b),
            KdlValue::Null => Value::Null,
        }
    }

    pub fn shown(&self) -> String {
        match self {
            Value::String(s) => s.clone(),
            Value::Integer(i) => i.to_string(),
            Value::Float(f) => f.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Null => String::new(),
        }
    }

    fn kdl(&self, indent: &str) -> String {
        match self {
            Value::String(s) => literal(s, indent),
            Value::Integer(i) => i.to_string(),
            Value::Float(f) if f.is_nan() => "#nan".into(),
            Value::Float(f) if f.is_infinite() => if *f > 0.0 { "#inf" } else { "#-inf" }.into(),
            Value::Float(f) if f.fract() == 0.0 => format!("{f:.1}"),
            Value::Float(f) => f.to_string(),
            Value::Bool(b) => format!("#{b}"),
            Value::Null => "#null".into(),
        }
    }

    fn json(&self) -> serde_json::Value {
        match self {
            Value::String(s) => serde_json::Value::String(s.clone()),
            Value::Integer(i) => match i64::try_from(*i) {
                Ok(i) => serde_json::Value::from(i),
                Err(_) => serde_json::Value::String(i.to_string()),
            },
            Value::Float(f) => serde_json::Number::from_f64(*f)
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::Null),
            Value::Bool(b) => serde_json::Value::Bool(*b),
            Value::Null => serde_json::Value::Null,
        }
    }
}

impl Cell {
    pub fn values(&self) -> &[Value] {
        match self {
            Cell::One(value) => std::slice::from_ref(value),
            Cell::List(values) => values,
        }
    }

    pub fn first_string(&self) -> Option<&str> {
        match self.values().first() {
            Some(Value::String(s)) => Some(s),
            _ => None,
        }
    }
}

pub fn load(path: &Path) -> Result<DataFile, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&raw, &path.display().to_string())
}

pub fn parse(raw: &str, origin: &str) -> Result<DataFile, String> {
    let doc = kdl_io::parse(raw, origin)?;
    let mut data = DataFile::default();
    for node in doc.nodes() {
        node_into(node, &mut data).map_err(|e| format!("{origin}: {e}"))?;
    }
    if data.columns.is_empty() {
        return Err(format!("{origin}: no columns"));
    }
    if let Some(headers) = &data.headers
        && headers.len() != data.columns.len()
    {
        return Err(format!("{origin}: headers and columns differ in length"));
    }
    Ok(data)
}

fn node_into(node: &KdlNode, data: &mut DataFile) -> Result<(), String> {
    match kdl_io::name(node) {
        "title" => data.title = Some(kdl_io::one_string(node)?),
        "description" => data.description = Some(kdl_io::one_string(node)?),
        "provenance" => {
            if kdl_io::props(node).next().is_some() || !kdl_io::children(node).is_empty() {
                return Err(
                    "provenance names a corpus key and nothing else; its class, confidence and words belong to the corpus".into(),
                );
            }
            data.provenance = Some(kdl_io::one_string(node)?);
        }
        "columns" => data.columns = kdl_io::strings(node)?,
        "headers" => data.headers = Some(kdl_io::strings(node)?),
        "entry" => {
            if kdl_io::args(node).next().is_some() {
                return Err("entry: takes properties and children, not arguments".into());
            }
            let mut row: BTreeMap<String, Cell> = BTreeMap::new();
            for (key, value) in kdl_io::props(node) {
                row.insert(key.to_string(), Cell::One(Value::from_kdl(value)));
            }
            for child in kdl_io::children(node) {
                let values: Vec<Value> = kdl_io::args(child).map(Value::from_kdl).collect();
                let list = child.ty().is_some_and(|t| t.value() == "list") || values.len() != 1;
                let cell = if list {
                    Cell::List(values)
                } else {
                    Cell::One(values.into_iter().next().unwrap_or(Value::Null))
                };
                row.insert(kdl_io::name(child).to_string(), cell);
            }
            data.rows.push(row);
        }
        other => return Err(format!("unknown node {other:?}")),
    }
    Ok(())
}

/// Short scalars as properties; long scalars and lists as children, with a
/// one-item list marked `(list)` so it does not read back as a scalar.
pub fn render(data: &DataFile) -> String {
    let mut out = String::new();
    if let Some(title) = &data.title {
        out.push_str(&format!("title {}\n", literal(title, "")));
    }
    if let Some(description) = &data.description {
        out.push_str(&format!("description {}\n", literal(description, "")));
    }
    if let Some(key) = &data.provenance {
        out.push_str(&format!("provenance {}\n", kdl_io::word(key)));
    }
    let words = |values: &[String]| {
        values
            .iter()
            .map(|v| kdl_io::word(v))
            .collect::<Vec<_>>()
            .join(" ")
    };
    out.push_str(&format!("columns {}\n", words(&data.columns)));
    if let Some(headers) = &data.headers {
        let headers: Vec<String> = headers.iter().map(|h| literal(h, "")).collect();
        out.push_str(&format!("headers {}\n", headers.join(" ")));
    }
    let short = |cell: &Cell| match cell {
        Cell::One(Value::String(s)) => s.len() <= 48 && !s.contains('\n'),
        Cell::One(_) => true,
        Cell::List(_) => false,
    };
    for row in &data.rows {
        let mut line = String::from("entry");
        for (key, cell) in row.iter().filter(|(_, c)| short(c)) {
            line.push_str(&format!(
                " {}={}",
                kdl_io::word(key),
                cell.values()[0].kdl("")
            ));
        }
        let long: Vec<_> = row.iter().filter(|(_, c)| !short(c)).collect();
        if long.is_empty() {
            out.push_str(&format!("{line}\n"));
            continue;
        }
        out.push_str(&format!("{line} {{\n"));
        for (key, cell) in long {
            let mark = match cell {
                Cell::List(values) if values.len() == 1 => "(list)",
                _ => "",
            };
            let values: Vec<String> = cell.values().iter().map(|v| v.kdl("    ")).collect();
            let gap = if values.is_empty() { "" } else { " " };
            out.push_str(&format!(
                "    {mark}{}{gap}{}\n",
                kdl_io::word(key),
                values.join(" ")
            ));
        }
        out.push_str("}\n");
    }
    out
}

/// The JSON twin: the same shape Nihil's TOML data files had, for
/// `builtins.fromJSON`.
pub fn json(data: &DataFile) -> String {
    let mut object = serde_json::Map::new();
    if let Some(title) = &data.title {
        object.insert("title".into(), title.clone().into());
    }
    if let Some(description) = &data.description {
        object.insert("description".into(), description.clone().into());
    }
    if let Some(key) = &data.provenance {
        object.insert("provenance".into(), serde_json::json!({ "key": key }));
    }
    object.insert("columns".into(), data.columns.clone().into());
    if let Some(headers) = &data.headers {
        object.insert("headers".into(), headers.clone().into());
    }
    let rows: Vec<serde_json::Value> = data
        .rows
        .iter()
        .map(|row| {
            let cells: serde_json::Map<String, serde_json::Value> = row
                .iter()
                .map(|(key, cell)| {
                    let value = match cell {
                        Cell::One(value) => value.json(),
                        Cell::List(values) => values.iter().map(Value::json).collect(),
                    };
                    (key.clone(), value)
                })
                .collect();
            serde_json::Value::Object(cells)
        })
        .collect();
    object.insert("entry".into(), rows.into());
    let mut text = serde_json::to_string_pretty(&serde_json::Value::Object(object))
        .unwrap_or_else(|_| "{}".into());
    text.push('\n');
    text
}

/// Every data file in `dir`, sorted.
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|listing| listing.flatten().map(|item| item.path()).collect())
        .unwrap_or_default();
    files.retain(|f| f.extension().and_then(|e| e.to_str()) == Some(EXTENSION));
    files.sort();
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> DataFile {
        let mut row = BTreeMap::new();
        row.insert("name".to_string(), Cell::One(Value::String("short".into())));
        row.insert("limit".to_string(), Cell::One(Value::Integer(64)));
        row.insert("ratio".to_string(), Cell::One(Value::Float(2.0)));
        row.insert("on".to_string(), Cell::One(Value::Bool(true)));
        row.insert(
            "tags".to_string(),
            Cell::List(vec![Value::String("a".into()), Value::String("b".into())]),
        );
        row.insert(
            "one".to_string(),
            Cell::List(vec![Value::String("only".into())]),
        );
        row.insert("none".to_string(), Cell::List(Vec::new()));
        row.insert(
            "note".to_string(),
            Cell::One(Value::String(
                "a long note that runs well past forty-eight characters".into(),
            )),
        );
        DataFile {
            title: Some("Things".into()),
            description: None,
            provenance: Some("O-0a1b2c".into()),
            columns: vec!["name".into(), "tags".into(), "note".into()],
            headers: Some(vec!["Name".into(), "Tags".into(), "Note".into()]),
            rows: vec![row],
        }
    }

    #[test]
    fn a_table_round_trips_with_its_types() {
        let data = sample();
        let rendered = render(&data);
        assert_eq!(parse(&rendered, "t").unwrap(), data, "{rendered}");
    }

    #[test]
    fn the_json_twin_keeps_types_and_lists() {
        let json: serde_json::Value = serde_json::from_str(&json(&sample())).unwrap();
        let row = &json["entry"][0];
        assert_eq!(row["limit"], 64);
        assert_eq!(row["on"], true);
        assert_eq!(row["one"], serde_json::json!(["only"]));
        assert_eq!(row["none"], serde_json::json!([]));
        assert_eq!(json["provenance"]["key"], "O-0a1b2c");
    }

    #[test]
    fn provenance_carries_only_a_key() {
        assert!(parse("columns a\nprovenance Q-0a1b2c class=Stated", "t").is_err());
        assert!(parse("columns a\nprovenance Q-0a1b2c { quote \"x\"; }", "t").is_err());
    }
}
