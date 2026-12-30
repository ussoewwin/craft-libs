# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-30, `v1.4.2`; verified `d07d6f8530`)

| Item | Value |
|---|---|
| Release | `v1.4.2` (tag `900fb8aafe`, docs-only commit `9f2e2143db` `CHANGELOG.md` after verified code commit `d07d6f8530`) |
| Verified code | `d07d6f853077f233f19be800e19da01a7d4374ac` (upstream `3355070129..baecf376e7` merged at `6c2f8be28e`, behind 0 at merge; `1,750` commits / `934` non-merge, `1,616` files changed, `+197,515 / -16,163`; `4` conflicts resolved; 4 post-merge commits `463c69b8bf` / `eaf0266016` adopting upstream `primitives::color_ranges` and dropping duplicate `runtime::egui::text_ink`, `e31ad31246` passing `egui_layer` through `LiftWindow`, `d07d6f8530` `is_multiple_of(2)` in `crates/mesh-ops/src/outline.rs`) |
| Suites | `217` design-lint / `10,278` fork + `191` `craft-pages` / clippy exit 0 (`rustc 1.101.0`) / `40,506` workspace (`16 slow, 85 skipped`) (`133.67s / 1,099.31s / 679.32s / 5,978.01s`) |
| Conflicts | `4` resolved (`crates/font-manager/src/picker/rank.rs`, `crates/ui-contract/src/primitives/mod.rs`, `crates/ui-contract/src/runtime/keys/input.rs`, `crates/ui-contract/src/runtime/windows/lift.rs`; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.4.2`) | `egui_fork::REV = 3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit = b760984a9ed185e0ad3458b5f958f03a05a4cc61`; `6c2f8be28e` merges upstream `3355070129..baecf376e7`, adopting upstream `primitives::color_ranges` (`4f779c88fe`, dropping duplicate `runtime::egui::text_ink`), `shown_characters` + `is_hidden` beside `KANA_SAMPLE` / `is_private_use` in `rank.rs`, `discard_focus_repeat` + `previous_holds` beside `last_press_of` / `space_release_pending` in `input.rs`, and `marked` + `egui_layer` in `lift.rs`. Consumer boundary: PhotoCraft `v1.7.8` (`506ed515e5`, `48+1` manifest refs after upstream `5e796c3510` removed `crates/ipp`, `125` `Cargo.lock` entries, `zbus = 5.19.1`) preserves `workspace_full_reset` (`05845a4149`) with `0` diff in `craft-libs`. |
| Pushed to | `fork/main` (`d07d6f8530`, then docs-only `9f2e2143db`) |

## Documents

- The 2026-12-30 `v1.4.2` sync (`3355070129..baecf376e7` merged at `6c2f8be28e`, 4 conflicts, post-merge commits `463c69b8bf` / `eaf0266016` / `e31ad31246` / `d07d6f8530`, and 4-suite results on `rustc 1.101.0`: `217` / `10,278+191` / clippy `0` / `40,506`) is recorded in `CHANGELOG.md` (`v1.4.2`) and in `photocraft`'s `md/2026-12-30-merge-code-01-craft-libs.md`. Prior round `v1.4.1` (`12413c88fc`) remains in `CHANGELOG.md` and `md/2026-12-28-merge-code-01-craft-libs.md`.

- The 2026-12-28 `v1.4.1` sync (`b4436502e0..3355070129` merged at `d0684ff8ab`, 7 conflicts, post-merge repair `12413c88fc` updating `space_release` `IdMap<(Id, bool)>`, and 4-suite results: `177` / `9,676+182` / clippy `0` / `38,344`) is recorded in `CHANGELOG.md` (`v1.4.1`) and in `photocraft`'s `md/2026-12-28-merge-code-01-craft-libs.md`. Prior round `v1.4.0` (`d9ca93445f`) remains in `CHANGELOG.md` and `md/2026-12-26-merge-code-01-craft-libs.md`.
- The 2026-12-26 `v1.4.0` sync (`22f3fe41fb..b4436502e0` merged at `416eaa1bcd`, 6 conflicts, 12 post-merge repairs ending at `d9ca93445f`, and 4-suite results: `157` / `9,131+179` / clippy `0` / `36,555`) is recorded in `CHANGELOG.md` (`v1.4.0`) and in `photocraft`'s `md/2026-12-26-merge-code-01-craft-libs.md`. Prior round `v1.3.9` (`4a1ac23d32`) remains in `CHANGELOG.md` and `md/2026-12-25-merge-code-01-craft-libs.md`.
- The 2026-12-24 `v1.3.8` sync (`55a005a043..c3fb99ac7c` merged at `f8d37e8ebe`, 3 conflicts, post-merge repair `620122c825`, and 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.8`) and in `photocraft`'s `md/2026-12-24-merge-code-01-craft-libs.md`.
- The 2026-12-22 `v1.3.7` sync (`51f9512fe1..fc55f798b2` merged at `08ccd985da`, 0 conflicts, post-merge `2488e26438`, and 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.7`) and in `photocraft`'s `md/2026-12-22-merge-code-01-craft-libs.md`.
- The 2026-12-20 `v1.3.6` sync (`299d1c0bc2..9445575783` merged at `4ee84199ce`, 3 conflicts, repairs `8669a5ffd9` / `87000f695d`, and the 4-suite results) is recorded in `CHANGELOG.md` (`v1.3.6`) and in `photocraft`'s `md/2026-12-20-merge-code-01-craft-libs.md`; the PhotoCraft 26 active fork markers (including `japanese_kana_sample` 2026-12-19, `brush_picker_content_size` 2026-12-20, and `workspace_full_reset` 2026-12-24; `quick_selection_badge` retired 2026-12-28) are listed in `photocraft`'s `md/README.md`.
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
