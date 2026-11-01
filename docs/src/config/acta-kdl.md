<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# acta.kdl

`acta.kdl` is the one place a repository configures Acta for its books, and it
sits at the repository's root.

## Where it lives

{{#option O-ee9329}}

{{#option O-e5e4e0}}

**A-config-99cb91** — `acta` and `mdbook-acta` both find `acta.kdl` by walking
up from where they start: the current directory, `--root` where given, or the
book's directory for the preprocessor. Every path in it is relative to the file.

## Books

{{#option O-d7bb97}}

{{#option O-6b8618}}

{{#option O-5ef669}}

**A-config-7dc6b4** — A repository has one `acta.kdl`, at its root, and one or
more books. Each book is a `book` node, which sets the book's chapters, data
directory, identifier prefixes, areas, retired list, theme directory and footer.
Settings outside the `book` nodes apply to every book.

**A-config-f266a1** — A `book` node without a name is the repository's only
book, and its `ids` and `theme` stay at the top of the file, as they were before
a repository could hold several books. A repository with several books names
every one, and nests each book's `ids` and `theme` in its node.

{{#derived D-dee30d}}

{{#derived D-031466}}

{{#derived D-59f103}}

{{#derived D-f96eea}}

{{#derived D-ed6123}}

**A-config-3369f8** — `ids` → `require-provenance` and `theme` → `header` sit in
a book's `ids` and `theme`, so they too are set per book.

**A-config-d5b86e** — A book's name is lowercase letters, digits and hyphens,
starting with a letter. It is the book's directory in the site, and what
`lib.mkBook` takes to build it.

**A-config-5e7601** — A named book sets its `src` and `data`. Only an unnamed
book takes the defaults, so no two books can fall back to the same directory.

**A-config-86a785** — A book's mdBook configuration, `book.toml`, sits in the
directory holding its `src`.

**A-config-378056** — The corpus directory is the repository's: `corpus` →
`dir` names it. Where the only book is unnamed, `book` → `corpus` may name it
instead, as it did before.

Two books of a repository holding several:

```kdl
corpus {
    dir "corpus"
    header "// SPDX-License-Identifier: CC0-1.0"
}

book nihil {
    src "nihil/src"
    data "nihil/data"
    ids {
        requirement N
        commitment C
        retired "nihil/data/retired.kdl"
        require-provenance #true
    }
    theme {
        dir "nihil/theme"
        footer "Documentation assisted by AI · CC0 1.0"
    }
}

book acta {
    src "acta/src"
    data "acta/data"
    ids {
        requirement A
        commitment CM
        retired "acta/data/retired.kdl"
        require-provenance #true
    }
    theme {
        dir "acta/theme"
    }
}
```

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
describes it. A book's settings are set once per book; the repository's apply to
every book. The `book` paths default, for an unnamed book, to the layout Nihil
and the age-plugin-fido2-rk specification already use.

| Setting | For | Default | Meaning |
|---|---|---|---|
| `book` (argument) | a book | none | The book's name, where the repository has several |
| `book` → `src` | a book | `"docs/src"` | The chapters |
| `book` → `data` | a book | `"docs/data"` | The data layer |
| `ids` → `requirement` | a book | none | Requirement prefix, without its dash |
| `ids` → `areas` | a book | any | Known area labels, as arguments |
| `ids` → `commitment` | a book | none | Commitment prefix, without its dash |
| `ids` → `retired` | a book | none | The data file listing retired identifiers |
| `ids` → `require-provenance` | a book | `#false` | Refuse a definition with no provenance in its section |
| `theme` → `dir` | a book | none | Where `acta theme` writes, and what `acta check` compares |
| `theme` → `header` | a book | empty | Comment lines opening each theme file |
| `theme` → `footer` | a book | none | The line at the foot of every page |
| `corpus` → `dir` | the repository | `"docs/corpus"` | The corpus files |
| `book` → `corpus` | the repository | — | The same, where the only book is unnamed |
| `corpus` → `header` | the repository | empty | Comment lines opening a new corpus file |
| `corpus` → `rename` | the repository | none | An old name and its replacement, shown in brackets |
| `quotes` → `tight-em-dash` | the repository | `#true` | Refuse a spaced em dash in a Stated quote |
| `data` → `json` | the repository | `#false` | Keep a JSON twin of each data file, for Nix |

This book's own:

```kdl
ids {
    requirement A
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

{{#option O-75276b}}

{{#option O-f4d077}}

This book's areas are the nine offered with its prefix, plus `config` for this
file and `project` for stability, the repository, CI and security. `nix` covers
the flake.
