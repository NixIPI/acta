<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Security

Acta decides what a specification may present as a person's own words. A flaw
that lets a misquotation pass its check, lets a rendered quote run script in a
reader's browser, or lets Acta read or write beyond the repository and the
archive it was handed is exactly what Acta exists to prevent, and reports of one
are wanted.

## Reporting a vulnerability

**Please do not open a public issue, and do not file anything on the GitHub
mirror.**

1. **Encrypt your report to the key below** and send it to the address bound to
   that key. This is the route.
2. **If you cannot use GPG**, send a plaintext message saying that you have a
   vulnerability to report, why GPG was not usable for you, and asking which
   channel to use instead — the GitHub mirror's private vulnerability reporting,
   a confidential GitLab issue, or whatever else works for you. **Put no details
   of the flaw in that message.** It exists to arrange a channel, not to carry
   the report.

A confidential GitLab issue is private to project members, which is a weaker
guarantee than a message only the key holder can decrypt. That is why it is a
channel to agree on rather than a channel to publish.

## The key

**Verify the fingerprint before encrypting.** The armored block is a
convenience; the fingerprint is what you check.

| | |
|---|---|
| Identity | `Jaxxen <gpg@jaxxen.dev>` |
| Primary key | `ed25519/D8710AD2EA39E1B3` — sign, certify |
| Fingerprint | `C399 8157 5038 63E7 D99C  5ECA D871 0AD2 EA39 E1B3` |
| Encryption subkey | `cv25519/3A21F40FF3B384B8` |
| Subkey fingerprint | `6D72 1973 A40B EE90 9521  9069 3A21 F40F F3B3 84B8` |

```
-----BEGIN PGP PUBLIC KEY BLOCK-----

mDMEaqsNkhYJKwYBBAHaRw8BAQdATTiO70n1VlE2bKtubeqDmVAifh2KI936cD6S
Bm5JWuC0F0pheHhlbiA8Z3BnQGpheHhlbi5kZXY+iI4EExYKADYWIQTDmYFXUDhj
59mcXsrYcQrS6jnhswUCaqsNkgIbAwQLCQgHBBUKCQgFFgIDAQACHgECF4AACgkQ
2HEK0uo54bPBEgD/UscnAqFr1KOo0amQnTSnkSKMhF0Gm/Xi8PXlR7gAqg4BAMV5
dGbKDYYL3h3r2gdXYrZVsg9lhCDag1yRUhw7g3sLuDgEaqsNkhIKKwYBBAGXVQEF
AQEHQIv3ChF/fz6zjwmB3B8UUBNOBK+pEIC0lxtAZM1WYjFdAwEIB4h4BBgWCgAg
FiEEw5mBV1A4Y+fZnF7K2HEK0uo54bMFAmqrDZICGwwACgkQ2HEK0uo54bNFkwEA
mYT2B0upMNVXIpK2c5QJ1poV44VZ71mElp78a9q+w84A+wVABZ8hgPItsR11Xw0+
QkKujL2XN8rqBSJBQpDD8jUB
=slx2
-----END PGP PUBLIC KEY BLOCK-----
```

**Take the current key from the live repository**, not from a copy you saved
earlier — <https://gitlab.com/NixIPI/acta>. Replacing this key is a change to
Acta's book, published in a commit signed with the author's SSH commit-signing
key, as every commit in this repository is. If the key here has changed in a
commit that is not signed that way, treat it as a reason for suspicion and
consider whether the account could have been compromised.

## What to expect

**There is no time-to-resolution commitment, and this section will not invent
one.** Acta is unpaid work by one person, unstable, and used by its author's own
projects alone. Reports get a best effort.

**No version is supported, because none has been released.**

## Disclosure

A report stays private for **90 days from receipt, or until a fix ships,
whichever comes first**. After that you are free to publish, whatever state the
fix is in. The clock binds the maintainer, not you.

## Credit and the record

Every fixed flaw gets a published GitLab security advisory and an entry in the
project's changelog. No CVE is requested: Acta is a documentation tool with no
users outside its author's projects. The advisory and the changelog entry **name
you**, unless you would rather they did not — say so and they will not.

## What counts as a vulnerability

- `acta check` or `acta add` accepting an excerpt that does not match its entry
  under the excerpt rules, or a key whose prefix misstates whose words it names.
- A quotation, derived statement or index rendering as live HTML or script in a
  reader's browser.
- Acta reading anything outside the repository other than the archive it was
  given, or writing anything outside the corpus, the chapters and the theme
  directory.
- Anything from an archive reaching a corpus file other than the records
  the book's Archives chapter describes.

Out of scope: an entry edited by hand to match an edited excerpt, which only
`acta verify` against the archive can catch and is the reason it exists; content
a book's own author writes into its chapters, data files or `acta.kdl`; and
Acta's instability itself.

The disclosure process is specified in the book, under Engineering → Security
disclosure.
