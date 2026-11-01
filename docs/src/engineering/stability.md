<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Stability

Acta is unstable, and says so wherever someone might start relying on it.

{{#quote Q-21aa1d}}

**A-project-ea1261** — Acta makes no compatibility promise about its corpus
format, its directives, `acta.kdl` or its commands. Any of them may change in
any release.

**A-project-a316b5** — The README, the opening of this book and `acta --help`
each say that Acta is unstable and that nobody outside its author's projects
should rely on it yet.

**A-project-74f3b7** — Versions stay below 1.0 while Acta is unstable. A book
pins the Acta revision it is checked with through its flake lock, so a change to
Acta reaches a book only when that book updates its input.

Acta was made at the moment two books needed it, from one conversation's
decisions. The decisions it rests on will be revisited as those books use it,
and until they settle, this chapter is the honest statement of what Acta is.

## Retirement while unstable

{{#option O-455e33}}

**A-project-80754b** — While Acta is below 1.0, a replaced requirement or
commitment in this book is removed from its chapter and listed in
[Retired identifiers](../reference/retired.md), and its hex is never reused.
Supersession through a changelog chapter begins at 1.0.
