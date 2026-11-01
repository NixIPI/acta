<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Excerpts

An excerpt is a quote as the page shows it, and it may differ from the words
recorded only in ways the excerpt itself marks.

## Mechanics, and nothing else

{{#option O-b93f73}}

Source material is written quickly, and a permanent record should not make its
author look careless for it. So a quote is corrected for mechanics and for
nothing else: grammar may be fixed, meaning may not. The test is whether the
author would recognize the sentence as their own, not whether it reads better.

| Silent | Marked | Never |
|---|---|---|
| Subject–verb agreement | Inserted words: `[create a]` | Rewriting sentence structure |
| Typos and transpositions | Elision: `[...]` | Substituting a "better" word |
| Articles clearly intended | A pronoun's offscreen referent: `[the keeper]` | Smoothing voice or register |
| Sentence capitalization, terminal punctuation | | Reordering clauses, merging statements |

Informality survives: contractions, arrows, ampersands, fragments, the author's
spelling and the author's terminology stay as written. Terminology is meaning,
not mechanics, so a quote's vocabulary is never brought into line with a term
the book settled on later. Where a mechanical fix would change what was decided,
the quote stays as it is and the requirement beside it carries the meaning.

## What Acta checks

{{#option O-b93f73}}

**A-excerpt-54b87a** — Every cut is marked `[...]`, including one at the start
or the end. An excerpt that drops text without the mark does not match its
entry and is refused.

**A-excerpt-8f4191** — A bracket that only adds words, such as `[create a]`,
covers nothing of the entry. A bracket that replaces words is a fix, recorded
on the entry as `from` and `to`.

{{#derived D-7af610}}

**A-excerpt-223f35** — A fix's `from` appears exactly once in the text it
applies to, so a fix names one place. A fix that matches nothing in its entry is
refused.

**A-excerpt-b9d1d7** — A question tool's bare `(Recommended)` tag is not text.
It is lifted into the option's `recommended` flag, so it is never quoted. A tag
with words of its own, such as `(Recommended for v1)`, is reasoning, and stays
in the text.

{{#quote Q-d43bb2}}

**A-excerpt-256804** — A quotation's excerpt is matched against the author's
typed words. A selected option's excerpt is matched against the chosen option's
label and description together, or either alone.

{{#derived D-2c4811}}

**A-excerpt-64ff15** — The space beside a mark is the excerpt's own. A cut or a
bracket may have spaces around it whatever the entry has there, and spaces
between two marks cover nothing.

## Superseded names

{{#quote Q-a3bcf0}}

**A-excerpt-404a04** — A name the project has since replaced is shown in
brackets wherever the book shows the corpus. `corpus` → `rename` in `acta.kdl`
pairs each old name with its replacement, and every excerpt and every derived
statement the book shows renders the old name, where it stands as a word of its
own, as the new one in brackets. The records keep the words as they were said.

**A-excerpt-5a62b7** — Where a rename would mislead, the excerpt cuts the old
name instead, or a recorded fix replaces the phrase around it.

## Typography is voice

{{#option O-f4b810}}

Dash style and spacing, straight or curly quotes, arrows and the capitalization
of terms are the author's, and none of them is corrected. A quote is never
reflowed to match the prose around it.

{{#quote Q-d43bb2}}

**A-excerpt-43726e** — Where `[quotes] tight-em-dash` is on, which is the
default, a Stated quote holding an em dash with a space or tab beside it is
refused, both in the corpus and in a quote typed into a chapter. A dash at a
line break is wrapping, not spacing. Selected options are the assistant's own
text and are not checked.

The check exists because a spaced em dash is a reliable sign of the assistant's
typography, and it has crept into quotes by accident more than once. An author
whose own style spaces their dashes turns it off.
