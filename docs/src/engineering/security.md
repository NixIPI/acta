<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Security disclosure

This chapter specifies how a vulnerability in Acta is reported and handled.

[`SECURITY.md`](security-policy.md) is what a reporter reads, and it is the same
file the repository shows at its root. The process is the author's own, shared
with their other projects.

## What counts as a vulnerability

A report is in scope when Acta lets a misquotation pass, renders recorded text
as live markup, or reaches beyond the repository and the archive it was given.
An entry edited by hand together with its excerpt is out of scope: `acta verify`
exists to catch it.

## Commitments

{{#option O-0dcbe9}}

**CM-fd7468** — Reports are sent encrypted to the project's published key. A
reporter who cannot use GPG sends a plaintext message that states a
vulnerability exists, why GPG was not usable, and asks which alternative channel
to use, carrying no details of the flaw itself.

**CM-2ae7e4** — The published key, its identity and both fingerprints are
carried in `SECURITY.md`. A reporter verifies the fingerprint rather than the
armored block.

**CM-9af388** — Replacing the key is a change to this book, landing in a commit
signed with the author's SSH commit-signing key, as every commit is.
`SECURITY.md` tells reporters to take the current key from the live repository,
and to weigh whether the account could have been compromised before trusting a
key that changed.

**CM-66de34** — There is no time-to-resolution commitment. Reports receive the
maintainer's best effort.

**CM-20fb64** — No released version is supported, because there is no released
version.

**CM-257454** — A report stays private for 90 days from receipt, or until a fix
ships, whichever comes first. After that the reporter may publish regardless of
the state of the fix.

**CM-a6822d** — Every fixed flaw is recorded in a published GitLab security
advisory and an entry in `CHANGELOG.md`, and no CVE is requested: Acta is a
documentation tool with no users outside its author's projects. The advisory and
the changelog entry name the reporter, unless the reporter asks not to be named.

## Where the policy will live

{{#quote Q-fb2ddf}}

The author's projects will share one security policy published on jaxxen.dev,
and this chapter and `SECURITY.md` will then point to it.
