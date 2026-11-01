<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Identifiers

A book spends identifiers on five kinds of thing, and all five draw from one
pool of six lowercase hexadecimal digits.

| Prefix | Names | Defined in |
|---|---|---|
| requirement prefix, `-<area>-<hex>` | A requirement an implementation satisfies | A chapter |
| commitment prefix, `-<hex>` | A commitment the project makes to someone outside it | A chapter |
| `Q-<hex>` | The author's own words | The corpus |
| `O-<hex>` | The text of an option the author chose | The corpus |
| `D-<hex>` | A statement the assistant wrote and the author accepted | The corpus |

## The hex is the identity

{{#quote Q-9f5298}}

**A-ids-9bb350** — A requirement identifier is the book's requirement prefix,
an area label and six hex digits. The hex is allocated at random, is unique, and
is never reused. The area label is mutable and decorative: an identifier whose
label differs from its definition's is the same requirement with a stale label,
and `acta check` reports it so it can be repaired.

**A-ids-4a3c84** — Where `acta.kdl` lists areas, a definition's area is one of
them.

## Commitments

{{#quote Q-22e1f5}}

{{#quote Q-905854}}

**A-ids-ca47de** — A commitment identifier is the book's commitment prefix and
six hex digits, with no area label.

## Prefixes belong to the book

{{#option O-1a8aa3}}

{{#quote Q-21aa1d}}

**A-ids-64ca02** — The requirement and commitment prefixes are set per book in
`acta.kdl`. A prefix is uppercase letters and digits, starting with a letter,
and no two kinds of identifier share one. `Q-`, `O-` and `D-` are fixed by Acta.

{{#quote Q-cf0205}}

{{#quote Q-f940e3}}

{{#option O-5843bd}}

{{#option O-a7dbaf}}

This book's requirements are `A-<area>-<hex>` and its commitments `CM-<hex>`.
Nihil keeps `N-` and `C-`.

## Across books

{{#option O-111a48}}

{{#option O-5bf3a2}}

**A-ids-e92aa2** — A definition is the identifier in bold at the start of a
line. Every other occurrence is a reference, and a reference names something a
book in the repository defines.

**A-ids-77827e** — Every identifier and corpus key in a repository draws from
one pool, whichever book it belongs to, so no hex repeats across books and a
hex retired by any book is never allocated again.

**A-ids-dc6898** — Two books may use the same requirement or commitment prefix.
A reference resolves by its hex alone, so a shared prefix is never ambiguous.

Nihil and the age-plugin-fido2-rk specification both write commitments as `C-`,
and keep doing so in one repository.

## Every definition carries provenance

{{#option O-30b128}}

**A-ids-3af838** — Where `ids` → `require-provenance` is on, `acta check`
refuses a requirement or commitment with no quote, derived statement or data
table cited earlier in its section, a section being everything since the last
heading. A `provenance pending` comment counts, and the check reports how many
definitions are still pending.

{{#derived D-74ab8a}}

**A-ids-5fcc4c** — A heading inside a code fence starts no section, and an
escaped directive cites nothing.

## One pool

{{#option O-8c7560}}

**A-ids-92b4b1** — No two identifiers or corpus keys share a hex, whatever kind
they are, and a retired hex is never allocated again. `acta check` refuses a
collision.

Matching on six digits therefore stays unambiguous anywhere: in the book, in the
corpus, in a commit message, in a grep.

## Allocation

{{#option O-74a7b7}}

**A-ids-648202** — A new identifier is written with `??????` in place of its
hex, and `acta allocate` replaces every placeholder with a fresh hex from the
pool. `acta check` refuses a book with a placeholder left in it.

## Retirement

{{#option O-c27f52}}

**A-ids-7f4b80** — An identifier removed from the book is listed in the retired
list `acta.kdl` names, and its hex stays spent. `acta check` refuses a
definition or a corpus key wearing a retired hex.

When a removed requirement moves to a changelog rather than simply leaving the
book is each book's decision. Nihil's is to remove until Nihil first runs.
