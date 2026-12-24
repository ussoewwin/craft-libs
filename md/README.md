# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-24, `v1.3.8`; verified `620122c825`)

| Item | Value |
|---|---|
| Release | `v1.3.8` (tag `e28018a269`, docs-only commit `dff93f2f40` `CHANGELOG.md` after verified code commit `620122c825`) |
| Verified code | `620122c825caf491407910088f36788f3bcafadf` (upstream `55a005a043..c3fb99ac7c` merged at `f8d37e8ebe`, behind 0 at merge; `911` commits / `686` non-merge, `962` files changed, `+76,749 / -7,309`; post-merge repair `620122c825`) |
| Suites | `115` design-lint (`1` slow, `0` skipped) / `8,388` fork (`3` skipped) + `179` `craft-pages` / clippy exit 0 / `34,384` workspace (`16` slow, `84` skipped) (`134.70s / 1,854.05s / 401.98s / 6,219.74s`; job `20261223-203806-craftlibs_all-79557a`) |
| Conflicts | `3` resolved (`crates/ui-contract/tests/it/runtime/nesting.rs`, `crates/ui-panels/src/rails/flyout.rs`, `crates/ui-panels/tests/it/panels/footer.rs`; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.3.8`) | `egui_fork::REV = 3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`; `f8d37e8ebe` merges upstream `55a005a043..c3fb99ac7c`; `620122c825` boxes recursive frame state (`Cx`, `Pass`, `MemoryStage`, `BodyRun`, `BodyCx`, `Installed`) in `crates/ui-contract/src/{runtime/env.rs,contract/run.rs,contract/run/typed.rs,contract/body/hooks.rs,layout/body.rs}` off the stack to fit the 448 KiB Windows limit. Consumer boundary: PhotoCraft `v1.7.4` `workspace_full_reset` (`05845a4149`, upstream `#29811`) stays `0` diff in `craft-libs`. |
| Pushed to | `fork/main` (`620122c825`, then docs-only `dff93f2f40`) |

## Documents

- The 2026-12-24 `v1.3.8` sync (`55a005a043..c3fb99ac7c` merged at `f8d37e8ebe`, 3 conflicts, post-merge repair `620122c825`, and 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.8`) and in `photocraft`'s `md/2026-12-24-merge-code-01-craft-libs.md`.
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
