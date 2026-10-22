<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# CI

Every check Acta makes of itself runs the same way in the pipeline and on a
developer's machine.

{{#quote O-6b06ea}}

{{#quote O-c81a13}}

**A-project-5a60e5** — `.gitlab-ci.yml` defines the pipeline, and every job is a
command pinned by the flake lock: formatting, clippy, shellcheck, `acta check`,
`nix flake check`, the unit tests, and builds of Acta and this book.

**A-project-fa52c5** — `./ci.sh` runs the pipeline's lint, test and build jobs
locally, reading each job's script from `.gitlab-ci.yml` so the list lives in
one place. A pipeline that differs from `origin/main` is shown and confirmed
before it runs.

**A-project-1700e5** — Jobs run on the NixIPI group runner, a shell executor
tagged `nix`. When NixIPI's shared infrastructure flake exists, Acta takes its
pipeline from there.
