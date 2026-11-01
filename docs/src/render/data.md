<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Data layer

An enumeration lives in one data file that the book renders, so it is never
typed into a chapter twice.

{{#option O-f785ab}}

```kdl
title "Retired identifiers"
description "Every identifier removed from the book."
provenance O-c27f52
columns identifier replaced
headers "Identifier" "Replaced by"
entry identifier="RK-format-0a1b2c" replaced="RK-format-0a1b2d"
entry {
    identifier "RK-format-0a1b2e"
    replaced "RK-format-0a1b2f" "RK-format-0a1b30"
}
```

## Data files

{{#option O-ee0f6c}}

{{#quote Q-247683}}

{{#derived D-bae2f0}}

**A-data-e55767** — A data file is `<name>.kdl` in the data directory `acta.kdl`
names. `columns` names each row's keys in display order, and each `entry` is a
row. `title`, `description` and `headers` are optional, and `headers` defaults
to `columns`.

**A-data-376cd7** — A row's value is a property where it is short, or a child
node whose arguments are the value where it is long or a list. A child with one
argument is a single value unless it is marked `(list)`, so a one-item list
stays a list.

**A-data-18342a** — Values keep their KDL types: strings, integers, floats,
booleans and `#null`.

{{#derived D-4daec6}}

**A-data-808f8f** — Every data file carries a `provenance` node naming, as its
only argument, the corpus key the enumeration rests on: `Q-` or `O-` for a
decision quoted, `D-` for one derived. The table renders with that provenance
between its description and its rows.

{{#derived D-4daec6}}

{{#quote Q-0af705}}

{{#option O-500aca}}

**A-data-259d62** — A cell renders as written, with `|` escaped and line breaks
joined. A list renders with its items separated by middle dots (` · `). A cell
is authored markdown rather than quoted text, so angle brackets belong in
backticks.

{{#option O-38fd1d}}

**A-data-10f65b** — The retired list may sit in the data directory without a
`provenance` node; every other data file needs one. This book's retired list
carries one and renders in [Retired identifiers](../reference/retired.md).

## JSON twins for Nix

{{#option O-25bce9}}

Nix parses TOML and JSON natively and KDL not at all, so a book whose data layer
Nix reads keeps a JSON twin of each data file.

**A-data-fea677** — Where `data` → `json` is on, `acta export` writes
`<name>.json` beside each data file: its title, description, columns and
headers, `provenance` as `{"key": …}`, and its rows under `entry`, each value
in its own JSON type and each list as an array. `acta check` refuses a twin that
differs from its source, a missing twin, and a twin with no source.

{{#option O-2280a7}}

**A-data-25f2a7** — A twin carries no SPDX header, because JSON has no
comments. It is generated, marked `linguist-generated`, and licensed as the KDL
file it comes from, which does carry one.

For a data layer migrated from Nihil's TOML, each twin is the same value Nix's
`builtins.fromTOML` returned for the original, so a module switches to
`builtins.fromJSON` and nothing else.

## The requirement list

{{#quote Q-c5d370}}

{{#option O-33caa1}}

{{#derived D-d12dbf}}

An implementation can differ from the book it implements. A list of the book's
requirements that an implementation's CI reads lets that CI fail on a
requirement nothing checks, not only on a check that fails.

**A-data-5d0248** — `acta export` writes each book's requirements to
`requirements.json`, in the directory holding its `book.toml`: the book's name,
and for every requirement its identifier, its statement as the index shows it,
its chapter, and the check that covers it.

{{#derived D-efdcd8}}

{{#quote Q-cbe5c8}}

{{#derived D-8e2563}}

{{#derived D-4831dd}}

{{#derived D-f0578c}}

**A-data-f54282** — A requirement's check is `null` until the book's
conformance checks exist to name.

**A-data-92c6ef** — Commitments are not listed: a commitment is something the
project sets out, not something an implementation does.

**A-data-478be6** — `acta check` refuses a requirement list that is missing, or
that differs from what the book defines.

**A-data-b70eb3** — A requirement list carries no SPDX header, because JSON has
no comments. It is generated, marked `linguist-generated`, and licensed as the
book it lists.
