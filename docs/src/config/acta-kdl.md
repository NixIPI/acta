<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# acta.kdl

`acta.kdl` is the one place a book configures Acta, and it sits at the root of
the repository the book lives in.

## Where it lives

{{#quote O-ee9329}}

{{#quote O-e5e4e0}}

**A-config-99cb91** — `acta` and `mdbook-acta` both find `acta.kdl` by walking
up from where they start: the current directory, `--root` where given, or the
book's directory for the preprocessor. Every path in it is relative to the file.

## Format

{{#quote Q-247683}}

**A-config-9f9577** — Every file Acta owns is KDL 2: `acta.kdl`, corpus files,
data files and fix files. A file another tool requires stays in that tool's
format: mdBook's `book.toml`, Cargo's manifest, GitLab's pipeline and Nix's
lock file.

**A-config-297874** — An unknown section, setting, property or child is refused
rather than ignored, so a misspelled setting cannot silently fall back to a
default.

## Settings

This table is a reference. Each setting is specified in the chapter that
describes it, and the `book` paths default to the layout Nihil and the
age-plugin-fido2-rk specification already use.

| Setting | Default | Meaning |
|---|---|---|
| `book` → `src` | `"docs/src"` | The chapters |
| `book` → `corpus` | `"docs/corpus"` | The corpus files |
| `book` → `data` | `"docs/data"` | The data layer |
| `ids` → `requirement` | none | Requirement prefix, without its dash |
| `ids` → `areas` | any | Known area labels, as arguments |
| `ids` → `commitment` | none | Commitment prefix, without its dash |
| `ids` → `retired` | none | The data file listing retired identifiers |
| `ids` → `require-provenance` | `#false` | Refuse a definition with no provenance in its section |
| `quotes` → `tight-em-dash` | `#true` | Refuse a spaced em dash in a Stated quote |
| `corpus` → `header` | empty | Comment lines opening a new corpus file |
| `corpus` → `rename` | none | An old name and its replacement, shown in brackets |
| `data` → `json` | `#false` | Keep a JSON twin of each data file, for Nix |
| `theme` → `dir` | none | Where `acta theme` writes, and what `acta check` compares |
| `theme` → `footer` | none | The line at the foot of every page |

This book's own:

```kdl
ids {
    requirement Acta
    areas corpus archive excerpt ids render data theme cli config nix project
    commitment CM
    retired "docs/data/retired.kdl"
    require-provenance #true
}

theme {
    dir "docs/theme"
}
```

## Areas

{{#quote O-75276b}}

{{#quote O-f4d077}}

This book's areas are the nine offered with its prefix, plus `config` for this
file and `project` for stability, the repository, CI and security. `nix` covers
the flake.
