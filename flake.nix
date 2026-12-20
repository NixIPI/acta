/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

{
  description = "Acta: provenance for AI-written specifications";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    nixipi-spec = {
      url = "github:nixipi/nixipi-spec";
      flake = false;
    };
  };

  outputs = { self, nixpkgs, nixipi-spec }:
    let
      lib = nixpkgs.lib;
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      actaFor = pkgs: self.packages.${pkgs.stdenv.hostPlatform.system}.acta;
      # The pinned NixIPI spec with its generated files (theme copies, exports)
      # rewritten by this Acta, so a change to either is not a stale-copy failure.
      specFor = pkgs: pkgs.runCommand "nixipi-spec" { nativeBuildInputs = [ (actaFor pkgs) ]; } ''
        cp -r ${nixipi-spec} "$out"
        chmod -R u+w "$out"
        acta theme --root "$out"
        acta export --root "$out"
      '';
    in
    {
      lib =
        let
          build = ''
            render() {
              mdbook build "$1" --dest-dir "$2" 2>&1 | tee mdbook.log
              if grep -q ' WARN ' mdbook.log; then
                echo "mdbook emitted warnings; the book must render cleanly" >&2
                exit 1
              fi
            }
          '';
        in
        {
          mkBook = { pkgs, pname, src, book ? null }:
            let wanted = if book == null then "-" else book; in
            pkgs.stdenv.mkDerivation {
              inherit pname src;
              version = "0";
              nativeBuildInputs = [ pkgs.mdbook (actaFor pkgs) ];
              buildPhase = ''
                runHook preBuild
                ${build}
                dir=$(acta books | awk -F '\t' -v want=${lib.escapeShellArg wanted} '$1 == want { print $2 }')
                if [ -z "$dir" ]; then
                  echo "acta.kdl declares no book "${lib.escapeShellArg wanted} >&2
                  exit 1
                fi
                render "$dir" "$TMPDIR/book"
                runHook postBuild
              '';
              installPhase = ''
                runHook preInstall
                cp -r "$TMPDIR/book" "$out"
                runHook postInstall
              '';
            };

          mkSite = { pkgs, pname, src }:
            pkgs.stdenv.mkDerivation {
              inherit pname src;
              version = "0";
              nativeBuildInputs = [ pkgs.mdbook (actaFor pkgs) ];
              buildPhase = ''
                runHook preBuild
                ${build}
                acta books > books.tsv
                while IFS="$(printf '\t')" read -r name dir; do
                  if [ "$name" = "-" ]; then
                    render "$dir" "$TMPDIR/site"
                  else
                    render "$dir" "$TMPDIR/site/$name"
                  fi
                done < books.tsv
                runHook postBuild
              '';
              installPhase = ''
                runHook preInstall
                cp -r "$TMPDIR/site" "$out"
                runHook postInstall
              '';
            };
        };

      packages = forAllSystems (pkgs: {
        acta = pkgs.rustPlatform.buildRustPackage {
          pname = "acta";
          version = (lib.importTOML ./Cargo.toml).package.version;
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./src ];
          };
          cargoLock.lockFile = ./Cargo.lock;
          meta = {
            description = "Provenance for AI-written specifications";
            license = lib.licenses.mit;
            mainProgram = "acta";
          };
        };

        book = self.lib.mkBook {
          inherit pkgs;
          pname = "acta-book";
          src = specFor pkgs;
          book = "acta";
        };

        default = actaFor pkgs;
      });

      apps = forAllSystems (pkgs: {
        default = {
          type = "app";
          program = lib.getExe (actaFor pkgs);
          meta.description = "The acta command line";
        };
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            rustfmt
            clippy
            rust-analyzer
            mdbook
            nixpkgs-fmt
            reuse
            shellcheck
            yq-go
          ];
          NIXIPI_SPEC = nixipi-spec;
          shellHook = ''
            export PATH="$PWD/target/debug:$PATH"
            if [ -t 1 ]; then
              echo "acta: unstable; formats and commands change without notice"
              echo '  cargo run --bin acta -- check --root "$NIXIPI_SPEC"   check the pinned NixIPI spec'
              echo '  ./ci.sh                                              run every local pipeline job'
            fi
          '';
        };
      });

      checks = forAllSystems (pkgs:
        let
          acta = actaFor pkgs;
          tree = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [ ./src ./ci.sh ./flake.nix ];
          };
        in
        {
          inherit acta;
          book = self.packages.${pkgs.stdenv.hostPlatform.system}.book;

          clippy = acta.overrideAttrs (old: {
            pname = "acta-clippy";
            nativeBuildInputs = old.nativeBuildInputs ++ [ pkgs.clippy ];
            buildPhase = "cargo clippy --all-targets --offline -- -D warnings";
            installPhase = "touch $out";
            doCheck = false;
          });

          rustfmt = pkgs.runCommand "acta-rustfmt" { nativeBuildInputs = [ pkgs.rustfmt ]; } ''
            find ${tree}/src -name '*.rs' -print0 | xargs -0 rustfmt --check --edition 2024
            touch "$out"
          '';

          spec = pkgs.runCommand "acta-spec" { nativeBuildInputs = [ acta ]; } ''
            acta check --root ${specFor pkgs}
            touch "$out"
          '';

          nixpkgs-fmt = pkgs.runCommand "acta-nixpkgs-fmt" { nativeBuildInputs = [ pkgs.nixpkgs-fmt ]; } ''
            nixpkgs-fmt --check ${tree}/flake.nix
            touch "$out"
          '';

          shellcheck = pkgs.runCommand "acta-shellcheck" { nativeBuildInputs = [ pkgs.shellcheck ]; } ''
            shellcheck ${tree}/ci.sh
            touch "$out"
          '';
        });

      formatter = forAllSystems (pkgs: pkgs.nixpkgs-fmt);
    };
}
