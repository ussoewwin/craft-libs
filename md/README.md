# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-07, `v1.2.3`)

| Item | Value |
|---|---|
| Release | `v1.2.3`, tag `2b216735a0` on `68a87eb30d` |
| Verified code | `8f00aad601dd848e5883c2f678378e855d749f1a` (upstream `bccf5694d9` merged at `a9619090c0`, behind 0) |
| Suites | `29 / 5246 + 132 / exit 0 / 24946` passed (`56.68s / 491.99s / 288.26s / 2562.85s`) |
| Dual-modified kept files | `21` (`dropped_upstream=0`, `lost_fork=0`) |
| Upstream alignment (`v1.2.3`) | `crates/ui-contract/src/runtime/windows.rs` retired the fork's `os_reported` guard and adopted upstream's `follow_touch` / `touching` + `injected::held_button` implementation (`8f00aad601`) |
| Pushed to | `fork/main` (`7553bf9a80..68a87eb30d`) |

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
