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
- **`mdbook-acta`** renders `{{#quote}}`, `{{#derived}}`, `{{#data}}` and
  `{{#index}}` into an mdBook, with a theme that marks Stated, Selected and
  Derived provenance on every page.

```
acta find --archive session.jsonl --grep "license"
acta add --corpus root --archive session.jsonl --time 2026-10-20T22:10:39 --class Selected --excerpt excerpt.txt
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

The book in `docs/` is Acta's specification and its manual. Serve it with:

```
nix run .#docs
```

## Status

Pre-release and unstable. Built for [Nihil](https://gitlab.com/NixIPI/nihil) and
the [age-plugin-fido2-rk
specification](https://gitlab.com/NixIPI/age-plugin-fido2-rk-spec).

## Security

See [`SECURITY.md`](SECURITY.md). Please do not report vulnerabilities in public
issues or on the GitHub mirror.

## Contributing

The canonical repository is
[gitlab.com/NixIPI/acta](https://gitlab.com/NixIPI/acta); the GitHub repository
is a read-only mirror. Behavior changes start in the book.

## License

MIT. See [`LICENSE`](LICENSE).
