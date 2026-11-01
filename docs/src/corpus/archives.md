<!-- SPDX-License-Identifier: MIT
  -- Copyright (C) 2026 Jaxxen
  -->

# Archives

An archive is a Claude Code session file, `.jsonl`, and Acta reads from it only
the author's messages and the answers they gave.

{{#derived D-5af5a6}}

**A-archive-b2469f** — An archive lives outside the repository and is never
committed. It holds tool output, file contents and the assistant's drafts, and
only a small part of it is the author speaking.

**A-archive-dd55b0** — Whoever extracts asks the author for the archive's path
and reads nothing else outside the repository. A path is never guessed.

**A-archive-a270c1** — A record is a user line that is not marked as meta and
carries a timestamp: either the author's typed message or a set of answers to a
question tool. Assistant lines are never records.

**A-archive-28032e** — Text the harness wrote is skipped: slash commands and
their output, command caveats, interruptions, task notifications and system
reminders. None of it was written by the author.

**A-archive-79e742** — Each answered question is its own record, sharing the
round's timestamp. A skipped question has no record, because skipping decided
nothing.

**A-archive-a17bde** — An answer that matches an offered label is a choice.
Anything else is typed text.

**A-archive-ebefa5** — A partly written last line, normal in a live archive,
is ignored rather than refused.

## Multi-select answers

{{#option O-4d3d43}}

**A-archive-10645e** — A multi-select answer that arrives as one comma-joined
string is split where its trailing parts are offered labels, longest label
first, so a label that itself holds a comma survives. Whatever comes before the
labels is typed text.

## Harness lines and queued messages

{{#derived D-08a1d4}}

**A-archive-c7a28f** — A compaction summary is not a record. It arrives as a
user line, marked `isCompactSummary` or `isVisibleInTranscriptOnly`, but the
assistant wrote it.

**A-archive-c2bc3f** — An answer the harness wrote in the author's place,
because they sent a message instead of answering, is not a record.

**A-archive-43534a** — A message the author typed while the assistant was
working, delivered into the running turn as a queued command, is a record like
any other message.

## Archive paths

{{#quote Q-293274}}

**A-archive-0aeb88** — An archive's path is never recorded in the repository:
not in the book, not in its root documents, and not in a commit.

{{#quote Q-a73549}}

**A-archive-5a0f93** — An entry may hold an archive's path where the author's
own words name one, because an entry is kept whole. Nothing the book shows may:
`acta check` refuses an excerpt, or a derived statement shown whole, that holds
a `.jsonl` path, and the path is cut with `[...]`.

