# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-28, `v1.4.1`; verified `12413c88fc`)

| Item | Value |
|---|---|
| Release | `v1.4.1` (tag `3f01671ce1`, docs-only commit `0bd10ac0fa` `CHANGELOG.md` after verified code commit `12413c88fc`) |
| Verified code | `12413c88fc7eda0106f1c59c240a9073fe828b5e` (upstream `b4436502e0..3355070129` merged at `d0684ff8ab`, behind 0 at merge; `2,281` commits / `1,262` non-merge, `1,313` files changed, `+148,274 / -9,978`; `7` conflicts resolved; 1 post-merge repair `12413c88fc` updating `space_release` `IdMap<(Id, bool)>` in `crates/ui-contract/src/runtime/keys/route.rs`) |
| Suites | `177` design-lint / `9,676` fork + `182` `craft-pages` / clippy exit 0 / `38,344` workspace (`85` skipped) (`61.89s / 1,498.01s / 617.34s / 6,384.40s`) |
| Conflicts | `7` resolved (`rows.rs`, `body/hooks.rs`, `body/size.rs`, `run.rs`, `run/typed.rs`, `runtime/keys/input.rs`, `runtime/keys/route.rs`; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.4.1`) | `egui_fork::REV = 3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`; `d0684ff8ab` merges upstream `b4436502e0..3355070129`, preserving `font-manager` `KANA_SAMPLE`/`shown_name` (`rank.rs:734`), `ui-contract` `space_release` tracking (`IdMap<(Id, bool)>`), `ui-panels`/`ui-widgets` `with_space_activation()`, and `craft-zip` `scan_offsets`. Consumer boundary: PhotoCraft `v1.7.7` (`0fd398f87f`, `48+2` manifest refs, `121` `Cargo.lock` entries) preserves `workspace_full_reset` (`05845a4149`) with `0` diff in `craft-libs`. |
| Pushed to | `fork/main` (`12413c88fc`, then docs-only `0bd10ac0fa`) |

## Documents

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
