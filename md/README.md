# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-07, `v1.2.4`)

| Item | Value |
|---|---|
| Release | `v1.2.4` on verified code `086f04bd7f` |
| Verified code | `086f04bd7fa25789f6d1a50c729b8c1e677e2b16` (upstream `55ce4428be` merged at `8ef6511224`, behind 0) |
| Suites | `29 / 5,357 + 135 / exit 0 / 25,535` passed (`58.41s / 326.48s / 10.07s / 1,736.64s`) |
| Dual-modified kept files | `9` (`dropped_upstream=0`, `lost_fork=0`) |
| Upstream alignment (`v1.2.3`–`v1.2.4`) | `crates/ui-contract/src/runtime/windows.rs` retired the fork's `os_reported` guard (`8f00aad601`); `v1.2.4` merges native Vorbis decoding (`crates/audio/src/track.rs`), `LayersPanel::filter_enabled`, `winprint` `148d4a68`, and Windows `metadata().len()` inspection in `crates/atomic/src/tests.rs` (`086f04bd7f`) |
| Pushed to | `fork/main` (`e17f3cd10c..086f04bd7f` verified code) |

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
