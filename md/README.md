# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-25, `v1.3.9`; verified `4a1ac23d32`)

| Item | Value |
|---|---|
| Release | `v1.3.9` (tag `0a22959a59`, docs-only commit `0988f74209` `CHANGELOG.md` after verified code commit `4a1ac23d32`) |
| Verified code | `4a1ac23d323c102e9efe81c232b4e8bbc35f3ff9` (upstream `c3fb99ac7c..22f3fe41fb` merged at `cbf55b9b32`, behind 0 at merge; `494` commits / `305` non-merge, `488` files changed, `+77,509 / -3,168`; post-merge repairs `383764f362`, `1a016d4fe7`, `323e5e619a`, `403032a594`, `4a1ac23d32`) |
| Suites | `115` design-lint (`1` slow, `0` skipped) / `8,611` fork (`4` skipped) + `179` `craft-pages` / clippy exit 0 / `34,919` workspace (`9` slow, `85` skipped) (`86.18s / 1,025.78s / 55.75s / 3,826.40s`; job `20261224-173017-craftlibs_all-9c89e9`) |
| Conflicts | `1` resolved (`crates/font-manager/src/picker/rows.rs`; `18` dual-modified kept files; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.3.9`) | `egui_fork::REV = 3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`; `cbf55b9b32` merges upstream `c3fb99ac7c..22f3fe41fb`; repairs align `areas::shapes_above` (`Lifts::layers`, `383764f362`), `host::viewports_at` (`overlay::modal_elsewhere`, `1a016d4fe7` / `323e5e619a`), `lift::keep_paint_above_modals` tuple inference (`403032a594`), and `Windows::new()` on Windows hosts with upstream `ubuntu-latest` CI (`Os::Linux` / `Caps::native(Os::Linux)` in `crates/ui-test-kit/src/windows.rs`, `4a1ac23d32`). Consumer boundary: PhotoCraft `v1.7.5` (`669271e9cf`, `48+2` manifest refs incl. `craft-haptics`, `119` `Cargo.lock` entries) preserves `workspace_full_reset` (`05845a4149`, upstream `#29811`) with `0` diff in `craft-libs`. |
| Pushed to | `fork/main` (`4a1ac23d32`, then docs-only `0988f74209`) |

## Documents

- The 2026-12-25 `v1.3.9` sync (`c3fb99ac7c..22f3fe41fb` merged at `cbf55b9b32`, 1 conflict, 5 post-merge repairs ending at `4a1ac23d32`, and 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.9`) and in `photocraft`'s `md/2026-12-25-merge-code-01-craft-libs.md`.
- The 2026-12-24 `v1.3.8` sync (`55a005a043..c3fb99ac7c` merged at `f8d37e8ebe`, 3 conflicts, post-merge repair `620122c825`, and 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.8`) and in `photocraft`'s `md/2026-12-24-merge-code-01-craft-libs.md`.
- The 2026-12-22 `v1.3.7` sync (`51f9512fe1..fc55f798b2` merged at `08ccd985da`, 0 conflicts, post-merge `2488e26438`, and 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.7`) and in `photocraft`'s `md/2026-12-22-merge-code-01-craft-libs.md`.
- The 2026-12-20 `v1.3.6` sync (`299d1c0bc2..9445575783` merged at `4ee84199ce`, 3 conflicts, repairs `8669a5ffd9` / `87000f695d`, and the 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.6`) and in `photocraft`'s `md/2026-12-20-merge-code-01-craft-libs.md`; the PhotoCraft 27 fork markers (including `japanese_kana_sample` 2026-12-19, `brush_picker_content_size` 2026-12-20, and `workspace_full_reset` 2026-12-24) are listed in `photocraft`'s `md/README.md`.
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
