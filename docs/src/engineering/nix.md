<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Nix

Acta is a Nix flake, and a book takes it as a flake input.

{{#derived D-154ca9}}

**A-nix-69ff7b** — `packages.acta` builds both `acta` and `mdbook-acta` from one
Rust crate depending on `kdl`, `serde` and `serde_json`, and on `toml` only to
read the files `acta migrate` converts.

**A-nix-376f37** — `lib.mkBook { pkgs, pname, src, book ? "docs" }` builds a
book with mdBook and `mdbook-acta`, and fails the build on any mdBook warning,
because a warning means the page renders wrong.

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
