# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-09, `v1.2.5`)

| Item | Value |
|---|---|
| Release | `v1.2.5` (on verified `b850473458` + docs/changelog commit) |
| Verified code | `b850473458a59b75d7209d9d40819e4aa386950d` (upstream `4583f8d7b6` merged at `28c66e846325`, behind 0 at merge) |
| Suites | `29 / 5,935 + 148 / exit 0 / 27,617` passed (`58.42s / 485.3s / 10.71s / 2,576.73s`) |
| Dual-modified kept files | `31` (3 conflicts resolved; `ae4b72bd6f` `WordRun::KEYS`, `b850473458` clippy repair) |
| Upstream alignment (`v1.2.5`) | `crates/atomic/src/tests.rs` & `crates/captions/src/ass.rs` converged with upstream; `input.rs` keeps `space_releases`/`space_release_pending` beside `primary_drag_escape`; updates `egui_fork::REV = c4550042e06a4bb43b2c453464b21e247e295dff`, `ZoomFloor::shorter_side_within` (`0.001`), `ZoomDrag::START = 12.0`, `EDGE_REVEAL_STRIP = 10.0`, and `cmd_move_cursor` |
| Pushed to | `fork/main` (`d22f2af094..b850473458`) |

## Documents

- [The 2026-12-09 v1.2.5 sync](2026-12-09-v125-merge.md): the merge of `d22f2af094..4583f8d7b6` (`28c66e846325`), 3 conflicts, 2 repair commits, and 4-suite results.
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
