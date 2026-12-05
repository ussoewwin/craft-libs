# 2026-12-05 `craft-libs` sync

This round starts from the fork's `adcd6b76c1` and merges the current upstream `d056a1a1f9`
again, because upstream moved on while the previous merge was being verified.

## Merge

| Item | Value |
|---|---|
| Fork base | `adcd6b76c1e65872f0e8d67035d3e801f3c3039b` |
| Upstream tip | `d056a1a1f9` |
| Upstream commits merged | 21 |
| Merge result | `bd781e62f8169adc246e1435bd191f60b6f0de2f` |
| Shortstat | 17 files changed, 616 insertions(+), 88 deletions(-) |
| Conflicts | 0 (clean merge) |
| Mechanical two-sided audit | `dropped_upstream=0`, `lost_fork=0` |
| Behind upstream | 0 |
| Pushed to | `fork/main` (`49164d2a34..bd781e62f8`) |

The merge invalidated the four `craft-libs` entries in the round ledger, so every suite below was
run again instead of being reused.

## Suites (all on `bd781e62f8`)

| Suite | Result | Time |
|---|---|---|
| `craftlibs_design_lint` | `28 passed`, 0 failed | `47.27s` |
| `craftlibs_fork_tests` | `4836 passed`, 0 failed | `551.82s` |
| `craftlibs_clippy` | exit 0, `129 passed` | `96.63s` |
| `craftlibs_workspace_tests` | `22860 passed (5 slow), 63 skipped`, 0 failed | `1770.98s` |
| Job total | exit 0 | `2467.49s` |

## Consequence for `photocraft`

The application pins all 44 `craft-libs` references to `ussoewwin/craft-libs` at `bd781e62f8`
(`Cargo.lock`: 97 `ussoewwin` package entries). `egui` stays at
`399fc6e0ea65059e37de680f11ebbd177bf7d4ff` (= `craft::egui_fork::REV`) and `winit` at
`3fd7ae64762f82a73b78bd24f453f82c4291067d`; this round changed neither.

Two `storytold/craft-libs` entries remain in the application's lock (`craft-ipp`,
`craft-pcraft-format` at `69c746e9`). They are the sibling references inside `craft-libs` itself
and cannot be repointed from the application repository.

## Fetching the new revision

`cargo` could not fetch `bd781e62f8` over the network (`spurious network error ... code=Eof (-20)`),
so the revision was injected into cargo's own git database from this local clone before building:

```
git -C %LOCALAPPDATA%\.cargo\git\db\craft-libs-e64fef143d78bbd2 fetch D:\USERFILES\GitHub\craft-libs main
```
