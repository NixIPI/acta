<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Nix

Acta is a Nix flake, and a book takes it as a flake input.

{{#derived D-154ca9}}

**A-nix-69ff7b** — `packages.acta` builds both `acta` and `mdbook-acta` from one
Rust crate depending on `kdl`, `serde` and `serde_json`, and on `toml` only to
read the files `acta migrate` converts.

**A-nix-c7e638** — `checks` builds Acta and runs its tests, runs clippy with
warnings denied, checks Rust and Nix formatting and `ci.sh`, builds this book,
and runs `acta check` on it.

A book's flake uses Acta like this:

```nix
{
  inputs.acta.url = "gitlab:NixIPI/acta";
  inputs.acta.inputs.nixpkgs.follows = "nixpkgs";

  outputs = { self, nixpkgs, acta }: {
    packages.x86_64-linux.book = acta.lib.mkBook {
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
      pname = "my-book";
      src = ./.;
    };
  };
}
```

## Building books

{{#option O-41074e}}

**A-nix-47ff9d** — `lib.mkBook { pkgs, pname, src, book ? null }` builds one
book with mdBook and `mdbook-acta` from the repository at `src`, so `acta.kdl`
and the corpus come with it. `book` names the book in `acta.kdl`, and is left
out where the only book is unnamed. The build fails on any mdBook warning,
because a warning means the page renders wrong.

**A-nix-528f84** — `lib.mkSite { pkgs, pname, src }` builds every book in the
repository side by side, each at `<name>/`, which is where links between books
point.

{{#derived D-c3c5e8}}

{{#derived D-55e490}}

**A-nix-c4e73e** — Where the only book is unnamed, `lib.mkSite` builds it at the
site's root.

**A-nix-f85a39** — `acta books` prints every book in the repository, one per
line: its name, or `-` for an unnamed book, a tab, and the directory holding its
`book.toml`, relative to the repository's root. `lib.mkBook` and `lib.mkSite`
find a book's directory this way, because Nix cannot read KDL.
