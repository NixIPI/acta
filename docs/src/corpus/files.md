<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Corpus files

A corpus file is KDL holding one conversation's record: what its author said,
and what they accepted.

```kdl
entry "2026-10-20T22:10:39.409Z" {
    question "Repository names?"
    chosen "Impl keeps the name"
    option "Impl keeps the name" recommended=#true {
        description "NixIPI/age-plugin-fido2-rk stays the implementation…"
    }
    quote O-1a2b3c class=Selected confidence=confirmed {
        excerpt "Impl keeps the name"
    }
}

derived D-4d5e6f confidence=confirmed {
    statement "The statement, word for word as the author read it."
    time "2026-10-20T23:01:12.004Z"
    question "Which do you confirm?"
    chose "The label that accepted it"
}
```

## Records

{{#derived D-8846b6}}

**A-corpus-f6836a** — The corpus is one KDL file per conversation, in the
corpus directory `acta.kdl` names. A chapter never carries a quote's words; it
cites the quote by key.

**A-corpus-747ccf** — An entry is one message or one answer, kept whole. It
holds the time it was sent, the question it answered, the options offered with
their recommendation flags, the labels the author chose, the author's typed
text, the silent fixes that apply to it, and every quotation the book takes from
it.

**A-corpus-665325** — A quotation holds its key, its class, its confidence and
its excerpt. One entry can carry several quotations: a typed answer that picked
an option backs a Stated quote of the typing and a Selected quote of the option.

**A-corpus-b6ce84** — A derived record holds its key, its confidence, the
statement as the author read it, the time and question of the accepting answer,
the option that accepted it where one did, and, once cut, its excerpt.

## Shared by every book

{{#quote O-59e3c7}}

**A-corpus-a40d28** — Every book in a repository shares its one corpus. An
entry is cited by whichever books quote it, and every entry is cited by at least
one book.

A conversation often decides things for several books at once, and one file per
conversation keeps each decision in one place, under one key, however many
books cite it.

## Writing

{{#quote Q-f4b6f0}}

{{#quote Q-247683}}

{{#derived D-00d682}}

**A-corpus-828e3d** — `acta` writes corpus files itself rather than through a
serializer, so the author's words sit in the file unescaped wherever KDL allows:
multi-line text as an indented raw block, text holding quotes or backslashes as
a raw string. A string is written in a form only after that form is proven to
parse back to the same text; otherwise it is fully escaped. Every write is read
back whole and compared, and a write that would not reproduce its records is
refused.

**A-corpus-1e8f16** — An existing corpus file keeps its leading comment block.
A new one opens with `corpus` → `header` from `acta.kdl`, which is where a book
puts its license header.

**A-corpus-d7574c** — Timestamps are kept as the archive wrote them. Two
timestamps are the same moment when they differ only in trailing zeros of their
fractional seconds.

## Migrating from TOML

{{#quote Q-247683}}

{{#derived D-ccf5e0}}

**A-corpus-5d9b7b** — `acta migrate` converts the TOML corpus and data files
Nihil's tools wrote into KDL beside the originals. It converts a leading SPDX
comment into a block comment and other leading comments into line comments, and
writes nothing unless the KDL form parses back to the same records as the TOML.

## Reusing another book's decisions

{{#quote O-672ebb}}

{{#quote O-8711b5}}

**A-corpus-6aae80** — `acta import` copies quotations and derived records from
another book's corpus file, keys unchanged, together with the entries they
quote. Each imported excerpt is checked against its entry on the way in, an
entry already present must match exactly, and a key whose hex this book has
already spent is refused.

This book cites Nihil's method decisions this way, so a decision keeps one key
in every book that cites it. The imported files are named after the
conversation they came from, prefixed with the book: `nihil-root.kdl` is
Nihil's root conversation.
