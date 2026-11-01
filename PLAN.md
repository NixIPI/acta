<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# PLAN

Project management, expected to go stale; the book in `docs/` is the
specification.

## Status

- [x] Code extracted from Nihil's tools (HEAD `03fe438` plus its staged changes,
      2026-10-20) and the identifier scripts.
- [x] Parity on a copy of Nihil's book: `acta check` reports what `nihil-corpus`
      and the identifier lint report, and `mdbook-acta` renders the same HTML
      apart from the new index links.
- [x] Book drafted.
- [x] Open questions ruled on, 2026-10-20.
- [x] Files Acta owns moved to KDL 2; a copy of Nihil's book migrated with
      `acta migrate` checks and renders as before.
- [x] Provenance for every requirement and commitment, verified against the
      archive.
- [ ] Hosting.
- [x] The age-plugin-fido2-rk specification adopts Acta, in NixIPI-Spec.
- [x] Nihil adopts Acta, in NixIPI-Spec: its corpus and data layer migrated to
      KDL, and `toml` and `acta migrate` dropped.
- [x] Only quotations render as blockquotes; `unopposed` renamed `unconfirmed`;
      a book may refuse unconfirmed statements; an unseen statement may be
      recorded unconfirmed.
- [x] Several books in one repository, specified and built.
- [x] Selected options recorded apart from quotations; a requirement list per
      book for an implementation's CI.

## NixIPI-Spec

The books of Acta, Nihil and age-plugin-fido2-rk move into one repository,
NixIPI-Spec, in this order:

1. [x] Several books in one repository, in Acta.
2. [x] Acta's book, then Nihil's, into NixIPI-Spec. Nihil's corpus and data layer
   are migrated to KDL on the way, and Acta then drops its `toml` dependency and
   `acta migrate`, before NixIPI-Spec's first commit.
3. NixIPI-Spec on GitLab. Like Acta, and Nihil once hosted, it runs no GitLab
   pipeline until the NixIPI group runner exists; `./ci.sh` runs its jobs.
4. Acta's repository, then Nihil's, drop their books and take NixIPI-Spec as an
   input.

## Provenance

1. [x] The session Acta was built in is extracted into `docs/corpus/root.kdl`.
2. [x] The remaining sections were put to the author in two rounds and recorded
   with `acta derive`; no definition is pending.
4. `acta verify` the `nihil-*.kdl` files against Nihil's archives, with paths
   from the author.

## Hosting

Each step is outward-facing and is confirmed with the author first.

1. The author makes the initial commit.
2. `glab repo create NixIPI/acta` (public); protect `main`; "pipelines must
   succeed"; mirror protected branches only.
3. `gh repo create NixIPI/acta`: description pointing to GitLab; issues, wiki
   and Actions off; Dependabot alerts and private vulnerability reporting on.
4. GitLab push mirror with a fine-grained GitHub token; record its expiry here.
5. The NixIPI group runner, shared with the other NixIPI projects. Until it
   exists, `.gitlab-ci.yml` creates no pipeline (`workflow` → `when: never`).
   Then its rules come back: merge-request pipelines, branch pipelines unless a
   merge request is open, and tag pipelines.

## Adoption

- **age-plugin-fido2-rk-spec**: flake input `gitlab:NixIPI/acta`;
  `acta.kdl` with `RK`, its areas and `C`; retired list to
  `docs/data/retired.kdl`; replace its four identifier scripts and the generated
  `reference/requirements.md` with `acta allocate`, `acta check` and `{{#index
  requirements}}`; `acta theme`, keeping only its "Pending spike" marking in its
  own script.
- **Nihil**, in a Nihil session: diff Nihil's tools against the extraction point
  above and bring any later change into Acta first; then swap `nihil-corpus`,
  `nihil-mdbook`, `provenance.js` and `lint-requirement-ids.sh` for Acta, and
  `acta migrate` its corpus and data layer; turn on `data` → `json`, `acta
  export`, mark `docs/data/*.json` `linguist-generated`, and switch its NixOS
  module from `builtins.fromTOML` to `builtins.fromJSON` on the twins.

## Later

- Take the pipeline from the shared NixIPI infrastructure flake once it exists.
- Point `SECURITY.md` and the disclosure chapter to the shared security policy
  once it is published on jaxxen.dev.
- acta-mcp, the next iteration of Acta.
- Named subsets of a book's requirements, such as a minimal Nihil, once a book
  defines its first.
