# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-12, `v1.2.9`)

| Item | Value |
|---|---|
| Release | `v1.2.9` (on verified `4647d76758` + `CHANGELOG.md` commit) |
| Verified code | `4647d76758fe96ed4e97ddeba1f3576cfb56a662` (upstream `112cb2c596..bb100acc47` merged at `4647d76758`, behind 0 at merge; `693` commits, `409` non-merge, `566` files, `+32,056 / -2,535`) |
| Suites | `103` design-lint / `6,301` fork (`2` skipped) + `162` `craft-pages` / clippy exit 0 / `29,138` workspace (`79` skipped) (`290.3s / 565.55s / 340.68s / 2,914.17s`) |
| Conflicts | `2` resolved (`crates/ui-contract/src/runtime/keys/input.rs`, `crates/ui-contract/src/testing/surface.rs`; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.2.9`) | `egui_fork::REV = 131f0f905fe8836407e92f2d7a3628133e2bcb6e`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`, `input_hook` `(keyed, visible)` tuple beside fork `space_releases` / `space_release_pending`, `surface.rs` surface-limit trials beside `root_widget`; fork's Space activation, font-manager kana sample, `Select::with_space_activation`, and audio/atomic/print adaptations stay intact (`crates/ui-shell` `StartAction::OpenRecent`/`RecentFile` keeps `0` diff against upstream; PhotoCraft's `prune_missing_recent` `8eff91c6b9` lives in `photocraft/crates/ui-egui`) |
| Pushed to | `fork/main` (`256a4795cc..4647d76758`) |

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
