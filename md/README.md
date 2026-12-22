# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-22, `v1.3.7`; verified `2488e26438`)

| Item | Value |
|---|---|
| Release | `v1.3.7` (`fd50d57643`: `CHANGELOG.md` + `md/README.md` docs-only commit after verified code commit `2488e26438`) |
| Verified code | `2488e26438c9433940fc52546c9b0c4827d2ec7f` (upstream `51f9512fe1..fc55f798b2` merged at `08ccd985da`, behind 0 at merge; `367` files, `+27,661 / -1,595`; post-merge addition `2488e26438`) |
| Suites | `114` design-lint / `7,936` fork (`3` skipped) + `178` `craft-pages` / clippy exit 0 / `33,373` workspace (`11` slow, `84` skipped) (`61.08s / 910.77s / 168.59s / 3013.12s`) |
| Conflicts | `0` (`6` dual-modified kept files; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.3.7`) | `egui_fork::REV = 600b52a40c0198f45567e3768eb359182aae7675`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`; `08ccd985da` merges upstream `51f9512fe1..fc55f798b2`; `2488e26438` adds `has_saved_placement_size` (`crates/ui-contract/src/contract/body/placement.rs`) and `PresetPicker::start_size` / `BrushPresetPicker::start_size` so initial unsaved popovers open start-aligned (`Align::Start`) with resize headroom while reopens after resize centre on the field (`Align::Center`). |
| Pushed to | `fork/main` (`2488e26438`, then docs-only `fd50d57643`) |

## Documents

- The 2026-12-22 `v1.3.7` sync (`51f9512fe1..fc55f798b2` merged at `08ccd985da`, 0 conflicts, post-merge `2488e26438`, and 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.7`) and in `photocraft`'s `md/2026-12-22-merge-code-01-craft-libs.md`.
- The 2026-12-20 `v1.3.6` sync (`299d1c0bc2..9445575783` merged at `4ee84199ce`, 3 conflicts, repairs `8669a5ffd9` / `87000f695d`, and the 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.6`) and in `photocraft`'s `md/2026-12-20-merge-code-01-craft-libs.md`; the PhotoCraft 26 fork markers (including `japanese_kana_sample` 2026-12-19 and `brush_picker_content_size` 2026-12-20) are listed in `photocraft`'s `md/README.md`.
- The 2026-12-18 `v1.3.4` sync (`e4c775e77d..c761a3a993` merged at `ae4ec10628`, 0 conflicts, repairs `b59b6ad4b4` / `d9671b1eb8` / `071b52331b`, and the 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.4`) and in `photocraft`'s `md/2026-12-18-merge-code-01-craft-libs.md`; the post-release `f59cd08e953a` replaces the fork font-name override with upstream `shown_name`.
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
