<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# CLAUDE.md

Rules for any Claude working in this repository, assuming no prior context.
Read this file completely before taking any action.

## What Acta is

Acta, the tooling that lets a specification quote the decisions it rests on.
`acta` extracts and checks the decision corpus; `mdbook-acta` renders it. It is
built for Nihil and the age-plugin-fido2-rk specification.

**Acta is unstable.** Its formats, directives, configuration and commands change
without notice, and the README, the book's introduction and `acta --help` say
so. Keep it that way until the author says otherwise.

## Before you change anything

**A session that starts without context reads first and changes nothing.** Read
this file, `PLAN.md`, and the parts of the book the work touches. Then tell the
author what you understand and what the book does not answer, and wait for an
explicit OK.

## The documentation model

**The book in `docs/` is the specification, and the code implements it.** A
fact needed to write code that the book does not hold is a specification gap:
raise it, do not fill it silently. A behavior change lands in the book in the
same commit as the code, or before it.

### Hard rules

1. **Never invent a requirement.** Every normative statement derives from a
   recorded decision. If none exists, ask for one.

2. **Every requirement block carries provenance**: `{{#quote <key>}}`,
   `{{#derived <key>}}` or `{{#data <name>}}` earlier in its section. A section
   still waiting is marked `<!-- provenance pending: … -->`; never leave one
   unmarked. `acta check` enforces this for this book.

3. **Never give AI content a `Q-` key.** `Q-` is the author's own words. An
   option they chose is the assistant's text and carries `O-`. Material the
   author *sent* is not material they *wrote*: a pasted summary or a brief from
   another session never gets a `Q-`. Put such a fact to the author as a
   statement and record their acceptance as a derived statement.

4. **A confidence note needs a record.** *Confirmed* names the answer that
   confirmed it. The statement recorded is the text the author read, word for
   word. A recorded statement is never edited; cut a false part with `acta cut`.

5. **The latest statement governs.** Write from the later decision.

6. **Never present derived content as stated.** Stated, Selected and Derived
   stay distinct. Misattributing Selected or Derived as Stated is the most
   serious error possible here.

7. **Quotes are corrected for mechanics and for nothing else.** See the book's
   Excerpts chapter. Typography and terminology are voice and are never
   normalized. The test is whether the author would recognize the sentence as
   their own.

8. **Never hand-write a table that exists in `docs/data/`.** Use
   `{{#data <name>}}`.

   **Files Acta owns are KDL 2**: `acta.kdl`, corpus files, data files and fix
   files. Another tool's file keeps its tool's format.

9. **Identifiers.** Requirements are `A-<area>-<6 hex>`, with areas from
   `acta.kdl`; commitments are `CM-<6 hex>`. Write `??????` for a new hex and
   run `acta allocate`. All prefixes share one pool with `Q-`, `O-` and `D-`.

10. **A replaced requirement or commitment is removed and listed in
    `docs/data/retired.kdl`** while Acta is below 1.0. Its hex is never reused.

11. **Every page carries the footer** set in `acta.kdl`. Do not remove it.

## The decision corpus

Quotes live in `docs/corpus/`, one KDL file per conversation, and are extracted
rather than typed:

```
acta find --archive <conversation.jsonl> --grep <phrase>
acta add --corpus <name> --archive <conversation.jsonl> --time <timestamp> --class Stated --excerpt <file>
acta derive --corpus <name> --archive <conversation.jsonl> --time <timestamp> --question <text> --chose <label> --statement <file>
acta verify --corpus <name> --archive <conversation.jsonl>
```

**Ask the author for an archive's path. Never guess it, and never read anything
else outside the repository.** Archives are never committed, and their paths are
never recorded in the repository. Where the author's words name an archive's
path, the entry keeps it but every excerpt cuts it; `acta check` enforces this.
`root.kdl` holds the session Acta was built in; `nihil-*.kdl` hold decisions
imported from Nihil's corpus with `acta import`, keys unchanged, whose archives
are Nihil's.

`acta check` is the gate, and `./ci.sh` runs it with every other pipeline job. A
book that builds is not a book whose quotes were checked.

## Code

- Rust, edition 2024, one crate with the `acta` and `mdbook-acta` binaries.
  Dependencies stay at `kdl`, `serde` and `serde_json`, plus `toml` for
  `acta migrate` until Nihil has migrated, unless the author agrees otherwise.
- Comments are minimal: the book is the documentation. Keep a comment only where
  a fluent reader would not see what the code does.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
  before any commit is proposed. After changing `src/theme/`, run `acta theme`.

## Commits

**Never run `git commit`, or anything else that creates or rewrites a signed
object** (`--amend`, `git tag -s`, rebase, cherry-pick, merge). The author signs
every commit with a hardware key and makes every commit.

Propose a commit in a `txt` block the author can paste:

```txt
scope[(sub[, sub]...)][, scope...][!]: imperative lowercase summary

<description>

Co-authored-by: Claude <noreply@anthropic.com>
```

Scopes: `docs` (book machinery), `docs(<area>)` for the book's parts, the root
documents as `docs(claude)`, `docs(plan)`, `docs(readme)`, `docs(security)`,
`docs(changelog)`; and `cli`, `corpus`, `archive`, `ids`, `render`, `theme`,
`config`, `flake`, `ci`, `git` for the rest; `all` for a commit that touches the
whole repository. Before proposing, check that every staged file starts with its
SPDX block.

## Licensing

MIT, `Copyright (C) 2026 Jaxxen`. Every file starts with an SPDX block in its
language's comment syntax, followed by one blank line; `LICENSE`, `Cargo.lock`,
`flake.lock`, generated JSON twins of data files and `docs/requirements.json`
are exempt. Confirm with the author before adding or changing any SPDX block.

The theme sources, `src/theme/acta.js` and `src/theme/acta.css`, are the one
exception: CC0, with `SPDX-License-Identifier: CC0-1.0` and
`SPDX-FileContributor: Jaxxen and Acta contributors`, so a book may carry them
under any terms. Acta never writes a license of its own choosing into a book.

## Hosting

`gitlab.com/NixIPI/acta` is canonical, mirrored read-only to
`github.com/NixIPI/acta`. Every hosting step is outward-facing and is confirmed
with the author first.
