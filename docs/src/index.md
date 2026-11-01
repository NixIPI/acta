<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Acta

Acta makes a specification show who decided what. The name is Latin for the
record of what was done and decided.

{{#option O-e5e4e0}}

> **Acta is unstable.** It was built because two books needed it at once, from
> one conversation's decisions, and its formats, commands and rules will change
> without notice. Nobody outside its author's own projects should rely on it
> until it says otherwise.

{{#quote Q-21aa1d}}

When an AI writes a specification's prose and a person makes its decisions, a
reader has no way to tell the two apart. Acta keeps them apart. The person's own
words are quoted from the conversations they were said in, the options they
picked are quoted as options, and anything the assistant inferred is recorded as
an inference together with the answer that accepted it. Each quote lives in
exactly one place, a corpus file, and the book cites it by key.

{{#quote Q-cb5a0f}}

Acta began as the tooling of Nihil's specification, and left it when a second
book needed the same model.

{{#quote Q-b587cd}}

{{#quote Q-12bb18}}

{{#quote Q-223c8c}}

{{#quote Q-c2442e}}

Acta has two halves:

- **`acta`**, the command line, extracts decisions from Claude Code session
  archives into the corpus, checks every quote against the entry it came from,
  and keeps requirement identifiers unique.
- **`mdbook-acta`**, an mdBook preprocessor, renders the quotes, the derived
  statements, the data tables and the indexes into the book.

{{#option O-cab1bb}}

This book is written with Acta and checked by it. It describes Acta as it
stands, and like every book Acta serves, it is the source: Acta's code
implements it.

## Reading this book

Method is the part to read first. It sets out the rules Acta enforces and where
each rule came from. Corpus and Rendering describe the two halves, and
Configuration is the reference for `acta.kdl`.
