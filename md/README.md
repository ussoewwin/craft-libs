# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-05)

| Item | Value |
|---|---|
| Verified code | `bd781e62f8169adc246e1435bd191f60b6f0de2f` (upstream `d056a1a1f9` merged, behind 0) |
| Next release | `v1.2.3` (last tag `v1.2.2`) |
| Suites | `28 / 4836 / 129 / 22860` passed, exit 0 (`2467.49s`) |
| Mechanical two-sided audit | `dropped_upstream=0`, `lost_fork=0` |
| Pushed to | `fork/main` (`49164d2a34..bd781e62f8`) |

## Documents

- [The 2026-12-05 sync](2026-12-05-craft-libs-sync.md): the merge from `adcd6b76c1` to
  `bd781e62f8`, the four suites and the consequence for the application's pins.
- [Fork Technical Specification & Upstream Delta Guide](fork-technical-specification.md): the
  fork's modifications, the upstream architectural differences, the root causes behind them and
  the test suites that hold them.
- [The merge's fork-side code](2026-11-26-merge-code-01-fork-code.md): every file a merge of
  2026-11-26 decided on, with the code and the reason.
- [The upstream range and its measurements](2026-11-26-merge-code-03-upstream-inventory.md): every
  upstream commit of that round, the commands that were run, the numbers, and what they do not
  prove.
- [The upstream code behind each answer](2026-11-26-merge-code-04-upstream-code.md): each
  resolution's upstream lines, quoted with their numbers.

Older round and release documents (`2026-11-27-*`, `2026-12-02-*`, `2026-12-03-*`) are historical
records and are not rewritten.
