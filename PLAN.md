<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# PLAN

Project management, expected to go stale; Acta's book, in the NixIPI spec, is
the specification.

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
- [x] The age-plugin-fido2-rk specification adopts Acta, in the NixIPI spec.
- [x] Nihil adopts Acta, in the NixIPI spec: its corpus and data layer migrated
      to KDL, and `toml` and `acta migrate` dropped.
- [x] Only quotations render as blockquotes; `unopposed` renamed `unconfirmed`;
      a book may refuse unconfirmed statements; an unseen statement may be
      recorded unconfirmed.
- [x] Several books in one repository, specified and built.
- [x] Selected options recorded apart from quotations; a requirement list per
      book for an implementation's CI.
- [x] The book moved to the NixIPI spec; this repository pins it, and its
      checks build the book and check every book with this revision of Acta.

## The NixIPI spec

The books of Acta, Nihil and age-plugin-fido2-rk move into one repository, the
NixIPI spec, in this order:

1. [x] Several books in one repository, in Acta.
2. [x] Acta's book, then Nihil's, into the NixIPI spec. Nihil's corpus and data
   layer are migrated to KDL on the way, and Acta then drops its `toml`
   dependency and `acta migrate`, before the NixIPI spec's first commit.
3. [x] The NixIPI spec on GitLab. Like Acta, and Nihil once hosted, it runs no
   GitLab pipeline until the NixIPI group runner exists; `./ci.sh` runs its
   jobs.
4. [x] Acta's repository drops its book and takes the NixIPI spec as an input.
   Nihil's follows, in Nihil's repository.

## Provenance

The corpus moved to the NixIPI spec with the book, and its provenance work is
tracked there.

## Hosting

Each step is outward-facing and is confirmed with the author first.

1. [x] The author makes the initial commit.
2. [x] `nixipi/acta` on GitLab.
3. [ ] Protect `main`; "pipelines must succeed"; mirror protected branches only.
4. [ ] The GitHub mirror, which does not exist yet: `gh repo create
   nixipi/acta`, its description pointing to GitLab; issues, wiki and Actions
   off; Dependabot alerts and private vulnerability reporting on.
5. [ ] GitLab push mirror with a fine-grained GitHub token; record its expiry
   here.
6. [ ] The NixIPI group runner, shared with the other NixIPI projects. Until it
   exists, `.gitlab-ci.yml` creates no pipeline (`workflow` → `when: never`).
   Then its rules come back: merge-request pipelines, branch pipelines unless a
   merge request is open, and tag pipelines.

## Later

- Take the pipeline from the shared NixIPI infrastructure flake once it exists.
- Point `SECURITY.md` and the disclosure chapter to the shared security policy
  once it is published on jaxxen.dev.
- acta-mcp, the next iteration of Acta.
- Named subsets of a book's requirements, such as a minimal Nihil, once a book
  defines its first.
