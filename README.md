<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Acta

**Acta**: provenance for specifications whose prose an AI wrote and whose
decisions a person made. Latin for the record of what was done and decided.

> [!WARNING] **Acta is unstable. Do not rely on it.** It was built in one
> sitting because two of its author's books needed it at once, and its corpus
> format, directives, configuration and commands will change without notice.
> Until this notice is gone, nothing outside its author's own projects should
> depend on it.

## What it does

A book written with Acta quotes the decisions it rests on instead of
paraphrasing them:

- **`acta`** extracts the author's messages and answers from Claude Code session
  archives into a corpus, one KDL file per conversation; checks every quote
  against the entry it came from; and keeps requirement identifiers unique
  across the book.
- **`mdbook-acta`** renders `{{#quote}}`, `{{#option}}`, `{{#derived}}`,
  `{{#data}}` and `{{#index}}` into an mdBook, with a theme that sets the
  author's own words apart from the options they chose and the statements they
  confirmed.

```
acta find --archive session.jsonl --grep "license"
acta add --corpus 2026-10-20-0a1b2c3d --archive session.jsonl --time 2026-10-20T22:10:39 --excerpt excerpt.txt
acta check
```

## Using it in a book

Put a `acta.kdl` at the repository root, enable the preprocessor in `book.toml`,
and build with `lib.mkBook` from this flake:

```kdl
ids {
    requirement RK
    commitment C
}

theme {
    dir "docs/theme"
}
```

```toml
[preprocessor.acta]
before = ["links"]
```

Acta's specification and manual is its book in the NixIPI spec,
[`books/acta/`](https://github.com/nixipi/nixipi-spec/tree/main/books/acta).
Serve it from a checkout of the NixIPI spec with:

```
nix run .#serve -- acta
```

## Status

Pre-release and unstable. Built for the books of the
[NixIPI spec](https://github.com/nixipi/nixipi-spec): Acta's own, Nihil's and
age-plugin-fido2-rk's.

## Security

See [`SECURITY.md`](SECURITY.md). Please do not report vulnerabilities in public
issues.

## Contributing

The canonical repository is
[github.com/nixipi/acta](https://github.com/nixipi/acta). Behavior changes
start in the book, in the NixIPI spec.

This repository moved from GitLab to GitHub. CI is pending migration; when it migrates, this line and `.gitlab-ci.yml` will be removed.

## License

MIT. See [`LICENSE`](LICENSE).
