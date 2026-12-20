# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-21, `v1.3.6`; verified `87000f695df2`)

| Item | Value |
|---|---|
| Release | `v1.3.6` (`de73d5ec5d`: `CHANGELOG.md`); after the verified code commit `87000f695d` (docs-only commit) |
| Verified code | `87000f695df20b3c2bbd04218efdfc40df2eeb66` (upstream `299d1c0bc2..9445575783` merged at `4ee84199ce`, behind 0 at merge; `314` files, `+25,354 / -1,182`; repairs `8669a5ffd9`, `87000f695d`) |
| Suites | `113` design-lint / `7,753` fork (`3` skipped) + `174` `craft-pages` / clippy exit 0 / `32,939` workspace (`13` slow, `83` skipped) (`74.22s / 535.41s / 8.75s / 2930.84s`) |
| Conflicts | `3` (`crates/font-manager/src/picker/rows.rs`, `crates/platform/src/clipboard_tests.rs`, `crates/ui-contract/tests/it/body/nesting.rs`; `14` dual-modified kept files; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.3.6`) | `egui_fork::REV = 600b52a40c0198f45567e3768eb359182aae7675`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`; `4ee84199ce` merges upstream `299d1c0bc2..9445575783`; `8669a5ffd9` re-applies the fork `RowText { text, auto }` / `sample_choice_auto` and the 640 KiB nesting stack bound on upstream's API; `87000f695d` adapts the Windows tests to the fork's `LocalStorageFiles::key` `/` separators and `display_path` roots; the fork Space activation, font-manager kana sample, and audio/atomic/print adaptations stay intact. |
| Pushed to | `fork/main` (`87000f695d`, then docs-only `de73d5ec5d`) |

## Documents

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
