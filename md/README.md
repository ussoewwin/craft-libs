# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-19, `v1.3.4` + the 2026-12-18 font-name cleanup; verified `f59cd08e953a`)

| Item | Value |
|---|---|
| Release | `v1.3.4` (`52a2f16e84`: `CHANGELOG.md`); `main` adds `f59cd08e953a` (font-name cleanup: upstream `shown_name`), then docs-only commits |
| Verified code | `f59cd08e953a211bc5f2419f90d3d6b53157367a` (upstream `e4c775e77d..c761a3a993` merged at `ae4ec10628`, behind 0 at merge; `43` files, `+3,239 / -336`; repairs `b59b6ad4b4`, `d9671b1eb8`, `071b52331b`) |
| Suites | `103` design-lint / `7,257` fork (`3` skipped) + `172` `craft-pages` / clippy exit 0 / `31,474` workspace (`11` slow, `83` skipped) (`66.91s / 1711.3s / 344.04s / 3037.92s`) |
| Conflicts | `0` (`0` dual-modified kept files; `dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.3.4`) | `egui_fork::REV = 2bb73d8a200c75634e547460124e6ed1b280547f`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`; `b59b6ad4b4` strips the Windows verbatim prefix in `resolve_existing_prefix` (`crates/nightly/src/validate.rs`), `d9671b1eb8` extended the Korean localized-name rule (superseded by `f59cd08e953a`), `071b52331b` ports upstream `639396c9`'s gradient overlay `parts.rs` add-band change; fork Space activation, font-manager kana sample / `localized_families` classification, `Select::with_space_activation`, and audio/atomic/print adaptations stay intact. Post-`v1.3.4` `f59cd08e953a` retires `shown_localized` for upstream `shown_name` (font names follow the English-font-names preference in every interface language, upstream photocraft `#10321`) |
| Pushed to | `fork/main` (`b095a51cf3..f59cd08e953a`, then docs-only commits) |

## Documents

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
