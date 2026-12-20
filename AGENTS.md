<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# AGENTS.md

Rules for any agent working in this repository, assuming no prior context. Read
this file completely before taking any action.

## What Acta is

Acta, the tooling that lets a specification quote the decisions it rests on.
`acta` extracts and checks the decision corpus; `mdbook-acta` renders it. It
builds the books of the NixIPI spec: its own, Nihil's and age-plugin-fido2-rk's.

**Acta is unstable.** Its formats, directives, configuration and commands change
without notice, and the README, the book's introduction and `acta --help` say
so. Keep it that way until the author says otherwise.

## Before you change anything

**A session that starts without context reads first and changes nothing.** Read
this file, `PLAN.md`, and the parts of Acta's book the work touches. Then tell
the author what you understand and what the book does not answer, and wait for
an explicit OK.

## The specification

**Acta's book is its specification, and this repository implements it.** The
book is in the NixIPI spec, `github.com/nixipi/nixipi-spec`, at `books/acta/`,
beside the decision corpus every NixIPI book quotes. Writing the book, quoting a
decision and allocating an identifier follow that repository's `AGENTS.md`, and
happen there, never here.

A fact needed to write code that the book does not hold is a specification gap:
raise it with the author and write it into the book, never fill it silently
here. A behavior change lands in the NixIPI spec before the commit that
implements it here.

`flake.lock` pins the NixIPI spec as a plain source input, not a flake, because
the NixIPI spec's flake takes Acta. `nix flake check` copies the pinned spec,
rewrites its theme copies and exports with this revision of Acta, then builds
Acta's book from it and runs `acta check` over every book. A change that breaks
any book fails here. Move the pin with `nix flake update nixipi-spec` once the
spec change it needs is pushed.

In the dev shell, `$NIXIPI_SPEC` is the pinned spec as it is. To try a change
against a local checkout of the NixIPI spec, pass that checkout to `--root`, or
run `nix flake check --override-input nixipi-spec <path>`.

## Code

- Rust, edition 2024, one crate with the `acta` and `mdbook-acta` binaries.
  Dependencies stay at `kdl`, `serde` and `serde_json`, unless the author agrees
  otherwise.
- Comments are minimal: the book is the documentation. Keep a comment only where
  a fluent reader would not see what the code does.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and
  `./ci.sh` pass before any commit is proposed. After changing `src/theme/`, the
  NixIPI spec runs `acta theme` with the new Acta when it moves its pin.

## Commits

**Never commit, push, tag, or open a pull request without an explicit OK from
the author. Never infer permission from context, from a plan, or from a prior
OK.**

**Never run `git commit`, or anything else that creates or rewrites a signed
object** (`--amend`, `git tag -s`, rebase, cherry-pick, merge). The author signs
every commit with a hardware key and makes every commit.

Propose a commit in a `txt` block the author can paste:

```txt
scope[(sub[, sub]...)][, scope...][!]: imperative lowercase summary

<description>

Co-authored-by: Claude <noreply@anthropic.com>
```

Scopes: `cli`, `corpus`, `archive`, `ids`, `render`, `theme`, `config`, `flake`,
`ci` and `git`; the root documents as `docs(agents, plan, readme, security,
changelog)`; `all` for a commit that touches the whole repository. A scope
appears at most once in each form. Before proposing, check that every staged
file starts with its SPDX block.

## Licensing

MIT, `Copyright (C) 2026 Jaxxen`. Every file starts with an SPDX block in its
language's comment syntax, followed by one blank line; `LICENSE`, `Cargo.lock`
and `flake.lock` are exempt, and `REUSE.toml` annotates the lock files.
`LICENSES/MIT.txt` links to `LICENSE`, and `reuse lint` checks the whole tree.
Confirm with the author before adding or changing any SPDX block or annotation.

The theme sources, `src/theme/acta.js` and `src/theme/acta.css`, are the one
exception: CC0, with `SPDX-License-Identifier: CC0-1.0` and
`SPDX-FileContributor: Jaxxen & Acta contributors`, so a book may carry them
under any terms. Acta never writes a license of its own choosing into a book.

## Hosting

`github.com/nixipi/acta` is canonical. Every hosting step is outward-facing and
is confirmed with the author first.
