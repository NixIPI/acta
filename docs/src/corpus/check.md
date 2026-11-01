<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# The check

`acta check` proves from the repository alone that its books, its corpus, its
identifiers and its themes agree.

{{#derived D-b6c847}}

**A-cli-63b948** — `acta check` reads nothing outside the repository, so CI can
run it where no archive exists or ever will.

{{#derived D-cbfbab}}

{{#quote Q-d43bb2}}

**A-cli-984011** — It refuses:

- a quotation or selected option whose excerpt no longer matches its entry, or
  whose confidence is unknown;
- a key whose prefix does not fit its record, or that is defined twice;
- a cited key nothing defines, and a defined key nothing cites;
- a fix that matches nothing in its entry;
- an option still carrying the `(Recommended)` tag in its text;
- a derived record with no statement, or a cut that cuts nothing or changes a
  word;
- a quote typed into a chapter whose attribution names no source, or names a
  `Q-` or `O-` key that belongs in the corpus;
- every identifier problem in [Identifiers](../method/identifiers.md);
- a definition with no provenance in its section, where `acta.kdl` requires it;
- a theme file or JSON twin that differs from what renders.

{{#derived D-74cf2b}}

**A-cli-9023c8** — A data file's `provenance` node names a corpus key and
carries neither a quote nor a class nor a confidence of its own.

A book that builds is not a book whose quotes were checked. The preprocessor
renders what the corpus says and stops only at a key nothing defines, so a
quote that has drifted from its entry renders cleanly. `acta check` is the gate.

## Every book at once

{{#derived D-0a7993}}

**A-cli-d79edd** — `acta check`, `acta allocate`, `acta theme` and `acta export`
act on every book in the repository at once. The corpus commands name no book,
because the corpus is the repository's.

A pool shared by every book can only be checked whole: a hex is unique or not
across all of them, and a reference into another book resolves or not against
that book's definitions.
