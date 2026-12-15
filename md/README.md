# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-15, `v1.3.3`)

| Item | Value |
|---|---|
| Release | `v1.3.3` (on verified `b095a51cf3` + `CHANGELOG.md` / `md/` commit `92411bc39d`; follows docs-only `v1.3.2` `a3dafe3d1d`) |
| Verified code | `b095a51cf3d53ca53e1b82df53779aa5b6e87538` (upstream `afab6167eb..ba31c631cc` merged at `6ff21e50c1`, behind 0 at merge; `489` commits, `300` non-merge, `412` files, `+22,864 / -2,197`) |
| Suites | `103` design-lint / `6,884` fork (`3` skipped) + `162` `craft-pages` / clippy exit 0 / `30,249` workspace (`9` slow, `80` skipped) (`80.61s / 1247.98s / 119.01s / 2050.37s`) |
| Conflicts | `0` (`15` dual-modified files; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.3.3`) | `egui_fork::REV = 2bb73d8a200c75634e547460124e6ed1b280547f`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`, `LINE_WEIGHT_RANGE = 0.0..=1000.0` / `ARROW_WIDTH` / `ARROW_LENGTH` (`craft-draw`), `Mods::to_egui` shared modifier conversion across `WindowHost::inject_click` / native menu fixtures (`crates/keymap/src/egui.rs`, `crates/ui-contract/src/runtime/egui/injected.rs`), `reopened_selectable_text_leaves_modified_escape_available` aligned with Windows reserved `Cmd+Escape` via `Cmd+Alt+Shift+Escape`; fork Space activation, font-manager kana sample / localized order rules, `Select::with_space_activation`, and audio/atomic/print adaptations stay intact |
| Pushed to | `fork/main` (`a3dafe3d1d..b095a51cf3`) |

## Documents

- [The 2026-12-15 v1.3.3 sync](2026-12-15-v133-merge.md): the merge of `afab6167eb..ba31c631cc` (`6ff21e50c1`), 0 conflicts, 1 repair commit (`b095a51cf3`), and 4-suite results.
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
