<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# CI

Every check Acta makes of itself runs the same way in the pipeline and on a
developer's machine.

{{#option O-6b06ea}}

{{#option O-c81a13}}

**A-project-5a60e5** — `.gitlab-ci.yml` defines the pipeline, and every job is a
command pinned by the flake lock: formatting, clippy, shellcheck, `acta check`,
`nix flake check`, the unit tests, and builds of Acta and this book.

**A-project-fa52c5** — `./ci.sh` runs the pipeline's lint, test and build jobs
locally, reading each job's script from `.gitlab-ci.yml` so the list lives in
one place. A pipeline that differs from `origin/main` is shown and confirmed
before it runs.

## Until the runner exists

{{#option O-6b06ea}}

{{#option O-c81a13}}

{{#option O-84bfdd}}

{{#option O-3bfb44}}

**A-project-8a8b9c** — Jobs are for the NixIPI group runner, a shell executor
tagged `nix`. Until it exists, GitLab runs no pipeline for Acta: the pipeline's
`workflow` rules create none, `.gitlab-ci.yml` keeps every job, and `./ci.sh`
runs them locally. Once the runner exists, pipelines run on it again. When
NixIPI's shared infrastructure flake exists, Acta takes its pipeline from there.

A pipeline nothing can run fails every push. Keeping the jobs in the file keeps
`./ci.sh` and the pipeline one list, so turning pipelines back on changes only
the `workflow` rules.
