<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Extraction

Entries are extracted from an archive, never typed, and they arrive in the same
commit as the part that cites them.

## Finding a record

{{#derived D-31abe2}}

```
acta find --archive <file> --grep <text>
```

**A-cli-ca5138** — `acta find` lists an archive's records, one line each: the
timestamp, whether it is a message or an answer and to which question, and the
start of what was said or picked. `--answers` and `--messages` narrow the list,
and `--grep` matches case-insensitively across the question, the text and the
options.

**A-cli-b3e5d2** — `--time` narrows `acta find` to the records whose timestamp
starts with it, and `--full` prints each record whole, as a corpus entry, so an
excerpt can be written against the exact text.

## Quoting

{{#derived D-1fa2b1}}

```
acta add --corpus <name> --archive <file> --time <timestamp> --excerpt <file>
```

**A-cli-1d0015** — `acta add` builds the entry for the record at `--time`, with
`--question` to choose among the answers of one round. It refuses a time that
names no record or several.

{{#option O-86051b}}

{{#derived D-952709}}

**A-cli-a5d95c** — `acta add` records a selected option when given `--chose`,
and a quotation otherwise; it takes no `--class`.

**A-cli-2c0004** — An entry already in the corpus must still be what the
archive says, or `acta add` refuses: one of the two was edited by hand.

{{#option O-45fe00}}

**A-cli-18daa0** — `--chose` records which option a typed answer picked by
number, and must name an offered label. `--fixes` takes a KDL file of
`fix` nodes, each with `from` and `to`.

{{#derived D-1fa2b1}}

**A-cli-7e57c5** — `acta add` allocates the key from the shared pool, `O-` for
Selected and `Q-` otherwise, checks the excerpt against the entry, and writes
nothing if the excerpt fails. It prints the key to cite.

## Deriving

{{#derived D-4fdc52}}

```
acta derive --corpus <name> --archive <file> --time <timestamp> --question <text> --chose <label> --statement <file>
```

**A-cli-8e6a4c** — `acta derive` records a statement against the answer that
accepted it. The answer must exist at `--time`, and where `--chose` is given,
the answer must have chosen it or typed it. Where `--chose` names an offered
option, the statement must be word for word that option's description, its
label, both, or the question, and `acta verify` checks the same against the
archive.

The statement recorded is the text the author read. A statement revised after
it was accepted claims agreement to words nobody saw. Putting the statement in
the chosen option's description is what lets Acta prove it from the archive; a
statement accepted by a typed answer can only be held to that rule by care.

## Cutting, verifying and naming the corpus

{{#derived D-46b762}}

{{#quote Q-d43bb2}}

**A-cli-f02792** — `acta cut --key <key> --excerpt <file>` records an excerpt of
a quotation, a selected option or a derived statement, checked as [Records that
go stale](../method/stale.md) requires.

{{#quote Q-a3bcf0}}

{{#quote Q-d43bb2}}

**A-cli-d719b2** — `--fixes` on `acta cut` records fixes on the entry of the
quotation or selected option before the new excerpt is checked, so an excerpt
can show a phrase replaced in brackets.

{{#derived D-46b762}}

**A-cli-9b8003** — `acta verify --corpus <name> --archive <file>` rebuilds every
entry of that corpus file from the archive and compares, and confirms every
derived record's accepting answer exists. It is run whenever an archive is at
hand; CI has none.

**A-cli-8c3f59** — `--corpus` takes a bare name, resolved to `<name>.kdl` in
the corpus directory, or a path. A path outside the corpus directory is refused,
because nothing would ever cite it.
