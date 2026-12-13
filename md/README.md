# Craft-Libs Documentation Index

This directory holds the technical documentation and architecture specifications for the
`craft-libs` repository.

## Current state (2026-12-13, `v1.3.0`)

| Item | Value |
|---|---|
| Release | `v1.3.0` (on verified `3cbe523bb3` + `CHANGELOG.md` commit) |
| Verified code | `3cbe523bb3dcc7461b4e6f5104c64636d7d0c568` (upstream `bb100acc47..048ccbe35b` merged at `3cbe523bb3`, behind 0 at merge; `457` commits, `515` files, `+20,869 / -2,235`) |
| Suites | `103` design-lint / `6,459` fork (`2` skipped) + `162` `craft-pages` / clippy exit 0 / `29,506` workspace (`11` slow, `79` skipped) (`81.15s / 808.08s / 354.74s / 3040.38s`) |
| Conflicts | `0` (`dropped_upstream = 0`, `lost_fork = 0`) |
| Upstream alignment (`v1.3.0`) | `egui_fork::REV = dab3e05b3ee4636814834c5d846e12ebcf133dc6`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`, `FieldKind::Heading` rows in `EffectSpec::photoshop`, `Export As` `Scale` up to `7500 %` & `Metadata` `None`/`Copyright`, `WheelCarry` / `take_value_wheel` in `Select`; fork's Space activation, font-manager kana sample, `Select::with_space_activation`, and audio/atomic/print adaptations stay intact |
| Pushed to | `fork/main` (`493418563a..3cbe523bb3`) |

## Documents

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
