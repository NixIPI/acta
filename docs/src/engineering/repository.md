<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Repository

Acta is one repository holding its code and this book, hosted like the other
NixIPI projects.

{{#quote O-7ae46f}}

{{#quote O-ca4d8d}}

{{#quote O-66710b}}

**A-project-fd4e2d** — Acta is licensed MIT. The theme files Acta renders into a
book carry Acta's MIT header whatever the book's own license is, because they
are Acta's code.

{{#quote O-e5e4e0}}

**A-project-27a1a4** — The canonical repository is `gitlab.com/NixIPI/acta`,
mirrored read-only to `github.com/NixIPI/acta`. Contributions and reports go to
GitLab.

{{#quote O-ca4d8d}}

**A-project-abd6c6** — Every commit is made and signed by its author. An
assistant proposes commits and never creates them.

{{#quote O-66710b}}

**A-project-a02153** — Acta is adopted first by the age-plugin-fido2-rk
specification. Nihil moves from its own corpus tools to Acta in a Nihil session,
which first brings any change made to Nihil's tools since Acta was extracted.

## What Acta checks, and what it leaves

{{#quote O-cc73d0}}

**A-project-dc3775** — Acta checks provenance, identifiers and its theme, and
nothing else about a repository. SPDX headers and commit scopes stay with each
repository's own lints until NixIPI's shared infrastructure takes them.

## What Acta replaced

Acta began as Nihil's `nihil-corpus` and `nihil-mdbook`, its theme's provenance
script, and the identifier scripts of Nihil and the age-plugin-fido2-rk
specification. Run against a copy of Nihil's book, with its corpus and data
layer migrated to KDL, `acta check` reports what those tools report, and
`mdbook-acta` renders the same pages except that each index entry now links to
its definition.
