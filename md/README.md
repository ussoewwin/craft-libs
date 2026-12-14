# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-14, `v1.3.1`)

| Item | Value |
|---|---|
| Release | `v1.3.1` (on verified `7f0b3306fb` + `CHANGELOG.md` / `md/` commit) |
| Verified code | `7f0b3306fb3cc14b74819aeee89247a341d8b837` (upstream `048ccbe35b..afab6167eb` merged at `b69e9ab275`, behind 0 at merge; `389` commits, `288` files, `+19,663 / -1,467`) |
| Suites | `103` design-lint / `6,634` fork (`3` skipped) + `162` `craft-pages` / clippy exit 0 / `29,833` workspace (`10` slow, `80` skipped) (`90.47s / 678.37s / 10.6s / 2982.99s`) |
| Conflicts | `2` (`crates/raster3d/src/raster.rs`, `crates/ui-contract/src/runtime/keys/input.rs`; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.3.1`) | `egui_fork::REV = dab3e05b3ee4636814834c5d846e12ebcf133dc6`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`, `view_normal` 9-term clipped-corner interpolation (`raster3d`), `digit_only` Alt-digit text ownership (`ui-contract`), `craft-aaf` turnover borrow cleanup; fork's Space activation, font-manager kana sample, `Select::with_space_activation`, and audio/atomic/print adaptations stay intact (`crates/ui-shell` `StartAction::OpenRecent`/`RecentFile` keeps `0` diff for PhotoCraft's `prune_missing_recent` `8eff91c6b9`, and `crates/automation` / `crates/control` keep `0` diff for PhotoCraft's MCP/automation fork enhancements `9a7b90cf10`: `command_list` opacity/blend keywords, `layer.new.layer` `aboveClipGroup`, and `select.magicWand`/`paint.bucket` `closeGaps`, which live entirely in `photocraft`) |
| Pushed to | `fork/main` (`2f01e656d1..7f0b3306fb`) |

## Documents

- [The 2026-12-14 v1.3.1 sync](2026-12-14-v131-merge.md): the merge of `048ccbe35b..afab6167eb` (`b69e9ab275`), 2 conflicts, 1 repair commit (`7f0b3306fb`), and 4-suite results.
- [The 2026-12-13 v1.3.0 sync](2026-12-13-v130-merge.md): the merge of `bb100acc47..048ccbe35b` (`3cbe523bb3`), 0 conflicts, 15 dual-modified files, and 4-suite results.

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
