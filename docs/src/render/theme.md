<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Theme

The theme recognizes provenance on a rendered page and makes it hard to miss.

{{#option O-1cbdd3}}

**A-theme-3ed587** — `acta theme` writes `acta.js` and `acta.css` into the theme
directory `acta.kdl` names. A book commits them and lists them in `book.toml` as
`additional-js` and `additional-css`, so plain `mdbook serve` renders them
without Nix.

**A-theme-e73d1c** — `acta check` fails when either file differs from what Acta
and `acta.kdl` render, so a theme edited by hand or left behind by an older Acta
is caught. A book changes its look in a stylesheet of its own, listed after
`acta.css`, by setting the `--acta-*` custom properties.

{{#option O-a6bfd1}}

{{#quote Q-9e81cb}}

**A-theme-3d39ec** — A blockquote whose last paragraph begins with an em dash is
a provenance block. Its class is read from the attribution, and Stated, Selected
and Derived blocks are styled apart. Quoted words are not underlined; a link
inside a quote is.

{{#option O-a6bfd1}}

**A-theme-6ed367** — A reader switches between two modes from the menu bar:
inline, the default, with quotes beside the requirements they produced; and
references, with quotes collected into an appendix at the foot of the page and a
numbered mark where each stood. The choice is remembered in the browser.

{{#option O-0ef4dc}}

**A-theme-58c329** — A bold identifier matching the book's prefixes is styled as
an identifier, and a definition becomes the anchor its identifier links to.

{{#quote Q-446129}}

**A-theme-bbdc88** — Where `theme` → `footer` is set, every page ends with it.

{{#option O-51ef88}}

This book's footer extends Nihil's notice to name the tests as well, with Acta's
own holders and license: *Documentation assisted by AI—fact-check from the
quotes, the code and the tests. · © Jaxxen & Acta Contributors · MIT*.

## A theme per book

{{#option O-5ef669}}

{{#quote Q-9e1452}}

{{#derived D-3cee1f}}

{{#option O-e16ae4}}

**A-theme-b13f18** — Each book has its own theme. `acta theme` writes `acta.js`
and `acta.css` into every book's theme directory, each pair carrying that book's
prefixes and footer.

**A-theme-03593f** — A theme file opens with its book's `theme` → `header`, as
a corpus file opens with `corpus` → `header`, and with no header where none is
set.
