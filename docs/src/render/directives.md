<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Directives

A chapter asks `mdbook-acta` for content with a directive, and the directive is
replaced before mdBook renders the page.

{{#quote O-bdbd80}}

{{#quote O-e5e4e0}}

**A-render-51cf2f** — The preprocessor is `mdbook-acta`, so a book enables it
with `[preprocessor.acta]` in `book.toml`, ahead of `links`. It finds `acta.kdl`
in the book's directory or the nearest one above it.

{{#quote O-83e087}}

{{#derived D-bf80af}}

| Directive | Becomes |
|---|---|
| `\{{#quote <key>}}` | The quotation, as a blockquote ending in its attribution |
| `\{{#derived <key>}}` | The attribution of a derived statement, and nothing else |
| `\{{#data <name>}}` | The table in the data layer's `<name>.kdl` |
| `\{{#index <which>}}` | An index of the whole book |

**A-render-8dcd0d** — A quotation renders as a blockquote of its excerpt, then
an attribution line: an em dash, the class, the confidence and the key,
separated by middle dots. Angle brackets and ampersands outside code spans are
escaped, so the excerpt renders exactly as recorded.

**A-render-fc5d24** — A derived statement renders as its attribution alone. The
requirement beside it already says what was accepted, and the derived index
shows the statement as the author read it.

**A-render-c11fa0** — A key nothing defines, a data file that does not exist, or
an index Acta does not keep stops the build with an error naming the chapter.

{{#quote O-8711b5}}

**A-render-5b5e33** — A directive preceded by a backslash is not expanded. The
backslash is removed and the directive is shown as written, which is how this
chapter shows them.

## Indexes

{{#quote Q-27e5b5}}

{{#quote O-db7e35}}

{{#quote O-0ef4dc}}

**A-render-a2504d** — `\{{#index <which>}}` renders one of:

| Index | Lists |
|---|---|
| `requirements` | Every requirement, its statement and its chapter, linked to its definition |
| `commitments` | Every commitment, in the same shape |
| `quotes` | Every `Q-` key, its confidence and the chapters citing it |
| `options` | Every `O-` key, in the same shape |
| `derived` | Every `D-` key, its confidence, its statement or cut, and its citing chapters |
| `chapters` | The chapters under the page holding it, each with its opening sentence |

**A-render-0fb3e9** — Quoted decisions and derived statements are indexed
apart, because one is evidence of what a person said and the other is not.

{{#derived D-3c36ca}}

**A-render-41ddc5** — A requirement's statement in the index is the text after
its identifier up to the next blank line. A chapter's opening sentence is the
first sentence of its first paragraph, so every chapter opens with a sentence
that stands alone.

<!-- provenance pending: put to the author with the age spec's first round -->

**A-render-??????** — A link in an index statement shows as its text, because a
chapter's relative links do not resolve from the index.
