# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-11, `v1.2.8`)

| Item | Value |
|---|---|
| Release | `v1.2.8` (on verified `0b16064e66` + `CHANGELOG.md` commit `f9e5025593`) |
| Verified code | `0b16064e66348dc0ca3300d49e27861e69e86e76` (upstream `775747491d..112cb2c596` merged at `0b16064e66`, behind 0 at merge; `205` commits, `105` non-merge, `156` files, `+5,259 / -458`) |
| Suites | `103` design-lint / `6,158` fork (`2` skipped) / clippy exit 0 / `28,741` workspace (`79` skipped) (`75.8s / 485.3s / 12.7s / 2,402.9s`) |
| Conflicts | `1` resolved (`crates/color-transform/src/space.rs` `close` loop binding `v`; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.2.8`) | Windows GDI print route (`c9f6310994`, `be2e7e1eb0`), `egui_fork::REV = c81dc5608eb54a4c3ab3894ac1bc4401a1c1befe` (`fd9dda9600`), `winit` `e5ef8d206d4534296b198ea1299011910e785874` (`cc975aa3af`), `prproj` / `docx` / `draw` / `ui-contract` / format readers; fork's Space activation, font-manager kana sample, `Select::with_space_activation`, and audio/atomic/print adaptations stay intact |
| Pushed to | `fork/main` (`7308f0f600..f9e5025593`) |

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
